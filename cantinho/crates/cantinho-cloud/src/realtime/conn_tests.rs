use std::{
    io::{Read, Write},
    sync::{
        mpsc::{channel, Receiver, Sender},
        Arc, Mutex,
    },
    time::Duration,
};

use cantinho_lan::conn::Conn;
use serde_json::{json, Value};

use super::conn::{RealtimeConn, CHUNK};
use super::socket::Bus;
use crate::CloudError;

/// Guarda o que saiu; o teste decide o que entra.
#[derive(Default)]
struct Fake(Mutex<Vec<Value>>);

impl Bus for Fake {
    fn join(&self, _: &str) -> Result<Receiver<Value>, CloudError> {
        Ok(channel().1)
    }
    fn send(&self, _: &str, payload: Value) -> Result<(), CloudError> {
        self.0.lock().unwrap().push(payload);
        Ok(())
    }
}

struct Rig {
    bus: Arc<Fake>,
    incoming: Sender<Value>,
    conn: RealtimeConn,
}

fn rig() -> Rig {
    let bus = Arc::new(Fake::default());
    let (incoming, messages) = channel();
    let conn = RealtimeConn::new(bus.clone(), "t".into(), "s1".into(), "u1".into(), messages);
    conn.read_timeout(Some(Duration::from_millis(100))).unwrap();
    Rig {
        bus,
        incoming,
        conn,
    }
}

impl Rig {
    fn arrive(&self, session: &str, n: u64, bytes: &[u8]) {
        let d = super::conn::encode(bytes);
        self.incoming
            .send(json!({ "s": session, "n": n, "d": d }))
            .unwrap();
    }

    fn read(&mut self) -> std::io::Result<Vec<u8>> {
        let mut buffer = [0; 64];
        let n = self.conn.read(&mut buffer)?;
        Ok(buffer[..n].to_vec())
    }
}

#[test]
fn bytes_arrive_in_order_across_chunks() {
    let mut out = rig();
    let bytes: Vec<u8> = (0..CHUNK * 2 + 10).map(|i| i as u8).collect();
    out.conn.write_all(&bytes).unwrap();
    out.conn.flush().unwrap();
    let sent = out.bus.0.lock().unwrap().clone();
    assert_eq!(sent.len(), 3);

    let mut back = rig();
    for message in sent {
        back.incoming.send(message).unwrap();
    }
    let mut got = vec![0; bytes.len()];
    back.conn.read_exact(&mut got).unwrap();
    assert_eq!(got, bytes);
}

#[test]
fn nothing_leaves_before_the_flush() {
    let mut r = rig();
    r.conn.write_all(b"meio quadro").unwrap();
    assert!(r.bus.0.lock().unwrap().is_empty());
}

#[test]
fn a_duplicate_is_ignored() {
    let mut r = rig();
    r.arrive("s1", 0, b"um");
    r.arrive("s1", 0, b"um");
    r.arrive("s1", 1, b"dois");
    assert_eq!(r.read().unwrap(), b"um");
    assert_eq!(r.read().unwrap(), b"dois");
}

#[test]
fn a_gap_closes_the_connection() {
    let mut r = rig();
    r.arrive("s1", 0, b"um");
    r.arrive("s1", 2, b"tres");
    assert_eq!(r.read().unwrap(), b"um");
    assert_eq!(r.read().unwrap(), b"");
    assert!(r
        .conn
        .write_all(b"x")
        .and_then(|()| r.conn.flush())
        .is_err());
}

#[test]
fn an_old_session_is_ignored() {
    let mut r = rig();
    r.arrive("s0", 0, b"velha");
    r.arrive("s1", 0, b"nova");
    assert_eq!(r.read().unwrap(), b"nova");
}

#[test]
fn closing_tells_the_other_side_after_the_data() {
    let mut r = rig();
    r.conn.write_all(b"tchau").unwrap();
    r.conn.shutdown(std::net::Shutdown::Write);
    let sent = r.bus.0.lock().unwrap().clone();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1], json!({ "s": "s1", "n": 1, "end": true }));

    let mut other = rig();
    for message in sent {
        other.incoming.send(message).unwrap();
    }
    assert_eq!(other.read().unwrap(), b"tchau");
    assert_eq!(other.read().unwrap(), b"");
}

#[test]
fn a_silent_peer_times_out_the_read() {
    let mut r = rig();
    assert_eq!(r.read().unwrap_err().kind(), std::io::ErrorKind::TimedOut);
}

#[test]
fn a_dead_socket_ends_the_read() {
    let Rig {
        incoming, mut conn, ..
    } = rig();
    drop(incoming);
    assert_eq!(conn.read(&mut [0; 8]).unwrap(), 0);
}
