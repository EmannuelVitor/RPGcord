//! Uma conexão com o Realtime (protocolo Phoenix), com vários canais privados dentro.

use std::{
    collections::{HashMap, VecDeque},
    net::TcpStream,
    sync::mpsc::{channel, Receiver, Sender, TryRecvError},
    thread,
    time::{Duration, Instant},
};

use serde_json::{json, Value};
use tungstenite::{stream::MaybeTlsStream, Message, WebSocket};

use crate::CloudError;

/// Canais de mensagens por tópico, sobre uma conexão só.
pub trait Bus: Send + Sync {
    /// Passa a receber o que chega em `topic`. Entrar de novo encerra o recebedor anterior.
    fn join(&self, topic: &str) -> Result<Receiver<Value>, CloudError>;
    fn send(&self, topic: &str, payload: Value) -> Result<(), CloudError>;
}

/// O fio por baixo: texto para lá e para cá.
pub trait Wire: Send {
    fn send(&mut self, text: String) -> Result<(), CloudError>;
    /// `None` se nada chegou por enquanto. Espera pouco.
    fn recv(&mut self) -> Result<Option<String>, CloudError>;
}

impl Wire for WebSocket<MaybeTlsStream<TcpStream>> {
    fn send(&mut self, text: String) -> Result<(), CloudError> {
        WebSocket::send(self, Message::text(text)).map_err(|_| CloudError::Offline)
    }

    fn recv(&mut self) -> Result<Option<String>, CloudError> {
        match self.read() {
            Ok(Message::Text(text)) => Ok(Some(text.to_string())),
            Ok(Message::Close(_)) => Err(CloudError::Offline),
            Ok(_) => Ok(None),
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                Ok(None)
            }
            Err(_) => Err(CloudError::Offline),
        }
    }
}

/// Abre o websocket do projeto. `url` já traz a chave pública.
pub fn open(url: &str) -> Result<Box<dyn Wire>, CloudError> {
    // o rustls pede que alguém diga qual criptografia usar; a mesma do ureq
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    let _ = provider.install_default();
    let (socket, _) = tungstenite::connect(url).map_err(|_| CloudError::Offline)?;
    let tcp = match socket.get_ref() {
        MaybeTlsStream::Plain(tcp) => tcp,
        MaybeTlsStream::Rustls(tls) => &tls.sock,
        _ => return Err(CloudError::Offline),
    };
    // leituras curtas: a mesma thread também envia
    tcp.set_read_timeout(Some(Duration::from_millis(30)))
        .map_err(|_| CloudError::Offline)?;
    Ok(Box::new(socket))
}

pub struct Timing {
    pub heartbeat: Duration,
    pub token_check: Duration,
    /// Sem ouvir nada do servidor por este tempo, a conexão é dada por morta.
    pub silence: Duration,
    pub join: Duration,
}

impl Default for Timing {
    fn default() -> Timing {
        Timing {
            heartbeat: Duration::from_secs(25),
            token_check: Duration::from_secs(20),
            silence: Duration::from_secs(60),
            join: Duration::from_secs(10),
        }
    }
}

/// O access token atual; é perguntado de tempos em tempos, porque ele vence.
pub type Token = Box<dyn Fn() -> Result<String, CloudError> + Send>;

/// Mensagens por segundo, e quantas podem sair de uma vez. O Realtime derruba quem passa do limite.
const PER_SECOND: f64 = 20.0;
const BURST: f64 = 10.0;

enum Ask {
    Join(String, Sender<Value>, Sender<Result<(), CloudError>>),
    Send(String, Value),
}

pub struct Socket {
    asks: Sender<Ask>,
    patience: Duration,
}

