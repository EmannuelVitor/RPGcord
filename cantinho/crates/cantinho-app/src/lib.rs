//! O estado do aplicativo, sem tela: quem sou, as campanhas deste aparelho e a mesa aberta.
#![forbid(unsafe_code)]

mod config;
mod error;
mod net;
mod online;
mod state;
mod sync;

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use cantinho_core::{
    authority::Backup, command::Command, error::ErrorCode, id::Id, map::ImageRef, note::Note, text,
    view,
};
use cantinho_host::{Host, OsEntropy, Summary, SystemClock};
use cantinho_lan::{identity::Identity, Notify, Shared};
use cantinho_store::{FileStore, Storage};
use serde_json::Value;

use config::Config;
pub use error::Error;
use net::Net;
pub use online::Internet;
pub use state::{catalog, AppState, CampaignItem, Catalog, NetState, PresetItem};
pub use sync::{Cloud, CloudState, Keep};

type Store = Box<dyn Storage>;
type Device = Shared<Store, SystemClock, OsEntropy>;

const NAME_CHARS: usize = 80;

pub struct App {
    dir: PathBuf,
    /// As mesas da internet em que a conta joga, da última consulta.
    tables: Vec<Id>,
    me: Arc<Identity>,
    host: Device,
    config: Config,
    cloud: Cloud,
    notify: Notify,
    /// A conexão aberta; uma por vez.
    net: Option<Net>,
}

impl App {
    /// Abre (ou começa) os dados guardados em `dir`.
    pub fn open(dir: PathBuf, notify: Notify) -> Result<App, Error> {
        let me = Arc::new(Identity::load_or_create(&dir)?);
        let config = Config::load(&dir)?;
        let store: Store =
            Box::new(FileStore::open(dir.join("dados")).map_err(|_| ErrorCode::Storage)?);
        let host = Host::open(me.id(), store, SystemClock, OsEntropy)?;
        let host = Arc::new(Mutex::new(host));
        let cloud = Cloud::open(&dir, host.clone())?;
        Ok(App {
            dir,
            tables: Vec::new(),
            me,
            host,
            config,
            cloud,
            notify,
            net: None,
        })
    }

    /// As campanhas na conta. Pode ser usado em outra thread, sem prender o `App`.
    pub fn cloud(&self) -> Cloud {
        self.cloud.clone()
    }

    fn host(&self) -> MutexGuard<'_, Host<Store, SystemClock, OsEntropy>> {
        self.host.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// O que a tela desenha; `selected` é a campanha que ela está mostrando.
    pub fn state(&mut self, selected: Option<Id>) -> Result<AppState, Error> {
        // não guardar o código não impede de ver a mesa; a próxima chamada tenta de novo
        if let Err(error) = self.remember_code() {
            eprintln!("cantinho: não guardou o código da mesa: {error:?}");
        }
        let net = self.net.as_ref().map(|net| net.state(&self.me));
        let mut host = self.host();
        // a tela sempre pede o estado inteiro; os eventos não são usados
        host.take_events();
        let summaries = host.campaigns();
        // a nuvem trava o host por conta própria
        drop(host);
        let mut campaigns: Vec<CampaignItem> = summaries
            .into_iter()
            .map(|summary| CampaignItem {
                has_code: self.config.codes.contains_key(&summary.campaign),
                online: self.config.online.contains_key(&summary.campaign),
                cloud: summary
                    .is_gm
                    .then(|| self.cloud.state_of(summary.campaign))
                    .flatten(),
                summary,
            })
            .collect();
        // mesas da conta que este aparelho ainda não abriu
        let unseen: Vec<CampaignItem> = self
            .tables
            .iter()
            .filter(|id| !campaigns.iter().any(|c| c.summary.campaign == **id))
            .map(|&campaign| CampaignItem {
                summary: Summary {
                    campaign,
                    name: None,
                    gm: None,
                    is_gm: false,
                    damaged: false,
                },
                has_code: false,
                online: true,
                cloud: None,
            })
            .collect();
        campaigns.extend(unseen);
        let remote = self.cloud.remote_only().into_iter();
        campaigns.extend(remote.map(|(campaign, name)| CampaignItem {
            summary: Summary {
                campaign,
                name: Some(name),
                gm: None,
                is_gm: true,
                damaged: false,
            },
            has_code: false,
            online: false,
            cloud: Some(CloudState::RemoteOnly),
        }));
        let host = self.host();
        let mut snapshot = selected.and_then(|campaign| host.snapshot(campaign));
        if let Some(snapshot) = &mut snapshot {
            if let Some(seen) = &mut snapshot.view {
                view::expect(seen, snapshot.pending.iter().map(|p| &p.command));
            }
        }
        Ok(AppState {
            me: self.me.id(),
            name: self.config.name.clone(),
            campaigns,
            snapshot,
            net,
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
        let campaign = self.host().create_campaign(&mine, name, description)?;
        self.flush();
        Ok(campaign)
    }

    pub fn execute(&mut self, campaign: Id, command: Value) -> Result<(), Error> {
        let command: Command = serde_json::from_value(command).map_err(|_| ErrorCode::Invalid)?;
        let result = self.host().execute(campaign, command);
        self.flush();
        result?;
        Ok(())
    }

    /// A minha nota; sem compartilhar, não sai deste aparelho.
    pub fn save_note(&mut self, campaign: Id, note: Value) -> Result<(), Error> {
        let note: Note = serde_json::from_value(note).map_err(|_| ErrorCode::Invalid)?;
        let result = self
            .host()
            .save_note(campaign, &note.content, note.with_gm, note.with);
        self.flush();
        Ok(result?)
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
        self.close(campaign);
        self.forget(campaign)
    }

    fn forget(&mut self, campaign: Id) -> Result<(), Error> {
        self.host().forget_campaign(campaign)?;
        self.config.change(|data| {
            data.codes.remove(&campaign);
            data.ports.remove(&campaign);
            data.online.remove(&campaign);
            data.invites.remove(&campaign);
        })
    }

    /// O modelo de ficha da campanha, num arquivo que pode ser importado de volta.
    pub fn template_file(&self, campaign: Id) -> Result<Vec<u8>, Error> {
        let view = self.host().snapshot(campaign).and_then(|s| s.view);
        let template = view.ok_or(ErrorCode::NotFound)?.template;
        serde_json::to_vec_pretty(&template).map_err(|_| ErrorCode::Storage.into())
    }

    /// Guarda uma imagem já reduzida pela tela; quem decide se serve é o `Host`.
    pub fn add_image(&mut self, bytes: &[u8], width: u16, height: u16) -> Result<ImageRef, Error> {
        Ok(self.host().add_image(bytes, width, height)?)
    }

    /// `None` enquanto os bytes não chegaram a este aparelho.
    pub fn image(&self, hash: &str) -> Option<Vec<u8>> {
        self.host().image(hash)
    }

    pub fn backup(&self, campaign: Id) -> Result<Vec<u8>, Error> {
        Ok(self.host().export_backup(campaign)?)
    }

    /// Sem `replace`, uma campanha que já existe fica como está.
    pub fn restore(&mut self, bytes: &[u8], replace: bool) -> Result<Id, Error> {
        let campaign = Backup::read(bytes, self.me.id())?.campaign();
        if !replace
            && self
                .host()
                .campaigns()
                .iter()
                .any(|c| c.campaign == campaign)
        {
            return Err(Error::Exists);
        }
        self.close(campaign);
        Ok(self.host().restore_backup(bytes, replace)?)
    }
}
