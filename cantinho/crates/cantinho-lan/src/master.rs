//! O lado do mestre: quem entra, quem aguarda e o vaivém com o `Host`.
//! Ordem das travas: primeiro o `Host`, depois a mesa.

use std::{
    collections::BTreeMap,
    net::{Ipv4Addr, SocketAddrV4},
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
    channel::{accept_boxed, Peer, Receiver},
    code::Code,
    conn::{Accept, Conn, Tcp},
    frame::{Frame, MAX_FRAME},
    identity::{fingerprint, short_number, Identity},
    link::Link,
    lock, silent, Entropy, LanError, Limits, Notify, Shared, WAITING_FRAME,
};

const TICK: Duration = Duration::from_millis(20);

/// O que fazer com quem terminou o aperto de mão.
pub enum Entry {
    /// Membro entra; os outros aguardam o mestre aceitar.
    Ask,
    /// Entra já, virando membro se ainda não era. Com `replaces`, toma o lugar que a mesma pessoa
    /// tinha por outro aparelho.
    Admit {
        replaces: Option<PlayerId>,
    },
    Refuse,
    /// Não dá para saber agora: a conexão cai e a pessoa tenta de novo.
    Later,
}

pub trait Door: Send + Sync {
    fn knock(&self, peer: &Peer) -> Entry;

    /// Quem deixou de poder estar à mesa desde a última vez. Perguntado o tempo todo.
    fn evicted(&self) -> Vec<PlayerId> {
        Vec::new()
    }
}

/// A porta da rede local.
struct Approval;

impl Door for Approval {
    fn knock(&self, _: &Peer) -> Entry {
        Entry::Ask
    }
}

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
    from: String,
    since: Instant,
}

#[derive(Default)]
struct Seats {
    members: BTreeMap<PlayerId, Link>,
    waiting: BTreeMap<PlayerId, Waiter>,
    /// Endereços das conexões que ainda estão se apresentando.
    arriving: Vec<String>,
}

impl Seats {
    /// Quantas conexões deste endereço ainda não são de um membro.
    fn knocking(&self, from: &str) -> usize {
        let arriving = self.arriving.iter().filter(|other| *other == from).count();
        arriving + self.waiting.values().filter(|w| w.from == from).count()
    }
}

struct Inner<S: Storage, C: Clock, E: Entropy> {
    host: Shared<S, C, E>,
    me: Arc<Identity>,
    campaign: Id,
    name: String,
    door: Arc<dyn Door>,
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
        let (listener, port) = Tcp::bind(bind)?;
        let door = Arc::new(Approval);
        let mut master = Self::open_on(
            host,
            me,
            campaign,
            name,
            Box::new(listener),
            door,
            limits,
            notify,
        )?;
        master.port = port;
        Ok(master)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn open_on(
        host: Shared<S, C, E>,
        me: Arc<Identity>,
        campaign: Id,
        name: &str,
        listener: Box<dyn Accept>,
        door: Arc<dyn Door>,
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
        let inner = Arc::new(Inner {
            host,
            me,
            campaign,
            name: name.to_string(),
            door,
            limits,
            seats: Mutex::default(),
            notify,
            open: AtomicUsize::new(0),
            serial: AtomicU64::new(0),
            stopped: AtomicBool::new(false),
        });
        let shared = inner.clone();
        let accepting = thread::spawn(move || listen(&shared, listener));
        Ok(Master {
            inner,
            port: 0,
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

fn listen<S, C, E>(inner: &Arc<Inner<S, C, E>>, mut listener: Box<dyn Accept>)
where
    S: Storage + 'static,
    C: Clock + Send + 'static,
    E: Entropy + 'static,
{
    while !inner.stopped.load(Ordering::SeqCst) {
        let expired = inner.expire();
        if inner.evict() || expired {
            (inner.notify)();
        }
        let Some(conn) = listener.accept(TICK) else {
            continue;
        };
        if inner.open.load(Ordering::SeqCst) >= inner.limits.connections {
            continue;
        }
        let from = conn.origin();
        {
            let mut seats = lock(&inner.seats);
            if seats.knocking(&from) >= inner.limits.per_address {
                continue;
            }
            seats.arriving.push(from.clone());
        }
        inner.open.fetch_add(1, Ordering::SeqCst);
        let inner = inner.clone();
        thread::spawn(move || {
            inner.serve(conn, from);
            inner.open.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

impl<S: Storage, C: Clock, E: Entropy> Inner<S, C, E> {
    /// Cuida de uma conexão do começo ao fim, na thread dela.
    fn serve(&self, conn: Box<dyn Conn>, from: String) {
        let serial = self.serial.fetch_add(1, Ordering::SeqCst);
        let entered = self.greet(conn, from.clone(), serial);
        {
            let mut seats = lock(&self.seats);
            if let Some(index) = seats.arriving.iter().position(|other| *other == from) {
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
    fn greet(
        &self,
        conn: Box<dyn Conn>,
        from: String,
        serial: u64,
    ) -> Option<(PlayerId, Receiver)> {
        let (sender, receiver, peer) =
            accept_boxed(conn, &self.me, &self.name, self.limits.handshake).ok()?;
        if peer.id == self.me.id() || receiver.silence(self.limits.silence).is_err() {
            return None;
        }
        let link = Link::start(sender, serial, &self.limits).ok()?;
        let id = peer.id;
        self.enter(peer, from, link).then_some((id, receiver))
    }

    /// Diz se alguém foi tirado.
    fn evict(&self) -> bool {
        let gone = self.door.evicted();
        if gone.is_empty() {
            return false;
        }
        let mut host = lock(&self.host);
        let mut seats = lock(&self.seats);
        for player in gone {
            // quem já não era membro não muda nada
            let _ = host.execute(self.campaign, Command::RemoveMember { player });
        }
        self.deliver(&mut host, &mut seats);
        true
    }

    /// Faz de quem chegou um membro, no lugar que já tinha ou num novo.
    fn take_place(
        &self,
        host: &mut Host<S, C, E>,
        seats: &mut Seats,
        peer: &Peer,
        replaces: Option<PlayerId>,
    ) -> bool {
        match replaces.filter(|old| members(host, self.campaign).contains(old)) {
            Some(old) => {
                if host.move_member(self.campaign, old, peer.id).is_err() {
                    return false;
                }
                if let Some(link) = seats.members.remove(&old) {
                    link.send(Frame::Elsewhere);
                }
                true
            }
            None => {
                let add = Command::AddMember {
                    player: peer.id,
                    name: peer.name.clone(),
                };
                host.execute(self.campaign, add).is_ok()
            }
        }
    }

    fn enter(&self, peer: Peer, from: String, link: Link) -> bool {
        // a porta pode ir à internet: é consultada antes de qualquer trava
        let entry = self.door.knock(&peer);
        let mut host = lock(&self.host);
        let mut seats = lock(&self.seats);
        if self.stopped.load(Ordering::SeqCst) {
            return false;
        }
        let member = members(&host, self.campaign).contains(&peer.id);
        let admitted = match entry {
            Entry::Ask => member,
            Entry::Admit { replaces } => {
                member || self.take_place(&mut host, &mut seats, &peer, replaces)
            }
            Entry::Refuse => false,
            Entry::Later => return false,
        };
        if admitted {
            self.admit(&mut host, &mut seats, peer.id, link);
            return true;
        }
        if !matches!(entry, Entry::Ask) {
            link.send(Frame::Rejected);
            return false;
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