impl Socket {
    /// Soltar o `Socket` envia o que está na fila e encerra a conexão.
    pub fn start(wire: Box<dyn Wire>, token: Token, timing: Timing) -> Socket {
        let (asks, queue) = channel();
        let patience = timing.join;
        thread::spawn(move || {
            Pump {
                wire,
                token,
                timing,
                topics: HashMap::new(),
                joining: HashMap::new(),
                outbox: VecDeque::new(),
                budget: BURST,
                reference: 0,
                current: String::new(),
            }
            .run(queue)
        });
        Socket { asks, patience }
    }
}

impl Bus for Socket {
    fn join(&self, topic: &str) -> Result<Receiver<Value>, CloudError> {
        let (messages, receiver) = channel();
        let (answer, answered) = channel();
        self.asks
            .send(Ask::Join(topic.into(), messages, answer))
            .map_err(|_| CloudError::Offline)?;
        answered
            .recv_timeout(self.patience)
            .map_err(|_| CloudError::Offline)??;
        Ok(receiver)
    }

    fn send(&self, topic: &str, payload: Value) -> Result<(), CloudError> {
        self.asks
            .send(Ask::Send(topic.into(), payload))
            .map_err(|_| CloudError::Offline)
    }
}

/// A thread dona do fio. Quando ela termina, os recebedores de todos os tópicos se encerram.
struct Pump {
    wire: Box<dyn Wire>,
    token: Token,
    timing: Timing,
    topics: HashMap<String, Sender<Value>>,
    joining: HashMap<String, (String, Sender<Result<(), CloudError>>)>,
    outbox: VecDeque<(String, Value)>,
    budget: f64,
    reference: u64,
    /// O token com que os canais estão autorizados.
    current: String,
}

impl Pump {
    fn say(&mut self, topic: &str, event: &str, payload: Value) -> Result<String, CloudError> {
        self.reference += 1;
        let reference = self.reference.to_string();
        let message =
            json!({ "topic": topic, "event": event, "payload": payload, "ref": reference });
        self.wire.send(message.to_string())?;
        Ok(reference)
    }

