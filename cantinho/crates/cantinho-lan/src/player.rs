//! O lado do jogador: acha o mestre do código, espera a aceitação e reconecta sozinho.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

use cantinho_core::{
    id::{Id, PlayerId},
    protocol::decode,
};
use cantinho_host::{Clock, Host};
use cantinho_store::Storage;
use serde::Serialize;

use crate::{
    channel::{connect_with, hello},
    code::Code,
    conn::Dial,
    frame::{Frame, MAX_FRAME},
    identity::{fingerprint, Identity},
    is_local,
    link::Link,
    lock, silent, Entropy, LanError, Limits, Notify, Shared, WAITING_FRAME,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Status {
    Connecting,
    Waiting,
    Online {
        campaign: Id,
    },
    Offline,
    /// Recusado ou removido; não tenta de novo.
    Rejected,
    /// Passei a jogar esta mesa por outro aparelho; não tenta de novo.
    Elsewhere,
    /// Quem respondeu não é o mestre do código.
    WrongMaster,
}

/// Como uma conexão terminou.
enum End {
    /// Não adianta insistir.
    Final(Status),
    Retry {
        was_online: bool,
    },
}

struct Inner<S: Storage, C: Clock, E: Entropy> {
    host: Shared<S, C, E>,
    me: Arc<Identity>,
    name: String,
    dial: Arc<dyn Dial>,
    is_master: Box<dyn Fn(PlayerId) -> bool + Send + Sync>,
    proof: Vec<u8>,
    limits: Limits,
    /// A conexão atual e quem é o mestre nela.
    link: Mutex<Option<(PlayerId, Link)>>,
    status: Mutex<Status>,
    notify: Notify,
    stopped: AtomicBool,
}

pub struct Player<S: Storage, C: Clock, E: Entropy> {
    inner: Arc<Inner<S, C, E>>,
}

impl<S, C, E> Player<S, C, E>
where
    S: Storage + 'static,
    C: Clock + Send + 'static,
    E: Entropy + 'static,
{
    pub fn join(
        host: Shared<S, C, E>,
        me: Arc<Identity>,
        name: &str,
        code: &str,
    ) -> Result<Self, LanError> {
        Self::join_with(host, me, name, code, Limits::default(), silent())
    }

    pub fn join_with(
        host: Shared<S, C, E>,
        me: Arc<Identity>,
        name: &str,
        code: &str,
        limits: Limits,
        notify: Notify,
    ) -> Result<Self, LanError> {
        let code = Code::parse(code)?;
        if !is_local(*code.addr.ip()) {
            return Err(LanError::Invalid);
        }
        let is_master = move |id| fingerprint(id) == code.master;
        let dial = Arc::new(code.addr);
        let is_master = Box::new(is_master);
        Ok(Self::start(
            host,
            me,
            name,
            dial,
            is_master,
            Vec::new(),
            limits,
            notify,
        ))
    }

    /// Entra por uma conexão qualquer, com o mestre já conhecido.
    #[allow(clippy::too_many_arguments)]
    pub fn join_on(
        host: Shared<S, C, E>,
        me: Arc<Identity>,
        name: &str,
        dial: Arc<dyn Dial>,
        master: PlayerId,
        proof: Vec<u8>,
        limits: Limits,
        notify: Notify,
    ) -> Result<Self, LanError> {
        if proof.len() > crate::channel::MAX_PROOF {
            return Err(LanError::Invalid);
        }
        let is_master = Box::new(move |id| id == master);
        Ok(Self::start(
            host, me, name, dial, is_master, proof, limits, notify,
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn start(
        host: Shared<S, C, E>,
        me: Arc<Identity>,
        name: &str,
        dial: Arc<dyn Dial>,
        is_master: Box<dyn Fn(PlayerId) -> bool + Send + Sync>,
        proof: Vec<u8>,
        limits: Limits,
        notify: Notify,
    ) -> Self {
        let inner = Arc::new(Inner {
            host,
            me,
            name: name.to_string(),
            dial,
            is_master,
            proof,
            limits,
            link: Mutex::new(None),
            status: Mutex::new(Status::Connecting),
            notify,
            stopped: AtomicBool::new(false),
        });
        let shared = inner.clone();
        thread::spawn(move || shared.run());
        Player { inner }
    }

    pub fn status(&self) -> Status {
        *lock(&self.inner.status)
    }

    /// Chame depois de agir no `Host`.
    pub fn flush(&self) {
        self.inner.deliver(&mut lock(&self.inner.host));
    }
}

/// Não espera a thread, que pode estar presa num aperto de mão: ela sai sozinha e, parada,
/// não toca mais no `Host`.
impl<S: Storage, C: Clock, E: Entropy> Drop for Player<S, C, E> {
    fn drop(&mut self) {
        self.inner.stopped.store(true, Ordering::SeqCst);
        if let Some((_, link)) = lock(&self.inner.link).as_ref() {
            link.cut();
        }
    }
}

impl<S: Storage, C: Clock, E: Entropy> Inner<S, C, E> {
    fn stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    fn set(&self, status: Status) {
        let changed = std::mem::replace(&mut *lock(&self.status), status) != status;
        if changed {
            self.tell();
        }
    }

    /// Quem está fechando a conexão não precisa ser avisado.
    fn tell(&self) {
        if !self.stopped() {
            (self.notify)();
        }
    }

    fn run(&self) {
        let mut delay = self.limits.retry;
        while !self.stopped() {
            let end = self.session();
            *lock(&self.link) = None;
            match end {
                Ok(End::Final(status)) => return self.set(status),
                Err(LanError::WrongMaster) => return self.set(Status::WrongMaster),
                Ok(End::Retry { was_online: true }) => delay = self.limits.retry,
                _ => {}
            }
            self.set(Status::Offline);
            self.pause(delay);
            delay = (delay * 2).min(self.limits.retry_max);
        }
    }

    fn pause(&self, time: Duration) {
        let until = Instant::now() + time;
        while !self.stopped() && Instant::now() < until {
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn session(&self) -> Result<End, LanError> {
        let conn = self.dial.dial(self.limits.handshake)?;
        let introduce = |key: &[u8]| hello(&self.me, &self.name, &self.proof, key);
        let (sender, mut receiver, master) =
            connect_with(conn, &self.is_master, introduce, self.limits.handshake)?;
        if self.stopped() {
            return Ok(End::Retry { was_online: false });
        }
        receiver.silence(self.limits.silence)?;
        let link = Link::start(sender, 0, &self.limits)?;
        *lock(&self.link) = Some((master.id, link));
        let mut campaign = None;
        while !self.stopped() {
            let limit = || {
                if campaign.is_some() {
                    MAX_FRAME
                } else {
                    WAITING_FRAME
                }
            };
            let Ok(frame) = receiver.receive(limit) else {
                break;
            };
            match frame {
                Frame::Ping => {}
                Frame::Waiting => self.set(Status::Waiting),
                Frame::Rejected => return Ok(End::Final(Status::Rejected)),
                Frame::Elsewhere => return Ok(End::Final(Status::Elsewhere)),
                Frame::Welcome { campaign: welcome } => {
                    let mut host = lock(&self.host);
                    if self.stopped() {
                        break;
                    }
                    enter(&mut host, welcome, master.id)?;
                    self.deliver(&mut host);
                    drop(host);
                    campaign = Some(welcome);
                    self.set(Status::Online { campaign: welcome });
                }
                Frame::Engine(bytes) => {
                    let welcomed = campaign.ok_or(LanError::Protocol)?;
                    if decode(&bytes).map_err(|_| LanError::Protocol)?.campaign != welcomed {
                        return Err(LanError::Protocol);
                    }
                    let mut host = lock(&self.host);
                    if self.stopped() {
                        break;
                    }
                    let seen = has_view(&host, welcomed);
                    // uma recusa do motor não derruba a conexão com o próprio mestre
                    let _ = host.receive(master.id, &bytes);
                    self.deliver(&mut host);
                    let removed = seen && !has_view(&host, welcomed);
                    drop(host);
                    self.tell();
                    if removed {
                        return Ok(End::Final(Status::Rejected));
                    }
                }
            }
        }
        Ok(End::Retry {
            was_online: campaign.is_some(),
        })
    }

    /// O que o motor quer mandar ao mestre. Fora da rede, a fila do motor guarda os comandos.
    fn deliver(&self, host: &mut Host<S, C, E>) {
        let messages = host.take_outbox();
        if let Some((master, link)) = lock(&self.link).as_ref() {
            for message in messages.into_iter().filter(|m| m.to == *master) {
                link.send(Frame::Engine(message.bytes));
            }
        }
    }
}

/// Entra na campanha (ou confere que já é a deste mestre) e se apresenta.
fn enter<S: Storage, C: Clock, E: Entropy>(
    host: &mut Host<S, C, E>,
    campaign: Id,
    master: PlayerId,
) -> Result<(), LanError> {
    match host.campaigns().iter().find(|c| c.campaign == campaign) {
        Some(known) if known.gm == Some(master) => {}
        Some(_) => return Err(LanError::Protocol),
        None => host
            .join_campaign(campaign, master)
            .map_err(|_| LanError::Storage)?,
    }
    host.peer_connected(master).map_err(|_| LanError::Storage)
}

fn has_view<S: Storage, C: Clock, E: Entropy>(host: &Host<S, C, E>, campaign: Id) -> bool {
    host.snapshot(campaign).is_some_and(|s| s.view.is_some())
}
