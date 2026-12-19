//! Como jogador e mestre se encontram: o jogador entra no canal dos dois, avisa no saguão da mesa
//! e espera o mestre responder ali.

use std::{
    collections::HashSet,
    sync::{
        mpsc::{Receiver, RecvTimeoutError},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

use cantinho_lan::{
    conn::{Accept, Conn, Dial},
    LanError,
};
use serde_json::{json, Value};

use super::{conn::RealtimeConn, socket::Bus};
use crate::{pkce, CloudError};

/// O que o encontro precisa da conta e do servidor.
pub trait Rendezvous: Send + Sync {
    fn account(&self) -> Result<String, CloudError>;
    fn connect(&self) -> Result<Arc<dyn Bus>, CloudError>;
    /// Deixa uma mensagem num tópico sem entrar nele.
    fn announce(&self, topic: &str, payload: Value) -> Result<(), CloudError>;
    /// Os pares (conta, aparelho) de quem é membro. Só o dono da mesa.
    fn devices(&self, campaign: &str) -> Result<Vec<(String, String)>, CloudError>;
}

fn lobby(campaign: &str) -> String {
    format!("mesa:{campaign}")
}

fn pair(campaign: &str, account: &str, key: &str) -> String {
    format!("mesa:{campaign}:{account}:{key}")
}

pub fn dialer(at: Arc<dyn Rendezvous>, campaign: &str, key: &str) -> Arc<dyn Dial> {
    Arc::new(Dialer {
        at,
        campaign: campaign.into(),
        key: key.into(),
    })
}

struct Dialer {
    at: Arc<dyn Rendezvous>,
    campaign: String,
    key: String,
}

impl Dialer {
    fn open(&self, timeout: Duration) -> Result<RealtimeConn, CloudError> {
        let account = self.at.account()?;
        let bus = self.at.connect()?;
        let topic = pair(&self.campaign, &account, &self.key);
        let messages = bus.join(&topic)?;
        let session = pkce::secret()?;
        let call = json!({ "account": account, "key": self.key, "session": session });
        self.at.announce(&lobby(&self.campaign), call)?;
        let deadline = Instant::now() + timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let message = messages
                .recv_timeout(left)
                .map_err(|_| CloudError::Offline)?;
            if message["s"] == session.as_str() && message["ready"] == true {
                return Ok(RealtimeConn::new(
                    bus,
                    topic,
                    session,
                    "mestre".into(),
                    messages,
                ));
            }
        }
    }
}

impl Dial for Dialer {
    fn dial(&self, timeout: Duration) -> Result<Box<dyn Conn>, LanError> {
        let conn = self.open(timeout).map_err(|_| LanError::Io)?;
        Ok(Box::new(conn))
    }
}

pub fn acceptor(at: Arc<dyn Rendezvous>, campaign: &str) -> Box<dyn Accept> {
    Box::new(Acceptor {
        at,
        campaign: campaign.into(),
        open: None,
        retry: Instant::now(),
        known: HashSet::new(),
        asked: None,
    })
}

/// Espera antes de tentar de novo quando o servidor não responde.
const RETRY: Duration = Duration::from_secs(3);

struct Acceptor {
    at: Arc<dyn Rendezvous>,
    campaign: String,
    open: Option<(Arc<dyn Bus>, Receiver<Value>)>,
    retry: Instant,
    /// Os aparelhos de membros já vistos, e quando se perguntou por eles.
    known: HashSet<(String, String)>,
    asked: Option<Instant>,
}

impl Acceptor {
    /// Qualquer membro escreve no saguão: só um aparelho registrado de um membro abre canal.
    fn is_member(&mut self, account: &str, key: &str) -> bool {
        let pair = (account.to_owned(), key.to_owned());
        if !self.known.contains(&pair) && self.asked.is_none_or(|at| at.elapsed() >= RETRY) {
            self.asked = Some(Instant::now());
            if let Ok(devices) = self.at.devices(&self.campaign) {
                self.known = devices.into_iter().collect();
            }
        }
        self.known.contains(&pair)
    }
    fn answer(&mut self, bus: &Arc<dyn Bus>, call: &Value) -> Option<Box<dyn Conn>> {
        // o aviso é escrito por outra pessoa, e vira parte de um endereço
        let part = |name: &str, ok: fn(char) -> bool| {
            let text = call[name].as_str()?;
            (!text.is_empty() && text.len() <= 128 && text.chars().all(ok)).then_some(text)
        };
        let account = part("account", |c| c.is_ascii_hexdigit() || c == '-')?;
        let key = part("key", |c| c.is_ascii_hexdigit())?;
        let session = part("session", |c| {
            c.is_ascii_alphanumeric() || matches!(c, '-' | '_')
        })?;
        if !self.is_member(account, key) {
            return None;
        }
        let topic = pair(&self.campaign, account, key);
        let messages = bus.join(&topic).ok()?;
        bus.send(&topic, json!({ "s": session, "ready": true }))
            .ok()?;
        let conn = RealtimeConn::new(bus.clone(), topic, session.into(), account.into(), messages);
        Some(Box::new(conn))
    }
}

impl Accept for Acceptor {
    fn accept(&mut self, wait: Duration) -> Option<Box<dyn Conn>> {
        if self.open.is_none() {
            if Instant::now() < self.retry {
                thread::sleep(wait);
                return None;
            }
            self.retry = Instant::now() + RETRY;
            let bus = self.at.connect().ok()?;
            let calls = bus.join(&lobby(&self.campaign)).ok()?;
            self.open = Some((bus, calls));
        }
        let (bus, calls) = self.open.as_ref()?;
        match calls.recv_timeout(wait) {
            Ok(call) => {
                let bus = bus.clone();
                self.answer(&bus, &call)
            }
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => {
                self.open = None;
                None
            }
        }
    }
}
