//! As campanhas do mestre na conta: o que sobe, o que desce e o que precisa de uma escolha.
//!
//! A rede roda sem prender o aplicativo: [`Cloud`] divide com o [`crate::App`] o `Host` e os vínculos,
//! e só os trava para ler ou gravar.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use cantinho_cloud::{digest, CloudError, Head, Put, Remote, Stored};
use cantinho_core::{error::ErrorCode, id::Id};
use cantinho_host::{Host, OsEntropy, SystemClock};
use serde::{Deserialize, Serialize};

use crate::{config, Device, Error, Store};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CloudState {
    Local,
    Synced,
    Pending,
    Conflict,
    RemoteOnly,
    Gone,
}

/// Qual lado fica quando os dois mudaram. O outro vira uma cópia.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Keep {
    Mine,
    Cloud,
}

/// O que este aparelho sabe de uma campanha enviada.
#[derive(Clone, Default, Serialize, Deserialize)]
struct Link {
    user: String,
    /// A última versão da nuvem que este aparelho conhece; 0 antes do primeiro envio.
    version: u64,
    /// O resumo do que havia na nuvem nessa versão.
    cloud: String,
    /// Como a campanha estava aqui quando ficou igual à nuvem.
    local: String,
    /// O que se tentou enviar por último: se a resposta se perder, reconhece o próprio envio.
    sending: Option<String>,
}

impl Link {
    fn is(&self, head: &Head) -> bool {
        head.version == self.version && head.digest == self.cloud
    }
}

#[derive(Default)]
struct Known {
    links: BTreeMap<Id, Link>,
    /// A conta logada e o que a nuvem dela tinha na última passada.
    user: Option<String>,
    heads: Option<Vec<Head>>,
}

