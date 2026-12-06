//! Mesa de testes: mestre e jogadores com conexões reais no próprio computador.
#![allow(dead_code)]

use std::{
    net::{Ipv4Addr, SocketAddrV4},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use cantinho_core::{
    command::Command,
    dice::{RollMode, RollSpec},
    id::Id,
    view::View,
};
use cantinho_host::{Host, OsEntropy, SystemClock};
use cantinho_lan::{identity::Identity, silent, Limits, Master, Notify, Player, Shared, Status};
use cantinho_store::MemoryStore;

pub type Device = Shared<MemoryStore, SystemClock, OsEntropy>;
pub type Gm = Master<MemoryStore, SystemClock, OsEntropy>;
pub type Guest = Player<MemoryStore, SystemClock, OsEntropy>;

/// Prazos curtos para os testes.
pub fn limits() -> Limits {
    Limits {
        retry: Duration::from_millis(50),
        retry_max: Duration::from_millis(200),
        ..Limits::default()
    }
}

pub fn until(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !ready() {
        assert!(Instant::now() < deadline, "não aconteceu: {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

pub fn device(identity: &Identity) -> Device {
    let host = Host::open(
        identity.id(),
        MemoryStore::default(),
        SystemClock,
        OsEntropy,
    )
    .unwrap();
    Arc::new(Mutex::new(host))
}

pub fn view(device: &Device, campaign: Id) -> Option<View> {
    device.lock().unwrap().snapshot(campaign)?.view
}

pub fn d20() -> Command {
    Command::Roll {
        spec: RollSpec {
            sides: 20,
            quantity: 1,
            modifier: 0,
            mode: RollMode::Sum,
        },
    }
}

pub fn local(port: u16) -> SocketAddrV4 {
    SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)
}

pub struct Table {
    pub identity: Arc<Identity>,
    pub host: Device,
    pub campaign: Id,
    pub master: Option<Gm>,
}

impl Table {
    pub fn new() -> Table {
        Table::with(limits())
    }

    pub fn with(limits: Limits) -> Table {
        Table::with_notice(limits, silent())
    }

    pub fn notifying(notice: Notify) -> Table {
        Table::with_notice(limits(), notice)
    }

    pub fn with_notice(limits: Limits, notice: Notify) -> Table {
        let identity = Arc::new(Identity::temporary());
        let host = device(&identity);
        let campaign = host
            .lock()
            .unwrap()
            .create_campaign("Mestre", "Mesa", "")
            .unwrap();
        let master = Master::open_with(
            host.clone(),
            identity.clone(),
            campaign,
            "Mestre",
            local(0),
            limits,
            notice,
        )
        .unwrap();
        Table {
            identity,
            host,
            campaign,
            master: Some(master),
        }
    }

    pub fn master(&self) -> &Gm {
        self.master.as_ref().unwrap()
    }

    pub fn code(&self) -> String {
        self.master().code(Ipv4Addr::LOCALHOST)
    }

    pub fn run(&self, command: Command) {
        self.host
            .lock()
            .unwrap()
            .execute(self.campaign, command)
            .unwrap();
        self.master().flush();
    }

    /// Um jogador novo que já pediu para entrar.
    pub fn knock(&self, name: &str) -> Seat {
        let seat = Seat::new(name, &self.code());
        until("pedido de entrada", || {
            self.master()
                .waiting()
                .iter()
                .any(|w| w.id == seat.identity.id())
        });
        seat
    }

    /// Um jogador já aceito e sincronizado.
    pub fn seat(&self, name: &str) -> Seat {
        let seat = self.knock(name);
        self.master().accept(seat.identity.id()).unwrap();
        until("mesa sincronizada", || {
            view(&seat.host, self.campaign).is_some()
        });
        seat
    }
}

pub struct Seat {
    pub identity: Arc<Identity>,
    pub host: Device,
    pub player: Guest,
}

impl Seat {
    pub fn new(name: &str, code: &str) -> Seat {
        Seat::notifying(name, code, silent())
    }

    pub fn notifying(name: &str, code: &str, notice: Notify) -> Seat {
        let identity = Arc::new(Identity::temporary());
        let host = device(&identity);
        let player =
            Player::join_with(host.clone(), identity.clone(), name, code, limits(), notice)
                .unwrap();
        Seat {
            identity,
            host,
            player,
        }
    }

    pub fn run(&self, campaign: Id, command: Command) {
        self.host
            .lock()
            .unwrap()
            .execute(campaign, command)
            .unwrap();
        self.player.flush();
    }

    pub fn wait_for(&self, status: Status) {
        until(&format!("{status:?}"), || self.player.status() == status);
    }
}
