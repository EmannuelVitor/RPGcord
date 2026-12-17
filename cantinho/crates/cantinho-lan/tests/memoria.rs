//! A mesma mesa sobre uma conexão que não é TCP.

mod common;

use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    net::Shutdown,
    sync::{
        mpsc::{channel, Receiver, Sender},
        Arc, Condvar, Mutex,
    },
    time::{Duration, Instant},
};

use cantinho_core::command::Command;
use cantinho_lan::{
    channel::Peer,
    conn::{Accept, Conn, Dial},
    identity::Identity,
    silent, Door, Entry, LanError, Master, Player, Status,
};
use common::*;

/// Um sentido da conversa.
#[derive(Default)]
struct Pipe {
    state: Mutex<(VecDeque<u8>, bool)>,
    changed: Condvar,
}

impl Pipe {
    fn close(&self) {
        self.state.lock().unwrap().1 = true;
        self.changed.notify_all();
    }
}

#[derive(Clone)]
struct End {
    incoming: Arc<Pipe>,
    outgoing: Arc<Pipe>,
    timeout: Arc<Mutex<Option<Duration>>>,
}

fn pair() -> (End, End) {
    let (a, b) = (Arc::new(Pipe::default()), Arc::new(Pipe::default()));
    let end = |incoming: &Arc<Pipe>, outgoing: &Arc<Pipe>| End {
        incoming: incoming.clone(),
        outgoing: outgoing.clone(),
        timeout: Arc::default(),
    };
    (end(&a, &b), end(&b, &a))
}

impl Read for End {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let deadline = self.timeout.lock().unwrap().map(|t| Instant::now() + t);
        let mut state = self.incoming.state.lock().unwrap();
        loop {
            if !state.0.is_empty() {
                let n = buffer.len().min(state.0.len());
                for (slot, byte) in buffer.iter_mut().zip(state.0.drain(..n)) {
                    *slot = byte;
                }
                return Ok(n);
            }
            if state.1 {
                return Ok(0);
            }
            if deadline.is_some_and(|d| Instant::now() >= d) {
                return Err(io::ErrorKind::TimedOut.into());
            }
            let wait = Duration::from_millis(10);
            state = self.incoming.changed.wait_timeout(state, wait).unwrap().0;
        }
    }
}

impl Write for End {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut state = self.outgoing.state.lock().unwrap();
        if state.1 {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        state.0.extend(bytes);
        self.outgoing.changed.notify_all();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Conn for End {
    fn read_timeout(&self, limit: Option<Duration>) -> io::Result<()> {
        *self.timeout.lock().unwrap() = limit;
        Ok(())
    }

    fn write_timeout(&self, _: Option<Duration>) -> io::Result<()> {
        Ok(())
    }

    fn try_clone(&self) -> io::Result<Box<dyn Conn>> {
        Ok(Box::new(self.clone()))
    }

    fn shutdown(&self, how: Shutdown) {
        if how != Shutdown::Write {
            self.incoming.close();
        }
        self.outgoing.close();
    }

    fn origin(&self) -> String {
        "memoria".into()
    }
}

struct Incoming(Receiver<End>);

impl Accept for Incoming {
    fn accept(&mut self, wait: Duration) -> Option<Box<dyn Conn>> {
        let end = self.0.recv_timeout(wait).ok()?;
        Some(Box::new(end))
    }
}

struct Outgoing(Mutex<Sender<End>>);

impl Dial for Outgoing {
    fn dial(&self, _: Duration) -> Result<Box<dyn Conn>, LanError> {
        let (mine, theirs) = pair();
        let sent = self.0.lock().unwrap().send(theirs);
        sent.map_err(|_| LanError::Io)?;
        Ok(Box::new(mine))
    }
}

/// Deixa entrar só quem traz a senha.
struct Password;

impl Door for Password {
    fn knock(&self, peer: &Peer) -> Entry {
        if peer.proof == b"senha" {
            Entry::Admit { replaces: None }
        } else {
            Entry::Refuse
        }
    }
}

fn table(proof: &[u8]) -> (Table, Gm, Arc<Identity>, Device, Guest) {
    let t = Table::new();
    let (sender, receiver) = channel();
    let master = Master::open_on(
        t.host.clone(),
        t.identity.clone(),
        t.campaign,
        "Mestre",
        Box::new(Incoming(receiver)),
        Arc::new(Password),
        limits(),
        silent(),
    )
    .unwrap();
    let me = Arc::new(Identity::temporary());
    let host = device(&me);
    let player = Player::join_on(
        host.clone(),
        me.clone(),
        "Ana",
        Arc::new(Outgoing(Mutex::new(sender))),
        t.identity.id(),
        proof.to_vec(),
        limits(),
        silent(),
    )
    .unwrap();
    (t, master, me, host, player)
}

#[test]
fn a_table_works_over_any_conn() {
    let (t, master, me, host, player) = table(b"senha");
    until("visão no jogador", || view(&host, t.campaign).is_some());
    assert!(master.waiting().is_empty());
    assert_eq!(master.connected(), [me.id()]);
    host.lock().unwrap().execute(t.campaign, d20()).unwrap();
    player.flush();
    until("rolagem no mestre", || {
        view(&t.host, t.campaign).unwrap().rolls.len() == 1
    });
}

#[test]
fn refused_peer_gets_no_frames_from_the_engine() {
    let (t, master, me, host, player) = table(b"errada");
    until("recusa", || player.status() == Status::Rejected);
    t.host
        .lock()
        .unwrap()
        .execute(
            t.campaign,
            Command::SetJournal {
                content: "segredo".into(),
            },
        )
        .unwrap();
    master.flush();
    assert!(master.connected().is_empty() && master.waiting().is_empty());
    assert!(!view(&t.host, t.campaign)
        .unwrap()
        .members
        .contains_key(&me.id()));
    assert!(host.lock().unwrap().campaigns().is_empty());
}