    fn run(mut self, queue: Receiver<Ask>) {
        let now = Instant::now();
        let (mut heard, mut beat, mut checked, mut tick) = (now, now, now, now);
        let mut open = true;
        while open || !self.outbox.is_empty() {
            loop {
                match queue.try_recv() {
                    Ok(Ask::Send(topic, payload)) => self.outbox.push_back((topic, payload)),
                    Ok(Ask::Join(topic, messages, answer)) => {
                        if self.join(topic, messages, answer).is_err() {
                            return;
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        open = false;
                        break;
                    }
                }
            }
            self.budget = (self.budget + tick.elapsed().as_secs_f64() * PER_SECOND).min(BURST);
            tick = Instant::now();
            while self.budget >= 1.0 {
                let Some((topic, payload)) = self.outbox.pop_front() else {
                    break;
                };
                self.budget -= 1.0;
                let body = json!({ "type": "broadcast", "event": "m", "payload": payload });
                if self
                    .say(&format!("realtime:{topic}"), "broadcast", body)
                    .is_err()
                {
                    return;
                }
            }
            if beat.elapsed() >= self.timing.heartbeat {
                beat = Instant::now();
                if self.say("phoenix", "heartbeat", json!({})).is_err() {
                    return;
                }
            }
            if checked.elapsed() >= self.timing.token_check {
                checked = Instant::now();
                if self.renew().is_err() {
                    return;
                }
            }
            match self.wire.recv() {
                Ok(Some(text)) => {
                    heard = Instant::now();
                    self.hear(&text);
                }
                Ok(None) => {}
                Err(_) => return,
            }
            if heard.elapsed() >= self.timing.silence {
                return;
            }
        }
    }

    fn join(
        &mut self,
        topic: String,
        messages: Sender<Value>,
        answer: Sender<Result<(), CloudError>>,
    ) -> Result<(), CloudError> {
        let full = format!("realtime:{topic}");
        if self.topics.insert(full.clone(), messages).is_some() {
            let _ = answer.send(Ok(()));
            return Ok(());
        }
        match (self.token)() {
            Ok(token) => self.current = token,
            Err(error) => {
                self.topics.remove(&full);
                let _ = answer.send(Err(error));
                return Ok(());
            }
        }
        let payload = json!({
            "config": { "broadcast": { "self": false, "ack": false }, "private": true },
            "access_token": self.current,
        });
        let reference = self.say(&full, "phx_join", payload)?;
        self.joining.insert(reference, (full, answer));
        Ok(())
    }

    fn renew(&mut self) -> Result<(), CloudError> {
        // sem internet agora: o silêncio do servidor decide se a conexão acabou
        let Ok(token) = (self.token)() else {
            return Ok(());
        };
        if token == self.current || self.topics.is_empty() {
            return Ok(());
        }
        self.current = token;
        let topics: Vec<String> = self.topics.keys().cloned().collect();
        for topic in topics {
            let payload = json!({ "access_token": self.current });
            self.say(&topic, "access_token", payload)?;
        }
        Ok(())
    }

    fn hear(&mut self, text: &str) {
        let Ok(mut message) = serde_json::from_str::<Value>(text) else {
            return;
        };
        let topic = message["topic"].as_str().unwrap_or_default().to_owned();
        match message["event"].as_str() {
            Some("broadcast") => {
                if let Some(receiver) = self.topics.get(&topic) {
                    let _ = receiver.send(message["payload"]["payload"].take());
                }
            }
            Some("phx_reply") => {
                let reference = message["ref"].as_str().unwrap_or_default();
                if let Some((topic, answer)) = self.joining.remove(reference) {
                    let joined = message["payload"]["status"] == "ok";
                    if !joined {
                        self.topics.remove(&topic);
                    }
                    let _ = answer.send(if joined {
                        Ok(())
                    } else {
                        Err(CloudError::Refused)
                    });
                }
            }
            // o servidor fechou o canal: quem lê dele fica sabendo
            Some("phx_close" | "phx_error") => drop(self.topics.remove(&topic)),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{
        sync::{mpsc, Arc, Mutex},
        thread,
        time::Instant,
    };

    /// Um servidor de mentira: responde aos `phx_join` e guarda o que recebeu.
    struct Fake {
        seen: Arc<Mutex<Vec<Value>>>,
        replies: mpsc::Receiver<String>,
        reply: mpsc::Sender<String>,
        answer: Option<&'static str>,
    }

    impl Wire for Fake {
        fn send(&mut self, text: String) -> Result<(), CloudError> {
            let message: Value = serde_json::from_str(&text).unwrap();
            if let (Some(status), "phx_join") = (self.answer, message["event"].as_str().unwrap()) {
                let reply = json!({ "topic": message["topic"], "event": "phx_reply",
                    "ref": message["ref"], "payload": { "status": status } });
                let _ = self.reply.send(reply.to_string());
            }
            self.seen.lock().unwrap().push(message);
            Ok(())
        }

        fn recv(&mut self) -> Result<Option<String>, CloudError> {
            Ok(self.replies.recv_timeout(Duration::from_millis(5)).ok())
        }
    }

    struct Rig {
        socket: Socket,
        seen: Arc<Mutex<Vec<Value>>>,
        server: mpsc::Sender<String>,
        token: Arc<Mutex<String>>,
    }

    fn rig(answer: Option<&'static str>) -> Rig {
        let (reply, replies) = mpsc::channel();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let token = Arc::new(Mutex::new("t1".to_string()));
        let wire = Fake {
            seen: seen.clone(),
            replies,
            reply: reply.clone(),
            answer,
        };
        let current = token.clone();
        let timing = Timing {
            heartbeat: Duration::from_millis(100),
            token_check: Duration::from_millis(50),
            silence: Duration::from_millis(600),
            join: Duration::from_millis(400),
        };
        let supply = move || Ok(current.lock().unwrap().clone());
        Rig {
            socket: Socket::start(Box::new(wire), Box::new(supply), timing),
            seen,
            server: reply,
            token,
        }
    }

    fn eventually(what: &str, mut ready: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while !ready() {
            assert!(Instant::now() < deadline, "{what}");
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn joins_a_private_channel_with_the_token() {
        let r = rig(Some("ok"));
        r.socket.join("mesa:c").unwrap();
        let join = r.seen.lock().unwrap()[0].clone();
        assert_eq!(join["topic"], "realtime:mesa:c");
        assert_eq!(join["payload"]["config"]["private"], true);
        assert_eq!(join["payload"]["access_token"], "t1");
    }

    #[test]
    fn a_refused_join_is_an_error() {
        let r = rig(Some("error"));
        assert_eq!(r.socket.join("mesa:c").err(), Some(CloudError::Refused));
    }

    #[test]
    fn a_broadcast_reaches_whoever_joined_the_topic() {
        let r = rig(Some("ok"));
        let messages = r.socket.join("mesa:c").unwrap();
        let other = json!({ "topic": "realtime:outra", "event": "broadcast",
            "payload": { "payload": { "a": 0 } } });
        let mine = json!({ "topic": "realtime:mesa:c", "event": "broadcast",
            "payload": { "payload": { "a": 1 } } });
        r.server.send(other.to_string()).unwrap();
        r.server.send(mine.to_string()).unwrap();
        let got = messages.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(got, json!({ "a": 1 }));
    }

    #[test]
    fn a_new_token_is_pushed_to_the_joined_channels() {
        let r = rig(Some("ok"));
        let _messages = r.socket.join("mesa:c").unwrap();
        *r.token.lock().unwrap() = "t2".into();
        eventually("token novo", || {
            r.seen.lock().unwrap().iter().any(|m| {
                m["event"] == "access_token"
                    && m["topic"] == "realtime:mesa:c"
                    && m["payload"]["access_token"] == "t2"
            })
        });
    }

    #[test]
    fn a_silent_server_ends_the_receivers() {
        let r = rig(Some("ok"));
        let messages = r.socket.join("mesa:c").unwrap();
        eventually("fim", || {
            matches!(messages.try_recv(), Err(mpsc::TryRecvError::Disconnected))
        });
        assert!(r
            .seen
            .lock()
            .unwrap()
            .iter()
            .any(|m| m["event"] == "heartbeat"));
    }

    #[test]
    fn sends_are_paced() {
        let r = rig(Some("ok"));
        let _messages = r.socket.join("mesa:c").unwrap();
        let started = Instant::now();
        for n in 0..20 {
            r.socket.send("mesa:c", json!({ "n": n })).unwrap();
        }
        let sent = || {
            let seen = r.seen.lock().unwrap();
            seen.iter().filter(|m| m["event"] == "broadcast").count()
        };
        eventually("todas", || {
            // o servidor continua vivo enquanto esperamos
            let _ = r.server.send("{}".into());
            sent() == 20
        });
        // 10 de rajada e 10 a 20 por segundo
        assert!(started.elapsed() >= Duration::from_millis(400));
    }
}

#[cfg(test)]
mod live {
    /// Contra o projeto de verdade, sem conta: o TLS conecta e um canal privado é recusado.
    #[test]
    #[ignore]
    fn anonymous_cannot_join_a_table() {
        use super::*;
        let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("falta {name}"));
        let url = format!(
            "{}/realtime/v1/websocket?apikey={}&vsn=1.0.0",
            var("CANTINHO_SUPABASE_URL").replacen("http", "ws", 1),
            var("CANTINHO_SUPABASE_KEY")
        );
        let key = var("CANTINHO_SUPABASE_KEY");
        let token = move || Ok(key.clone());
        let socket = Socket::start(open(&url).unwrap(), Box::new(token), Timing::default());
        assert_eq!(
            socket.join("mesa:00000000000000000000000000000000").err(),
            Some(CloudError::Refused)
        );
    }
}
