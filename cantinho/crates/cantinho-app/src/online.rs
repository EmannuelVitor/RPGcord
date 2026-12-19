//! A mesa pela internet: a mesma mesa da rede local, com o servidor dizendo quem pode entrar.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use cantinho_cloud::{Accounts, CloudError, Joined, MemberDevice, Tables};
use cantinho_core::{
    command::Command,
    error::ErrorCode,
    id::{Id, PlayerId},
};
use cantinho_lan::{
    channel::Peer,
    conn::{Accept, Dial},
    Door, Entry, Limits, Master, Player,
};

use crate::{
    config,
    net::{How, Net},
    App, Error,
};

/// O que a mesa pela internet precisa da conta e do servidor.
pub trait Internet: Send + Sync {
    fn tables(&self) -> Result<Box<dyn Tables>, CloudError>;
    fn acceptor(&self, campaign: &str) -> Box<dyn Accept>;
    fn dialer(&self, campaign: &str, key: &str) -> Arc<dyn Dial>;
    /// De quanto em quanto tempo o mestre confere se alguém deixou de ser membro.
    fn recheck(&self) -> Duration {
        Duration::from_secs(10)
    }
}

impl Internet for Arc<Accounts> {
    fn tables(&self) -> Result<Box<dyn Tables>, CloudError> {
        Accounts::tables(self)
    }
    fn acceptor(&self, campaign: &str) -> Box<dyn Accept> {
        Accounts::acceptor(self, campaign)
    }
    fn dialer(&self, campaign: &str, key: &str) -> Arc<dyn Dial> {
        Accounts::dialer(self, campaign, key)
    }
}

fn limits() -> Limits {
    Limits {
        handshake: Duration::from_secs(20),
        silence: Duration::from_secs(60),
        ..Limits::default()
    }
}

/// Por qual aparelho cada conta está sentada numa mesa minha.
type Seated = BTreeMap<String, PlayerId>;

/// A porta de uma mesa minha: entra quem o servidor diz que é membro, pelo aparelho dele.
pub(crate) struct Members {
    net: Arc<dyn Internet>,
    campaign: Id,
    file: PathBuf,
    seated: Mutex<Seated>,
    checked: Mutex<Instant>,
}

impl Members {
    fn load(dir: &Path, net: Arc<dyn Internet>, campaign: Id) -> Result<Members, Error> {
        let file = dir.join(format!("mesa-{campaign}.json"));
        let seated = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| ErrorCode::Storage)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Seated::default(),
            Err(_) => return Err(ErrorCode::Storage.into()),
        };
        Ok(Members {
            net,
            campaign,
            file,
            seated: Mutex::new(seated),
            checked: Mutex::new(Instant::now()),
        })
    }

    fn seated(&self) -> MutexGuard<'_, Seated> {
        self.seated.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save(&self, seated: &Seated) -> Result<(), Error> {
        let bytes = serde_json::to_vec(seated).map_err(|_| ErrorCode::Storage)?;
        config::write(&self.file, &bytes).map_err(|_| ErrorCode::Storage.into())
    }

    fn devices(&self) -> Result<Vec<MemberDevice>, CloudError> {
        self.net
            .tables()?
            .member_devices(&self.campaign.to_string())
    }
}

impl Door for Members {
    fn knock(&self, peer: &Peer) -> Entry {
        let Ok(account) = std::str::from_utf8(&peer.proof) else {
            return Entry::Refuse;
        };
        // sem resposta do servidor não se sabe: a pessoa tenta de novo
        let Ok(devices) = self.devices() else {
            return Entry::Later;
        };
        let key = peer.id.to_string();
        if !devices.iter().any(|d| d.account == account && d.key == key) {
            return Entry::Refuse;
        }
        let mut seated = self.seated();
        let mut next = seated.clone();
        let before = next.insert(account.into(), peer.id);
        if self.save(&next).is_err() {
            return Entry::Later;
        }
        *seated = next;
        Entry::Admit {
            replaces: before.filter(|&old| old != peer.id),
        }
    }

    fn evicted(&self) -> Vec<PlayerId> {
        {
            let mut checked = self.checked.lock().unwrap_or_else(PoisonError::into_inner);
            if checked.elapsed() < self.net.recheck() {
                return Vec::new();
            }
            *checked = Instant::now();
        }
        // quem se sentar durante a consulta fica para a próxima
        let before = self.seated().clone();
        if before.is_empty() {
            return Vec::new();
        }
        let Ok(devices) = self.devices() else {
            return Vec::new();
        };
        let accounts: BTreeSet<&str> = devices.iter().map(|d| d.account.as_str()).collect();
        let mut seated = self.seated();
        let mut gone = Vec::new();
        seated.retain(|account, key| {
            let stays = accounts.contains(account.as_str()) || before.get(account) != Some(key);
            if !stays {
                gone.push(*key);
            }
            stays
        });
        if !gone.is_empty() {
            let _ = self.save(&seated);
        }
        gone
    }
}

