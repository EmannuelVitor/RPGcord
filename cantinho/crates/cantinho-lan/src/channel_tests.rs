//! O canal visto de fora, com conexões reais no próprio computador.

use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

use cantinho_core::id::Id;

use crate::channel::{accept, connect, connect_with, hello, Peer, Receiver, Sender};
use crate::frame::{Frame, MAX_FRAME};
use crate::identity::{fingerprint, Identity};
use crate::LanError;

const WAIT: Duration = Duration::from_secs(10);

pub fn pair() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    (listener.accept().unwrap().0, client)
}

type End = Result<(Sender, Receiver, Peer), LanError>;

fn open(master: &Identity, player: &Identity, expected: [u8; 10]) -> (End, End) {
    let (server, client) = pair();
    thread::scope(|scope| {
        let gm = scope.spawn(|| accept(server, master, "Mestre", WAIT));
        let ana = connect(client, player, "Ana", expected, WAIT);
        (gm.join().unwrap(), ana)
    })
}

fn linked() -> ((Sender, Receiver), (Sender, Receiver)) {
    let (gm, ana) = (Identity::temporary(), Identity::temporary());
    let (a, b) = open(&gm, &ana, fingerprint(gm.id()));
    let (a, b) = (a.unwrap(), b.unwrap());
    ((a.0, a.1), (b.0, b.1))
}

#[test]
fn both_sides_learn_each_other() {
    let (gm, ana) = (Identity::temporary(), Identity::temporary());
    let (server, client) = open(&gm, &ana, fingerprint(gm.id()));
    let (server, client) = (server.unwrap().2, client.unwrap().2);
    assert_eq!((server.id, server.name.as_str()), (ana.id(), "Ana"));
    assert_eq!((client.id, client.name.as_str()), (gm.id(), "Mestre"));
}

#[test]
fn wrong_master_is_refused_before_the_player_speaks() {
    let (gm, ana, other) = (
        Identity::temporary(),
        Identity::temporary(),
        Identity::temporary(),
    );
    let (server, client) = open(&gm, &ana, fingerprint(other.id()));
    assert_eq!(client.err(), Some(LanError::WrongMaster));
    assert!(
        server.is_err(),
        "o mestre falso não fica sabendo quem tentou"
    );
}

#[test]
fn stolen_signature_is_refused() {
    let (gm, ana, victim) = (
        Identity::temporary(),
        Identity::temporary(),
        Identity::temporary(),
    );
    let (server, client) = pair();
    thread::scope(|scope| {
        let master = scope.spawn(|| accept(server, &gm, "Mestre", WAIT));
        // diz ser a vítima, mas só pode assinar com a própria chave
        let forged = |channel_key: &[u8]| {
            let mut bytes = hello(&ana, "Ana", &[], channel_key);
            bytes[..32].copy_from_slice(victim.id().as_bytes());
            bytes
        };
        let _ = connect_with(Box::new(client), |id| id == gm.id(), forged, WAIT);
        assert_eq!(master.join().unwrap().err(), Some(LanError::Handshake));
    });
}

#[test]
fn frames_cross_in_both_directions_even_at_the_largest_size() {
    let ((mut gm_tx, mut gm_rx), (mut ana_tx, mut ana_rx)) = linked();
    let big = Frame::Engine((0..MAX_FRAME - 1).map(|i| i as u8).collect());
    thread::scope(|scope| {
        let sent = big.clone();
        scope.spawn(move || {
            gm_tx.send(&Frame::Waiting).unwrap();
            gm_tx.send(&sent).unwrap();
            gm_tx
                .send(&Frame::Welcome {
                    campaign: Id::parse(&"ab".repeat(16)).unwrap(),
                })
                .unwrap();
        });
        assert_eq!(ana_rx.receive(|| MAX_FRAME).unwrap(), Frame::Waiting);
        assert_eq!(ana_rx.receive(|| MAX_FRAME).unwrap(), big);
        assert!(matches!(
            ana_rx.receive(|| MAX_FRAME).unwrap(),
            Frame::Welcome { .. }
        ));
    });
    ana_tx.send(&Frame::Ping).unwrap();
    assert_eq!(gm_rx.receive(|| 16).unwrap(), Frame::Ping);
}

