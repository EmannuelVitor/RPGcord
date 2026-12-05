//! O estado do aplicativo, sem tela: quem sou, as campanhas deste aparelho e a mesa aberta.
#![forbid(unsafe_code)]

mod config;
mod error;
mod state;

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use cantinho_core::{authority::Backup, command::Command, error::ErrorCode, id::Id, text};
use cantinho_host::{Host, OsEntropy, SystemClock};
use cantinho_lan::{identity::Identity, Notify, Shared};
use cantinho_store::{FileStore, Storage};
use serde_json::Value;

use config::Config;
pub use error::Error;
pub use state::{AppState, CampaignItem};

type Store = Box<dyn Storage>;
type Device = Shared<Store, SystemClock, OsEntropy>;

const NAME_CHARS: usize = 80;

pub struct App {
    me: Arc<Identity>,
    host: Device,
    config: Config,
    #[allow(dead_code)]
    notify: Notify,
}

impl App {
    /// Abre (ou começa) os dados guardados em `dir`.
    pub fn open(dir: PathBuf, notify: Notify) -> Result<App, Error> {
        let me = Arc::new(Identity::load_or_create(&dir)?);
        let config = Config::load(&dir)?;
        let store: Store =
            Box::new(FileStore::open(dir.join("dados")).map_err(|_| ErrorCode::Storage)?);
        let host = Host::open(me.id(), store, SystemClock, OsEntropy)?;
        Ok(App {
            me,
            host: Arc::new(Mutex::new(host)),
            config,
            notify,
        })
    }

    fn host(&self) -> MutexGuard<'_, Host<Store, SystemClock, OsEntropy>> {
        self.host.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// O que a tela desenha; `selected` é a campanha que ela está mostrando.
    pub fn state(&mut self, selected: Option<Id>) -> Result<AppState, Error> {
        let mut host = self.host();
        // a tela sempre pede o estado inteiro; os eventos não são usados
        host.take_events();
        let campaigns = host
            .campaigns()
            .into_iter()
            .map(|summary| CampaignItem {
                has_code: self.config.codes.contains_key(&summary.campaign),
                summary,
            })
            .collect();
        Ok(AppState {
            me: self.me.id(),
            name: self.config.name.clone(),
            campaigns,
            snapshot: selected.and_then(|campaign| host.snapshot(campaign)),
        })
    }

    pub fn set_name(&mut self, name: &str) -> Result<(), Error> {
        let name = text::clean_line(name, NAME_CHARS);
        if name.is_empty() {
            return Err(ErrorCode::Invalid.into());
        }
        self.config.change(|data| data.name = Some(name))
    }

    fn name(&self) -> Result<String, Error> {
        self.config.name.clone().ok_or(ErrorCode::Invalid.into())
    }

    pub fn create_campaign(&mut self, name: &str, description: &str) -> Result<Id, Error> {
        let mine = self.name()?;
        Ok(self.host().create_campaign(&mine, name, description)?)
    }

    pub fn execute(&mut self, campaign: Id, command: Value) -> Result<(), Error> {
        let command: Command = serde_json::from_value(command).map_err(|_| ErrorCode::Invalid)?;
        self.host().execute(campaign, command)?;
        Ok(())
    }

    /// Apaga deste aparelho uma campanha minha (ou um arquivo estragado).
    pub fn delete(&mut self, campaign: Id) -> Result<(), Error> {
        let summary = self
            .host()
            .campaigns()
            .into_iter()
            .find(|c| c.campaign == campaign)
            .ok_or(ErrorCode::NotFound)?;
        if !(summary.is_gm || summary.damaged) {
            return Err(ErrorCode::Forbidden.into());
        }
        self.forget(campaign)
    }

    fn forget(&mut self, campaign: Id) -> Result<(), Error> {
        self.host().forget_campaign(campaign)?;
        self.config.change(|data| {
            data.codes.remove(&campaign);
            data.ports.remove(&campaign);
        })
    }

    pub fn backup(&self, campaign: Id) -> Result<Vec<u8>, Error> {
        Ok(self.host().export_backup(campaign)?)
    }

    /// Sem `replace`, uma campanha que já existe fica como está.
    pub fn restore(&mut self, bytes: &[u8], replace: bool) -> Result<Id, Error> {
        let campaign = Backup::read(bytes, self.me.id())?.campaign();
        let mut host = self.host();
        if !replace && host.campaigns().iter().any(|c| c.campaign == campaign) {
            return Err(Error::Exists);
        }
        Ok(host.restore_backup(bytes, replace)?)
    }
}