impl App {
    /// Abre a minha campanha para quem tem convite, pela internet.
    pub fn open_online(&mut self, net: &Arc<dyn Internet>, campaign: Id) -> Result<(), Error> {
        let name = self.name()?;
        let me = self.me.id().to_string();
        net.tables()?.open_table(&campaign.to_string(), &me)?;
        let members = Arc::new(Members::load(&self.dir, net.clone(), campaign)?);
        self.disconnect();
        let master = Master::open_on(
            self.host.clone(),
            self.me.clone(),
            campaign,
            &name,
            net.acceptor(&campaign.to_string()),
            members,
            limits(),
            self.notify.clone(),
        )?;
        self.net = Some(Net::Master {
            master,
            campaign,
            how: How::Internet,
        });
        Ok(())
    }

    /// O código de convite em vigor. Com `fresh`, ou se não há um, gera outro e o anterior cai.
    pub fn invite(
        &mut self,
        net: &Arc<dyn Internet>,
        campaign: Id,
        fresh: bool,
    ) -> Result<String, Error> {
        match self.config.invites.get(&campaign) {
            Some(code) if !fresh => Ok(code.clone()),
            _ => {
                let code = net.tables()?.new_invite(&campaign.to_string())?;
                self.config.change(|data| {
                    data.invites.insert(campaign, code.clone());
                })?;
                Ok(code)
            }
        }
    }

    /// Tira alguém da mesa. Se entrou pela internet, sai também do servidor.
    pub fn remove_member(
        &mut self,
        net: &Arc<dyn Internet>,
        campaign: Id,
        player: PlayerId,
        block: bool,
    ) -> Result<(), Error> {
        let members = Members::load(&self.dir, net.clone(), campaign)?;
        let account = members
            .seated()
            .iter()
            .find(|(_, &key)| key == player)
            .map(|(account, _)| account.clone());
        if let Some(account) = account {
            net.tables()?
                .remove_member(&campaign.to_string(), &account, block)?;
        }
        let result = self
            .host()
            .execute(campaign, Command::RemoveMember { player });
        self.flush();
        result?;
        Ok(())
    }

    /// Entra numa mesa com um código de convite.
    pub fn join_online(&mut self, net: &Arc<dyn Internet>, code: &str) -> Result<(), Error> {
        self.name()?;
        let tables = net.tables()?;
        // antes do convite: o mestre só reconhece aparelho registrado
        tables.register_device(&self.me.id().to_string())?;
        let joined = tables.join_table(code)?;
        let campaign = Id::parse(&joined.campaign).ok_or(ErrorCode::Invalid)?;
        self.config.change(|data| {
            data.online.insert(campaign, joined.host_key.clone());
        })?;
        self.connect_online(net, campaign, &joined.host_key)
    }

    /// Volta a uma mesa da internet em que esta conta já joga.
    pub fn reconnect_online(&mut self, net: &Arc<dyn Internet>, campaign: Id) -> Result<(), Error> {
        let id = campaign.to_string();
        let key = match self.config.online.get(&campaign) {
            Some(key) => key.clone(),
            None => {
                let mine = net.tables()?.mine()?;
                let found = mine.into_iter().find(|t| t.campaign == id);
                let key = found.ok_or(ErrorCode::NotFound)?.host_key;
                self.config.change(|data| {
                    data.online.insert(campaign, key.clone());
                })?;
                key
            }
        };
        self.connect_online(net, campaign, &key)
    }

    /// Procura o mestre de chave `host_key`. Quem decide se entro é ele.
    pub fn connect_online(
        &mut self,
        net: &Arc<dyn Internet>,
        campaign: Id,
        host_key: &str,
    ) -> Result<(), Error> {
        let name = self.name()?;
        let master = PlayerId::parse(host_key).ok_or(ErrorCode::Invalid)?;
        let tables = net.tables()?;
        let me = self.me.id().to_string();
        tables.register_device(&me)?;
        self.disconnect();
        let player = Player::join_on(
            self.host.clone(),
            self.me.clone(),
            &name,
            net.dialer(&campaign.to_string(), &me),
            master,
            tables.user().as_bytes().to_vec(),
            limits(),
            self.notify.clone(),
        )?;
        self.net = Some(Net::Player {
            player,
            how: How::Internet,
            target: Some(campaign),
        });
        Ok(())
    }

    /// Atualiza a lista de mesas da internet em que esta conta joga.
    pub fn refresh_tables(&mut self, net: &Arc<dyn Internet>) -> Result<(), Error> {
        self.set_tables(&net.tables()?.mine()?);
        Ok(())
    }

    /// Como [`App::refresh_tables`], para quem já fez a consulta sem prender o `App`.
    pub fn set_tables(&mut self, mine: &[Joined]) {
        self.tables = mine.iter().filter_map(|t| Id::parse(&t.campaign)).collect();
    }
}