#[derive(Clone)]
pub struct Cloud {
    host: Device,
    file: PathBuf,
    known: Arc<Mutex<Known>>,
    /// Uma operação de nuvem por vez.
    turn: Arc<Mutex<()>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Cloud {
    pub(crate) fn open(dir: &Path, host: Device) -> Result<Cloud, Error> {
        let file = dir.join("nuvem.json");
        let links = match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| ErrorCode::Storage)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(_) => return Err(ErrorCode::Storage.into()),
        };
        Ok(Cloud {
            host,
            file,
            known: Arc::new(Mutex::new(Known {
                links,
                ..Known::default()
            })),
            turn: Arc::default(),
        })
    }

    /// `None` sem conta. `local` é `None` para campanha que não está neste aparelho.
    pub(crate) fn state_of(&self, campaign: Id) -> Option<CloudState> {
        let known = lock(&self.known);
        let user = known.user.as_ref()?;
        let Some(link) = known.links.get(&campaign).filter(|l| l.user == *user) else {
            return Some(CloudState::Local);
        };
        let changed = self.export(campaign).map(|(_, d)| d != link.local);
        let Some(heads) = &known.heads else {
            return Some(CloudState::Pending);
        };
        Some(match find(heads, campaign) {
            None if link.version == 0 => CloudState::Pending,
            None => CloudState::Gone,
            Some(head) if !link.is(head) => {
                let ours = link.sending.as_ref() == Some(&head.digest);
                if changed == Some(true) && !ours {
                    CloudState::Conflict
                } else {
                    CloudState::Pending
                }
            }
            Some(_) if changed == Some(true) => CloudState::Pending,
            Some(_) => CloudState::Synced,
        })
    }

    /// Campanhas da conta que não estão neste aparelho.
    pub(crate) fn remote_only(&self) -> Vec<(Id, String)> {
        let known = lock(&self.known);
        let local: Vec<Id> = lock(&self.host)
            .campaigns()
            .iter()
            .map(|c| c.campaign)
            .collect();
        let heads = known.heads.iter().flatten();
        heads
            .filter_map(|head| Some((Id::parse(&head.id)?, head.name.clone())))
            .filter(|(id, _)| !local.contains(id))
            .collect()
    }

    pub fn signed_out(&self) {
        let mut known = lock(&self.known);
        known.user = None;
        known.heads = None;
    }

    /// A pessoa pediu para esta campanha subir (de novo, se tinha sido apagada da nuvem).
    pub fn send(&self, remote: &dyn Remote, campaign: Id) -> Result<(), Error> {
        let _turn = lock(&self.turn);
        self.export(campaign).ok_or(ErrorCode::Forbidden)?;
        let link = Link {
            user: remote.user().into(),
            ..Link::default()
        };
        self.link(campaign, Some(link))?;
        let heads = self.look(remote)?;
        self.step(remote, campaign, &heads)
    }

    /// Uma passada: envia o que mudou aqui e baixa o que mudou lá. Uma campanha com problema não
    /// para as outras.
    pub fn sync(&self, remote: &dyn Remote) -> Result<(), Error> {
        let _turn = lock(&self.turn);
        let heads = self.look(remote)?;
        let mine: Vec<Id> = {
            let known = lock(&self.known);
            let links = known.links.iter();
            links
                .filter(|(_, link)| link.user == remote.user())
                .map(|(&id, _)| id)
                .collect()
        };
        let mut result = Ok(());
        for campaign in mine {
            result = result.and(self.step(remote, campaign, &heads));
        }
        self.look(remote)?;
        result
    }

    pub fn download(&self, remote: &dyn Remote, campaign: Id) -> Result<(), Error> {
        let _turn = lock(&self.turn);
        let stored = fetch(remote, campaign)?;
        if lock(&self.host)
            .campaigns()
            .iter()
            .any(|c| c.campaign == campaign)
        {
            return Err(Error::Exists);
        }
        self.adopt(remote, lock(&self.host), campaign, &stored)?;
        self.look(remote)?;
        Ok(())
    }

    pub fn resolve(&self, remote: &dyn Remote, campaign: Id, keep: Keep) -> Result<(), Error> {
        let _turn = lock(&self.turn);
        let stored = fetch(remote, campaign)?;
        match keep {
            Keep::Mine => {
                lock(&self.host).copy_backup(stored.body.as_bytes())?;
                self.fetch_images(remote);
                self.link(
                    campaign,
                    Some(Link {
                        user: remote.user().into(),
                        version: stored.head.version,
                        cloud: stored.head.digest.clone(),
                        ..Link::default()
                    }),
                )?;
                self.upload(remote, campaign, Some(&stored.head))?;
            }
            Keep::Cloud => {
                // a cópia e a troca numa trava só: uma edição não cai entre as duas
                let mut host = lock(&self.host);
                let mine = host.export_backup(campaign)?;
                host.copy_backup(&mine)?;
                self.adopt(remote, host, campaign, &stored)?;
            }
        }
        self.look(remote)?;
        Ok(())
    }

    pub fn delete(&self, remote: &dyn Remote, campaign: Id) -> Result<(), Error> {
        let _turn = lock(&self.turn);
        remote.delete(&campaign.to_string())?;
        self.link(campaign, None)?;
        self.look(remote)?;
        Ok(())
    }

    fn look(&self, remote: &dyn Remote) -> Result<Vec<Head>, Error> {
        let heads = remote.list()?;
        let mut known = lock(&self.known);
        known.user = Some(remote.user().into());
        known.heads = Some(heads.clone());
        Ok(heads)
    }

    fn step(&self, remote: &dyn Remote, campaign: Id, heads: &[Head]) -> Result<(), Error> {
        let Some(link) = lock(&self.known).links.get(&campaign).cloned() else {
            return Ok(());
        };
        let Some((_, now)) = self.export(campaign) else {
            return Ok(());
        };
        let changed = now != link.local;
        match find(heads, campaign) {
            None if link.version == 0 => self.upload(remote, campaign, None),
            None => Ok(()),
            Some(head) if link.sending.as_ref() == Some(&head.digest) => {
                // era o nosso envio, com a resposta perdida
                self.link(
                    campaign,
                    Some(Link {
                        version: head.version,
                        cloud: head.digest.clone(),
                        local: head.digest.clone(),
                        sending: None,
                        ..link
                    }),
                )
            }
            Some(head) if link.is(head) => {
                if changed {
                    self.upload(remote, campaign, Some(head))
                } else {
                    Ok(())
                }
            }
            Some(_) if !changed => {
                let stored = fetch(remote, campaign)?;
                // se mudou aqui enquanto baixava, é conflito e nada se troca
                let host = lock(&self.host);
                if digest(&host.export_backup(campaign)?) != link.local {
                    return Ok(());
                }
                self.adopt(remote, host, campaign, &stored)
            }
            Some(_) => Ok(()),
        }?;
        self.fetch_images(remote);
        Ok(())
    }

    fn upload(&self, remote: &dyn Remote, campaign: Id, base: Option<&Head>) -> Result<(), Error> {
        let (body, local, name, images) = {
            let host = lock(&self.host);
            let bytes = host.export_backup(campaign)?;
            let name = host
                .campaigns()
                .into_iter()
                .find(|c| c.campaign == campaign);
            let name = name.and_then(|c| c.name).ok_or(ErrorCode::NotFound)?;
            let local = digest(&bytes);
            let body = String::from_utf8(bytes).map_err(|_| ErrorCode::Storage)?;
            (body, local, name, host.images_of(campaign))
        };
        // as imagens primeiro: a campanha nunca aparece na nuvem apontando para o que falta
        if !images.is_empty() {
            let there = remote.images()?;
            for hash in images.difference(&there) {
                let bytes = lock(&self.host).image(hash);
                if let Some(bytes) = bytes {
                    remote.put_image(hash, &bytes)?;
                }
            }
        }
        let before = lock(&self.known).links.get(&campaign).cloned();
        let link = Link {
            user: remote.user().into(),
            sending: Some(local.clone()),
            ..before.unwrap_or_default()
        };
        self.link(campaign, Some(link.clone()))?;
        if let Put::Saved(version) = remote.put(&campaign.to_string(), &name, &body, base)? {
            let done = Link {
                version,
                cloud: local.clone(),
                local,
                sending: None,
                ..link
            };
            self.link(campaign, Some(done))?;
        }
        Ok(())
    }

    /// Recebe o `Host` já travado, para nada mudar entre o que se conferiu, a troca e o resumo.
    fn adopt(
        &self,
        remote: &dyn Remote,
        mut host: MutexGuard<'_, Host<Store, SystemClock, OsEntropy>>,
        campaign: Id,
        stored: &Stored,
    ) -> Result<(), Error> {
        host.adopt_backup(campaign, stored.body.as_bytes())?;
        let local = digest(&host.export_backup(campaign)?);
        drop(host);
        let link = Link {
            user: remote.user().into(),
            version: stored.head.version,
            cloud: stored.head.digest.clone(),
            local,
            sending: None,
        };
        self.link(campaign, Some(link))?;
        self.fetch_images(remote);
        Ok(())
    }

    /// O que não vier agora é tentado de novo na próxima passada.
    fn fetch_images(&self, remote: &dyn Remote) {
        let missing = {
            let known = lock(&self.known);
            let host = lock(&self.host);
            let mut missing = std::collections::BTreeSet::new();
            for (&campaign, link) in &known.links {
                if link.user == remote.user() {
                    missing.extend(host.images_of(campaign));
                }
            }
            missing.retain(|hash| host.image(hash).is_none());
            missing
        };
        for hash in missing {
            match remote.get_image(&hash) {
                Ok(bytes) => drop(lock(&self.host).put_image(&hash, &bytes)),
                Err(CloudError::Offline) => return,
                Err(_) => {}
            }
        }
    }

    /// A campanha como sairia agora, e o seu resumo; só existe para quem mestra.
    fn export(&self, campaign: Id) -> Option<(String, String)> {
        let bytes = lock(&self.host).export_backup(campaign).ok()?;
        let sum = digest(&bytes);
        Some((String::from_utf8(bytes).ok()?, sum))
    }

    fn link(&self, campaign: Id, link: Option<Link>) -> Result<(), Error> {
        let mut known = lock(&self.known);
        let mut next = known.links.clone();
        match link {
            Some(link) => next.insert(campaign, link),
            None => next.remove(&campaign),
        };
        let bytes = serde_json::to_vec_pretty(&next).map_err(|_| ErrorCode::Storage)?;
        config::write(&self.file, &bytes).map_err(|_| ErrorCode::Storage)?;
        known.links = next;
        Ok(())
    }
}

fn find(heads: &[Head], campaign: Id) -> Option<&Head> {
    let id = campaign.to_string();
    heads.iter().find(|head| head.id == id)
}

fn fetch(remote: &dyn Remote, campaign: Id) -> Result<Stored, Error> {
    let stored = remote.fetch(&campaign.to_string())?;
    Ok(stored.ok_or(ErrorCode::NotFound)?)
}
