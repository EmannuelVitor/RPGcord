//! Mestre e jogador de verdade se encontrando por um Realtime de mentira, em memória.

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{channel, Receiver, Sender},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

use cantinho_lan::conn::Accept;
use serde_json::{json, Value};

use super::meet::{acceptor, dialer, Rendezvous};
use super::socket::Bus;
use crate::CloudError;

type Topics = Arc<Mutex<HashMap<String, HashMap<u64, Sender<Value>>>>>;

#[derive(Default, Clone)]
struct Hub {
    topics: Topics,
    next: Arc<AtomicU64>,
}

impl Hub {
    fn publish(&self, from: u64, topic: &str, payload: Value) {
        let topics = self.topics.lock().unwrap();
        for (id, listener) in topics.get(topic).into_iter().flatten() {
            if *id != from {
                let _ = listener.send(payload.clone());
            }
        }
    }
}

struct Seat {
    hub: Hub,
    id: u64,
}

impl Bus for Seat {
    fn join(&self, topic: &str) -> Result<Receiver<Value>, CloudError> {
        let (sender, receiver) = channel();
        let mut topics = self.hub.topics.lock().unwrap();
        topics
            .entry(topic.into())
            .or_default()
            .insert(self.id, sender);
        Ok(receiver)
    }

    fn send(&self, topic: &str, payload: Value) -> Result<(), CloudError> {
        self.hub.publish(self.id, topic, payload);
        Ok(())
    }
}

struct As(Hub, &'static str);

impl Rendezvous for As {
    fn account(&self) -> Result<String, CloudError> {
        Ok(self.1.into())
    }

    fn connect(&self) -> Result<Arc<dyn Bus>, CloudError> {
        let id = self.0.next.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(Arc::new(Seat {
            hub: self.0.clone(),
            id,
        }))
    }

    fn announce(&self, topic: &str, payload: Value) -> Result<(), CloudError> {
        self.0.publish(0, topic, payload);
        Ok(())
    }

    fn devices(&self, _: &str) -> Result<Vec<(String, String)>, CloudError> {
        Ok(vec![(ACCOUNT.into(), "cd".into())])
    }
}

const ACCOUNT: &str = "00000000-0000-0000-0000-000000000002";

fn serve(mut accept: Box<dyn Accept>) -> Receiver<Box<dyn cantinho_lan::conn::Conn>> {
    let (found, conns) = channel();
    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if let Some(conn) = accept.accept(Duration::from_millis(20)) {
                let _ = found.send(conn);
            }
        }
    });
    // dá tempo de entrar no saguão
    thread::sleep(Duration::from_millis(100));
    conns
}

#[test]
fn a_dial_becomes_a_conn_on_both_sides() {
    let hub = Hub::default();
    let conns = serve(acceptor(Arc::new(As(hub.clone(), "mestre")), "ab"));
    let dial = dialer(Arc::new(As(hub, ACCOUNT)), "ab", "cd");
    let mut player = dial.dial(Duration::from_secs(3)).unwrap();
    let mut master = conns.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(master.origin(), ACCOUNT);
    player.read_timeout(Some(Duration::from_secs(2))).unwrap();
    master.read_timeout(Some(Duration::from_secs(2))).unwrap();
    player.write_all(b"oi").unwrap();
    player.flush().unwrap();
    let mut got = [0; 2];
    master.read_exact(&mut got).unwrap();
    assert_eq!(&got, b"oi");
    master.write_all(b"ola").unwrap();
    master.flush().unwrap();
    let mut got = [0; 3];
    player.read_exact(&mut got).unwrap();
    assert_eq!(&got, b"ola");
}

#[test]
fn nobody_home_is_an_error() {
    let dial = dialer(Arc::new(As(Hub::default(), ACCOUNT)), "ab", "cd");
    assert!(dial.dial(Duration::from_millis(300)).is_err());
}

#[test]
fn an_announcement_of_a_device_that_is_not_a_member_is_ignored() {
    let hub = Hub::default();
    let conns = serve(acceptor(Arc::new(As(hub.clone(), "mestre")), "ab"));
    hub.publish(
        0,
        "mesa:ab",
        json!({ "account": ACCOUNT, "key": "ee", "session": "ef" }),
    );
    assert!(conns.recv_timeout(Duration::from_millis(400)).is_err());
}

#[test]
fn an_announcement_with_a_crafted_address_is_ignored() {
    let hub = Hub::default();
    let conns = serve(acceptor(Arc::new(As(hub.clone(), "mestre")), "ab"));
    hub.publish(
        0,
        "mesa:ab",
        json!({ "account": "x:y", "key": "cd", "session": "ef" }),
    );
    hub.publish(
        0,
        "mesa:ab",
        json!({ "account": ACCOUNT, "key": "../", "session": "ef" }),
    );
    assert!(conns.recv_timeout(Duration::from_millis(400)).is_err());
}