#[test]
fn a_frame_over_the_limit_is_refused() {
    let ((mut gm_tx, _), (_, mut ana_rx)) = linked();
    thread::scope(|scope| {
        scope.spawn(move || {
            let _ = gm_tx.send(&Frame::Engine(vec![0; 5000]));
        });
        assert_eq!(ana_rx.receive(|| 4096), Err(LanError::Protocol));
        drop(ana_rx);
    });
}

/// Repassa bytes entre os dois lados e vira um bit de um pedaço depois que `tamper` é ligado.
fn relay() -> (
    TcpStream,
    TcpStream,
    std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };
    let (server, near) = pair();
    let (far, client) = pair();
    let tamper = Arc::new(AtomicBool::new(false));
    for (mut from, mut to) in [
        (near.try_clone().unwrap(), far.try_clone().unwrap()),
        (far, near),
    ] {
        let tamper = tamper.clone();
        thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(n @ 1..) = from.read(&mut buffer) {
                if tamper.swap(false, Ordering::SeqCst) {
                    buffer[n - 1] ^= 1;
                }
                if to.write_all(&buffer[..n]).is_err() {
                    break;
                }
            }
        });
    }
    (server, client, tamper)
}

#[test]
fn a_tampered_record_ends_the_channel() {
    let (gm, ana) = (Identity::temporary(), Identity::temporary());
    let (server, client, tamper) = relay();
    let (a, b) = thread::scope(|scope| {
        let master = scope.spawn(|| accept(server, &gm, "Mestre", WAIT));
        let player = connect(client, &ana, "Ana", fingerprint(gm.id()), WAIT);
        (master.join().unwrap().unwrap(), player.unwrap())
    });
    let (mut gm_tx, mut ana_rx) = (a.0, b.1);
    tamper.store(true, std::sync::atomic::Ordering::SeqCst);
    gm_tx.send(&Frame::Ping).unwrap();
    assert_eq!(ana_rx.receive(|| 64), Err(LanError::Protocol));
}

#[test]
fn garbage_during_the_handshake_is_an_error() {
    let gm = Identity::temporary();
    for junk in [&b""[..], b"\x00", b"\xff\xff", b"\x00\x05abcde", &[7; 5000]] {
        let (server, mut client) = pair();
        client.write_all(junk).unwrap();
        client.shutdown(std::net::Shutdown::Write).unwrap();
        assert!(accept(server, &gm, "Mestre", WAIT).is_err());
    }
}

#[test]
fn a_slow_handshake_is_cut_at_the_deadline() {
    let gm = Identity::temporary();
    let (server, mut client) = pair();
    let drip = thread::spawn(move || {
        for _ in 0..20 {
            if client.write_all(&[0]).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
    });
    let started = std::time::Instant::now();
    assert!(accept(server, &gm, "Mestre", Duration::from_millis(200)).is_err());
    assert!(started.elapsed() < Duration::from_millis(700));
    drip.join().unwrap();
}

#[test]
fn a_changed_proof_fails_the_handshake() {
    let me = crate::identity::Identity::temporary();
    let key = [7; 32];
    let mut bytes = crate::channel::hello(&me, "Ana", b"conta-a", &key);
    let peer = crate::channel::read_hello(&bytes, Some(&key)).unwrap();
    assert_eq!(
        (peer.name.as_str(), peer.proof.as_slice()),
        ("Ana", b"conta-a".as_slice())
    );
    *bytes.last_mut().unwrap() = b'b';
    assert!(crate::channel::read_hello(&bytes, Some(&key)).is_err());
}
