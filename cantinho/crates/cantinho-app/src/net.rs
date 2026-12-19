//! A mesa na rede: abrir como mestre, entrar como jogador e sair.

use std::{
    net::{Ipv4Addr, SocketAddrV4},
    thread,
    time::{Duration, Instant},
};

use cantinho_core::{
    command::Command,
    error::ErrorCode,
    id::{Id, PlayerId},
};
use cantinho_host::{OsEntropy, SystemClock};
use cantinho_lan::{
    code::Code,
    identity::{short_number, Identity},
    Limits, Master, Player, Status,
};

use crate::{App, Error, NetState, Store};

/// Quanto esperar o mestre confirmar a saída.
const FAREWELL: Duration = Duration::from_secs(3);

/// Por onde a mesa está ligada.
pub(crate) enum How<L> {
    /// Rede local, com o que só ela tem: o endereço anunciado ou o código digitado.
    Lan(L),
    Internet,
}

pub(crate) enum Net {
    Master {
        master: Master<Store, SystemClock, OsEntropy>,
        campaign: Id,
        how: How<Ipv4Addr>,
    },
    Player {
        player: Player<Store, SystemClock, OsEntropy>,
        how: How<String>,
        target: Option<Id>,
    },
}

impl Net {
    fn campaign(&self) -> Option<Id> {
        match self {
            Net::Master { campaign, .. } => Some(*campaign),
            Net::Player { player, target, .. } => match player.status() {
                Status::Online { campaign } => Some(campaign),
                _ => *target,
            },
        }
    }

    pub(crate) fn state(&self, me: &Identity) -> NetState {
        match self {
            Net::Master {
                master,
                campaign,
                how,
            } => NetState::Master {
                campaign: *campaign,
                code: match how {
                    How::Lan(advertise) => master.code(*advertise),
                    How::Internet => String::new(),
                },
                online: matches!(how, How::Internet),
                local_only: matches!(how, How::Lan(ip) if ip.is_loopback()),
                waiting: master.waiting(),
                connected: master.connected(),
            },
            Net::Player { player, how, .. } => NetState::Player {
                campaign: self.campaign(),
                status: player.status(),
                online: matches!(how, How::Internet),
                number: short_number(me.id()),
            },
        }
    }
}

impl App {
    /// Abre a minha campanha. Em `127.0.0.1` só este PC alcança; em outro endereço, a rede local.
    pub fn open_network(&mut self, campaign: Id, advertise: Ipv4Addr) -> Result<(), Error> {
        let name = self.name()?;
        // reabrir esta mesa precisa soltar a porta antes; outra conexão só cai se a nova abrir
        if matches!(&self.net, Some(Net::Master { campaign: c, .. }) if *c == campaign) {
            self.disconnect();
        }
        let port = self.config.ports.get(&campaign).copied().unwrap_or(0);
        let listen = if advertise.is_loopback() {
            advertise
        } else {
            Ipv4Addr::UNSPECIFIED
        };
        let master = Master::open_with(
            self.host.clone(),
            self.me.clone(),
            campaign,
            &name,
            SocketAddrV4::new(listen, port),
            Limits::default(),
            self.notify.clone(),
        )?;
        let chosen = Code::parse(&master.code(advertise))?.addr.port();
        self.config.change(|data| {
            data.ports.insert(campaign, chosen);
        })?;
        self.net = Some(Net::Master {
            master,
            campaign,
            how: How::Lan(advertise),
        });
        Ok(())
    }

    /// Esquece a porta guardada: a próxima abertura escolhe outra, e o código muda.
    pub fn forget_port(&mut self, campaign: Id) -> Result<(), Error> {
        self.config.change(|data| {
            data.ports.remove(&campaign);
        })
    }

    pub fn join(&mut self, code: &str) -> Result<(), Error> {
        self.connect(code, None)
    }

    /// Volta a uma mesa em que já entrei, com o último código.
    pub fn reconnect(&mut self, campaign: Id) -> Result<(), Error> {
        let code = self.config.codes.get(&campaign).cloned();
        self.connect(&code.ok_or(ErrorCode::NotFound)?, Some(campaign))
    }

    fn connect(&mut self, code: &str, target: Option<Id>) -> Result<(), Error> {
        let name = self.name()?;
        let code = Code::parse(code)?.encode();
        self.disconnect();
        let player = Player::join_with(
            self.host.clone(),
            self.me.clone(),
            &name,
            &code,
            Limits::default(),
            self.notify.clone(),
        )?;
        self.net = Some(Net::Player {
            player,
            how: How::Lan(code),
            target,
        });
        Ok(())
    }

    pub fn disconnect(&mut self) {
        self.net = None;
    }

    /// Fecha a conexão se ela for desta campanha.
    pub(crate) fn close(&mut self, campaign: Id) {
        if self.net.as_ref().and_then(Net::campaign) == Some(campaign) {
            self.disconnect();
        }
    }

    pub fn accept(&mut self, id: PlayerId) -> Result<(), Error> {
        Ok(self.master()?.accept(id)?)
    }

    pub fn reject(&mut self, id: PlayerId) -> Result<(), Error> {
        Ok(self.master()?.reject(id)?)
    }

    fn master(&self) -> Result<&Master<Store, SystemClock, OsEntropy>, Error> {
        match &self.net {
            Some(Net::Master { master, .. }) => Ok(master),
            _ => Err(ErrorCode::Forbidden.into()),
        }
    }

    /// Entrega à rede o que acabou de ser feito.
    pub(crate) fn flush(&self) {
        match &self.net {
            Some(Net::Master { master, .. }) => master.flush(),
            Some(Net::Player { player, .. }) => player.flush(),
            None => {}
        }
    }

    /// Guarda a mesa em que se entrou e o código que deu certo.
    pub(crate) fn remember_code(&mut self) -> Result<(), Error> {
        let Some(Net::Player {
            player,
            how: How::Lan(code),
            target,
        }) = &mut self.net
        else {
            return Ok(());
        };
        let Status::Online { campaign } = player.status() else {
            return Ok(());
        };
        *target = Some(campaign);
        if self.config.codes.get(&campaign) == Some(code) {
            return Ok(());
        }
        let code = code.clone();
        self.config.change(|data| {
            data.codes.insert(campaign, code);
        })
    }

    /// Sai de uma mesa em que jogo e a apaga deste aparelho. Conectado, avisa o mestre antes.
    pub fn leave(&mut self, campaign: Id) -> Result<(), Error> {
        let summary = self
            .host()
            .campaigns()
            .into_iter()
            .find(|c| c.campaign == campaign)
            .ok_or(ErrorCode::NotFound)?;
        if summary.is_gm {
            return Err(ErrorCode::Forbidden.into());
        }
        let online = matches!(
            &self.net,
            Some(Net::Player { player, .. }) if player.status() == (Status::Online { campaign })
        );
        // depois de sair o jogador já não diz de que mesa era
        let ours = self.net.as_ref().and_then(Net::campaign) == Some(campaign);
        // sem visão ainda não há de que sair
        if online && self.host().execute(campaign, Command::Leave).is_ok() {
            self.flush();
            let deadline = Instant::now() + FAREWELL;
            while Instant::now() < deadline
                && self
                    .host()
                    .snapshot(campaign)
                    .is_some_and(|s| s.view.is_some())
            {
                thread::sleep(Duration::from_millis(20));
            }
        }
        if ours {
            self.disconnect();
        }
        self.forget(campaign)
    }
}
