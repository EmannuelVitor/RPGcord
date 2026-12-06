//! O lado do mestre: quem entra, quem aguarda e o vaivém com o `Host`.
//! Ordem das travas: primeiro o `Host`, depois a mesa.

use std::{
    collections::BTreeMap,
    io::ErrorKind,
    net::{IpAddr, Ipv4Addr, SocketAddrV4, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        Arc, Mutex, MutexGuard,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use cantinho_core::{
    command::Command,
    error::ErrorCode,
    id::{Id, PlayerId},
    protocol::decode,
};
use cantinho_host::{Clock, Host};
use cantinho_store::Storage;
use serde::Serialize;

use crate::{
    channel::{accept, Peer, Receiver},
    code::Code,
    frame::{Frame, MAX_FRAME},
    identity::{fingerprint, short_number, Identity},
    is_local,
    link::Link,
    lock, silent, Entropy, LanError, Limits, Notify, Shared, WAITING_FRAME,
};

const TICK: Duration = Duration::from_millis(20);

/// Quem pediu para entrar.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Waiting {
    pub id: PlayerId,
    pub name: String,
    /// O mesmo número aparece para o jogador.
    pub number: String,
}

struct Waiter {
    link: Link,
    name: String,
    from: IpAddr,
    since: Instant,
}

#[derive(Default)]
struct Seats {
    members: BTreeMap<PlayerId, Link>,
    waiting: BTreeMap<PlayerId, Waiter>,
    /// Endereços das conexões que ainda estão se apresentando.
    arriving: Vec<IpAddr>,
}

impl Seats {
    /// Quantas conexões deste endereço ainda não são de um membro.
    fn knocking(&self, from: IpAddr) -> usize {
        let arriving = self.arriving.iter().filter(|&&ip| ip == from).count();
        arriving + self.waiting.values().filter(|w| w.from == from).count()
    }
}

struct Inner<S: Storage, C: Clock, E: Entropy> {
    host: Shared<S, C, E>,
    me: Arc<Identity>,
    campaign: Id,
    name: String,
    limits: Limits,
    seats: Mutex<Seats>,
    notify: Notify,
    open: AtomicUsize,
    serial: AtomicU64,
    stopped: AtomicBool,
}

pub struct Master<S: Storage, C: Clock, E: Entropy> {
    inner: Arc<Inner<S, C, E>>,
    port: u16,
    accepting: Option<JoinHandle<()>>,
}

impl<S, C, E> Master<S, C, E>
where
    S: Storage + 'static,
    C: Clock + Send + 'static,
    E: Entropy + 'static,
{
    pub fn open(
        host: Shared<S, C, E>,
        me: Arc<Identity>,
        campaign: Id,
        name: &str,
        bind: SocketAddrV4,
    ) -> Result<Self, LanError> {
        Self::open_with(host, me, campaign, name, bind, Limits::default(), silent())
    }

    pub fn open_with(
        host: Shared<S, C, E>,
        me: Arc<Identity>,
        campaign: Id,
        name: &str,
        bind: SocketAddrV4,
        limits: Limits,
        notify: Notify,
    ) -> Result<Self, LanError> {
        let owns = lock(&host)
            .snapshot(campaign)
            .and_then(|s| s.view)
            .is_some_and(|view| view.gm == me.id());
        if !owns {
            return Err(LanError::Invalid);
        }
        let listener = TcpListener::bind(bind).map_err(|error| bind_error(error.kind()))?;
        listener.set_nonblocking(true).map_err(|_| LanError::Io)?;
        let port = listener.local_addr().map_err(|_| LanError::Io)?.port();
        let inner = Arc::new(Inner {
            host,
            me,
            campaign,
            name: name.to_string(),
            limits,
            seats: Mutex::default(),
            notify,
            open: AtomicUsize::new(0),
            serial: AtomicU64::new(0),
            stopped: AtomicBool::new(false),
        });
        let shared = inner.clone();
        let accepting = thread::spawn(move || listen(&shared, &listener));
        Ok(Master {
            inner,
            port,
            accepting: Some(accepting),
        })
    }

    pub fn code(&self, advertise: Ipv4Addr) -> String {
        Code {
            addr: SocketAddrV4::new(advertise, self.port),
            master: fingerprint(self.inner.me.id()),
        }
        .encode()
    }

    pub fn waiting(&self) -> Vec<Waiting> {
        lock(&self.inner.seats)
            .waiting
            .iter()
            .map(|(&id, waiter)| Waiting {
                id,
                name: waiter.name.clone(),
                number: short_number(id),
            })
            .collect()
    }

    pub fn connected(&self) -> Vec<PlayerId> {
        lock(&self.inner.seats).members.keys().copied().collect()
    }

    /// Aceitar põe a pessoa na campanha.
    pub fn accept(&self, id: PlayerId) -> Result<(), LanError> {
        let result = self.inner.welcome(id);
        (self.inner.notify)();
        result
    }

    pub fn reject(&self, id: PlayerId) -> Result<(), LanError> {
        let waiter = lock(&self.inner.seats).waiting.remove(&id);
        waiter.ok_or(LanError::Invalid)?.link.send(Frame::Rejected);
        (self.inner.notify)();
        Ok(())
    }

    /// Chame depois de agir no `Host`.
    pub fn flush(&self) {
        let mut host = lock(&self.inner.host);
        let mut seats = lock(&self.inner.seats);
        self.inner.deliver(&mut host, &mut seats);
    }
}

impl<S: Storage, C: Clock, E: Entropy> Inner<S, C, E> {
    /// Põe quem aguardava na campanha e à mesa.
    fn welcome(&self, id: PlayerId) -> Result<(), LanError> {
        let mut host = lock(&self.host);
        let mut seats = lock(&self.seats);
        let waiter = seats.waiting.remove(&id).ok_or(LanError::Invalid)?;
        let add = Command::AddMember {
            player: id,
            name: waiter.name,
        };
        match host.execute(self.campaign, add) {
            Ok(_) => {
                self.admit(&mut host, &mut seats, id, waiter.link);
                Ok(())
            }
            Err(error) => {
                waiter.link.send(Frame::Rejected);
                Err(match error {
                    ErrorCode::Storage => LanError::Storage,
                    _ => LanError::Rejected,
                })
            }
        }
    }
}

impl<S: Storage, C: Clock, E: Entropy> Drop for Master<S, C, E> {
    fn drop(&mut self) {
        self.inner.stopped.store(true, Ordering::SeqCst);
        // a porta só fica livre quando a thread que a escuta termina
        if let Some(accepting) = self.accepting.take() {
            let _ = accepting.join();
        }
        let seats = std::mem::take(&mut *lock(&self.inner.seats));
        seats.members.values().for_each(Link::cut);
        seats.waiting.values().for_each(|w| w.link.cut());
    }
}

fn listen<S, C, E>(inner: &Arc<Inner<S, C, E>>, listener: &TcpListener)
where
    S: Storage + 'static,
    C: Clock + Send + 'static,
    E: Entropy + 'static,
{
    while !inner.stopped.load(Ordering::SeqCst) {
        if inner.expire() {
            (inner.notify)();
        }
        let Ok((stream, from)) = listener.accept() else {
            thread::sleep(TICK);
            continue;
        };
        let local = matches!(from.ip(), IpAddr::V4(ip) if is_local(ip));
        if !local || inner.open.load(Ordering::SeqCst) >= inner.limits.connections {
            continue;
        }
        {
            let mut seats = lock(&inner.seats);
            if seats.knocking(from.ip()) >= inner.limits.per_address {
                continue;
            }
            seats.arriving.push(from.ip());
        }
        inner.open.fetch_add(1, Ordering::SeqCst);
        let inner = inner.clone();
        thread::spawn(move || {
            inner.serve(stream, from.ip());
            inner.open.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

impl<S: Storage, C: Clock, E: Entropy> Inner<S, C, E> {
    /// Cuida de uma conexão do começo ao fim, na thread dela.
    fn serve(&self, stream: TcpStream, from: IpAddr) {
        let serial = self.serial.fetch_add(1, Ordering::SeqCst);
        let entered = self.greet(stream, from, serial);
        {
            let mut seats = lock(&self.seats);
            if let Some(index) = seats.arriving.iter().position(|&ip| ip == from) {
                seats.arriving.swap_remove(index);
            }
        }
        if let Some((id, receiver)) = entered {
            (self.notify)();
            self.read(id, serial, receiver);
            self.leave(id, serial);
            (self.notify)();
        }
    }

    /// Aperto de mão e lugar à mesa (ou na fila).
    fn greet(&self, stream: TcpStream, from: IpAddr, serial: u64) -> Option<(PlayerId, Receiver)> {
        stream.set_nonblocking(false).ok()?;
        let (sender, receiver, peer) =
            accept(stream, &self.me, &self.name, self.limits.handshake).ok()?;
        if peer.id == self.me.id() || receiver.silence(self.limits.silence).is_err() {
            return None;
        }
        let link = Link::start(sender, serial, &self.limits).ok()?;
        let id = peer.id;
        self.enter(peer, from, link).then_some((id, receiver))
    }

    /// Membro entra direto; os outros aguardam, se houver lugar.
    fn enter(&self, peer: Peer, from: IpAddr, link: Link) -> bool {
        let mut host = lock(&self.host);
        let mut seats = lock(&self.seats);
        if self.stopped.load(Ordering::SeqCst) {
            return false;
        }
        if members(&host, self.campaign).contains(&peer.id) {
            self.admit(&mut host, &mut seats, peer.id, link);
            return true;
        }
        if seats.waiting.len() >= self.limits.queue && !seats.waiting.contains_key(&peer.id) {
            return false;
        }
        link.send(Frame::Waiting);
        let waiter = Waiter {
            link,
            name: peer.name,
            from,
            since: Instant::now(),
        };
        if let Some(old) = seats.waiting.insert(peer.id, waiter) {
            old.link.cut();
        }
        true
    }

    fn admit(&self, host: &mut Host<S, C, E>, seats: &mut Seats, id: PlayerId, link: Link) {
        link.send(Frame::Welcome {
            campaign: self.campaign,
        });
        if let Some(old) = seats.members.insert(id, link) {
            old.cut();
        }
        let _ = host.peer_connected(id);
        self.deliver(host, seats);
    }

    /// Entrega a saída do motor e solta quem deixou de ser membro.
    fn deliver(&self, host: &mut Host<S, C, E>, seats: &mut Seats) {
        for message in host.take_outbox() {
            if let Some(link) = seats.members.get(&message.to) {
                link.send(Frame::Engine(message.bytes));
            }
        }
        let members = members(host, self.campaign);
        seats.members.retain(|id, _| members.contains(id));
    }

    fn is_member_link(&self, id: PlayerId, serial: u64) -> bool {
        lock(&self.seats)
            .members
            .get(&id)
            .is_some_and(|link| link.serial == serial)
    }

    /// Ainda tem lugar à mesa ou na fila.
    fn is_seated(&self, id: PlayerId, serial: u64) -> bool {
        let seats = lock(&self.seats);
        seats.members.get(&id).is_some_and(|l| l.serial == serial)
            || seats
                .waiting
                .get(&id)
                .is_some_and(|w| w.link.serial == serial)
    }

    /// Enquanto a saída de um membro está cheia, nada mais dele é atendido: sem isso, quem pede
    /// e não lê faria a fila crescer sem limite.
    fn wait_for_room(&self, id: PlayerId, serial: u64) {
        let queued = lock(&self.seats)
            .members
            .get(&id)
            .map(|link| link.queued.clone());
        let Some(queued) = queued else {
            return;
        };
        while queued.load(Ordering::SeqCst) > self.limits.backlog && self.is_member_link(id, serial)
        {
            thread::sleep(TICK);
        }
    }

    fn read(&self, id: PlayerId, serial: u64, mut receiver: Receiver) {
        loop {
            self.wait_for_room(id, serial);
            let limit = || {
                if self.is_member_link(id, serial) {
                    MAX_FRAME
                } else {
                    WAITING_FRAME
                }
            };
            let bytes = match receiver.receive(limit) {
                // quem foi removido não segura a conexão com sinais de vida
                Ok(Frame::Ping) if self.is_seated(id, serial) => continue,
                Ok(Frame::Engine(bytes)) => bytes,
                _ => return,
            };
            let ours = decode(&bytes).is_ok_and(|envelope| envelope.campaign == self.campaign);
            let mut host = lock(&self.host);
            if !ours || !self.is_member_link(id, serial) {
                return;
            }
            if host.receive(id, &bytes) == Err(ErrorCode::Protocol) {
                return;
            }
            self.deliver(&mut host, &mut lock(&self.seats));
            drop(host);
            (self.notify)();
        }
    }

    fn leave(&self, id: PlayerId, serial: u64) {
        let mut seats = lock(&self.seats);
        if seats.members.get(&id).is_some_and(|l| l.serial == serial) {
            if let Some(link) = seats.members.remove(&id) {
                link.cut();
            }
        }
        if seats
            .waiting
            .get(&id)
            .is_some_and(|w| w.link.serial == serial)
        {
            if let Some(waiter) = seats.waiting.remove(&id) {
                waiter.link.cut();
            }
        }
    }

    /// Diz se alguém deixou de aguardar.
    fn expire(&self) -> bool {
        let mut seats: MutexGuard<Seats> = lock(&self.seats);
        let before = seats.waiting.len();
        seats.waiting.retain(|_, waiter| {
            let fresh = waiter.since.elapsed() < self.limits.waiting;
            if !fresh {
                waiter.link.cut();
            }
            fresh
        });
        seats.waiting.len() != before
    }
}

fn members<S: Storage, C: Clock, E: Entropy>(host: &Host<S, C, E>, campaign: Id) -> Vec<PlayerId> {
    host.snapshot(campaign)
        .and_then(|snapshot| snapshot.view)
        .map(|view| view.members.into_keys().collect())
        .unwrap_or_default()
}

fn bind_error(kind: ErrorKind) -> LanError {
    match kind {
        // no Windows, uma porta de uma faixa reservada dá "sem permissão"
        ErrorKind::AddrInUse | ErrorKind::PermissionDenied => LanError::Busy,
        _ => LanError::Io,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_the_system_refuses_counts_as_busy() {
        assert_eq!(bind_error(ErrorKind::AddrInUse), LanError::Busy);
        // no Windows, uma porta de uma faixa reservada
        assert_eq!(bind_error(ErrorKind::PermissionDenied), LanError::Busy);
        assert_eq!(bind_error(ErrorKind::AddrNotAvailable), LanError::Io);
    }
}
