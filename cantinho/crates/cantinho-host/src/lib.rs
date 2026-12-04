//! A única porta das interfaces para o núcleo: grava antes de adotar e de enviar.
#![forbid(unsafe_code)]

use std::{
    collections::{BTreeMap, BTreeSet},
    time::{SystemTime, UNIX_EPOCH},
};

use cantinho_core::{
    authority::{Authority, Backup},
    bestiary::Secrets,
    command::Command,
    env::{Entropy, Env},
    error::ErrorCode,
    id::{Id, PlayerId},
    note::Note,
    protocol::{decode, Event, Outbound, Transition},
    replica::{Pending, Replica},
    state::State,
    view::{view_for, View},
};
use cantinho_store::Storage;
use serde::Serialize;

pub trait Clock {
    fn now_ms(&self) -> u64;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as u64)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OsEntropy;

impl Entropy for OsEntropy {
    fn fill(&mut self, buf: &mut [u8]) {
        // sem sorteio do sistema não há como seguir com segurança
        getrandom::fill(buf).expect("fonte aleatória do sistema");
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Summary {
    pub campaign: Id,
    pub name: Option<String>,
    pub gm: Option<PlayerId>,
    pub is_gm: bool,
    pub damaged: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Snapshot {
    pub view: Option<View>,
    pub pending: Vec<Pending>,
    /// A minha nota, compartilhada ou não.
    pub note: Note,
    /// Bestiário e NPCs: só no aparelho do mestre.
    pub secrets: Option<Secrets>,
}

enum Slot {
    Gm(Authority),
    Player(Replica),
    /// Arquivo que não deu para ler: fica como está.
    Damaged,
}

impl Slot {
    /// Só adota o arquivo se ele for desta campanha e desta identidade.
    fn read(me: PlayerId, campaign: Id, bytes: &[u8]) -> Slot {
        if let Ok(authority) = Authority::from_bytes(bytes) {
            let state = authority.state();
            if state.id == campaign && state.gm == me {
                return Slot::Gm(authority);
            }
        } else if let Ok(replica) = Replica::from_bytes(bytes) {
            if replica.campaign() == campaign && replica.me() == me {
                return Slot::Player(replica);
            }
        }
        Slot::Damaged
    }
}

pub struct Host<S: Storage, C: Clock, E: Entropy> {
    me: PlayerId,
    store: S,
    clock: C,
    entropy: E,
    campaigns: BTreeMap<Id, Slot>,
    outbox: Vec<Outbound>,
    events: Vec<Event>,
}

impl<S: Storage, C: Clock, E: Entropy> Host<S, C, E> {
    pub fn open(me: PlayerId, store: S, clock: C, entropy: E) -> Result<Self, ErrorCode> {
        let mut campaigns = BTreeMap::new();
        for key in store.keys().map_err(|_| ErrorCode::Storage)? {
            let Some(campaign) = Id::parse(&key) else {
                continue;
            };
            let slot = match store.load(&key) {
                Ok(Some(bytes)) => Slot::read(me, campaign, &bytes),
                _ => Slot::Damaged,
            };
            campaigns.insert(campaign, slot);
        }
        Ok(Host {
            me,
            store,
            clock,
            entropy,
            campaigns,
            outbox: Vec::new(),
            events: Vec::new(),
        })
    }

    pub fn new_id(&mut self) -> Id {
        Id::random(&mut self.entropy)
    }

    pub fn create_campaign(
        &mut self,
        my_name: &str,
        name: &str,
        description: &str,
    ) -> Result<Id, ErrorCode> {
        let campaign = self.new_id();
        let state = State::new(campaign, self.me, my_name, name, description)?;
        let authority = Authority::new(state);
        self.save(campaign, &authority.to_bytes())?;
        self.campaigns.insert(campaign, Slot::Gm(authority));
        self.events.push(Event::Changed { campaign });
        Ok(campaign)
    }

    pub fn join_campaign(&mut self, campaign: Id, gm: PlayerId) -> Result<(), ErrorCode> {
        if gm == self.me || self.campaigns.contains_key(&campaign) {
            return Err(ErrorCode::Invalid);
        }
        let replica = Replica::new(campaign, self.me, gm);
        self.save(campaign, &replica.to_bytes())?;
        // o transporte pode já estar ligado: pede a mesa agora
        self.outbox.extend(replica.connected(gm).outbound);
        self.campaigns.insert(campaign, Slot::Player(replica));
        self.events.push(Event::Changed { campaign });
        Ok(())
    }

    /// Apaga a campanha deste aparelho, a pedido de quem usa.
    pub fn forget_campaign(&mut self, campaign: Id) -> Result<(), ErrorCode> {
        if !self.campaigns.contains_key(&campaign) {
            return Err(ErrorCode::NotFound);
        }
        self.store
            .remove(&campaign.to_string())
            .map_err(|_| ErrorCode::Storage)?;
        self.campaigns.remove(&campaign);
        self.events.push(Event::Changed { campaign });
        Ok(())
    }

    pub fn campaigns(&self) -> Vec<Summary> {
        self.campaigns
            .iter()
            .map(|(&campaign, slot)| {
                let (name, gm, damaged) = match slot {
                    Slot::Gm(a) => (Some(a.state().name.clone()), Some(a.state().gm), false),
                    Slot::Player(r) => (r.view().map(|v| v.name.clone()), Some(r.gm()), false),
                    Slot::Damaged => (None, None, true),
                };
                Summary {
                    campaign,
                    name,
                    gm,
                    is_gm: gm == Some(self.me),
                    damaged,
                }
            })
            .collect()
    }

    pub fn execute(&mut self, campaign: Id, command: Command) -> Result<Id, ErrorCode> {
        // a nota só sai por `save_note`, que guarda o que não é compartilhado
        if matches!(command, Command::PublishNote { .. }) {
            return Err(ErrorCode::Invalid);
        }
        let id = self.new_id();
        match self.campaigns.get(&campaign).ok_or(ErrorCode::NotFound)? {
            Slot::Gm(authority) => {
                let mut env = Env {
                    now_ms: self.clock.now_ms(),
                    entropy: &mut self.entropy,
                };
                let transition = authority.local(id, &command, &mut env)?;
                let changed = transition.next != *authority;
                self.commit_gm(campaign, transition, changed)?;
            }
            Slot::Player(replica) => {
                let transition = replica.local(id, command)?;
                self.commit_player(campaign, transition, true)?;
            }
            Slot::Damaged => return Err(ErrorCode::Storage),
        }
        Ok(id)
    }

    pub fn save_note(
        &mut self,
        campaign: Id,
        content: &str,
        with_gm: bool,
        with: BTreeSet<PlayerId>,
    ) -> Result<(), ErrorCode> {
        let id = self.new_id();
        let note = Note {
            content: content.to_string(),
            with_gm,
            with,
        };
        let now_ms = self.clock.now_ms();
        match self.campaigns.get(&campaign).ok_or(ErrorCode::NotFound)? {
            Slot::Gm(authority) => {
                let mut env = Env {
                    now_ms,
                    entropy: &mut self.entropy,
                };
                let transition = authority.save_note(id, note, &mut env)?;
                let changed = transition.next != *authority;
                self.commit_gm(campaign, transition, changed)
            }
            Slot::Player(replica) => {
                let transition = replica.save_note(id, note, now_ms)?;
                let changed = transition.next != *replica;
                self.commit_player(campaign, transition, changed)
            }
            Slot::Damaged => Err(ErrorCode::Storage),
        }
    }

    /// Cópia de segurança da campanha, com os segredos do mestre. O arquivo não é cifrado.
    pub fn export_backup(&self, campaign: Id) -> Result<Vec<u8>, ErrorCode> {
        match self.campaigns.get(&campaign).ok_or(ErrorCode::NotFound)? {
            Slot::Gm(authority) => Ok(authority.backup()),
            Slot::Player(_) => Err(ErrorCode::Forbidden),
            Slot::Damaged => Err(ErrorCode::Storage),
        }
    }

    /// Substituir uma campanha que já existe, mesmo danificada, exige `replace`.
    pub fn restore_backup(&mut self, bytes: &[u8], replace: bool) -> Result<Id, ErrorCode> {
        let backup = Backup::read(bytes, self.me)?;
        let campaign = backup.campaign();
        let existing = self.campaigns.get(&campaign);
        if existing.is_some() && !replace {
            return Err(ErrorCode::Invalid);
        }
        let current = match existing {
            Some(Slot::Gm(authority)) => Some(authority),
            _ => None,
        };
        let mut env = Env {
            now_ms: self.clock.now_ms(),
            entropy: &mut self.entropy,
        };
        let transition = Authority::restore(backup, current, &mut env);
        self.commit_gm(campaign, transition, true)?;
        Ok(campaign)
    }

    /// Mensagem entregue pelo transporte, que já conferiu a identidade de `from`.
    pub fn receive(&mut self, from: PlayerId, bytes: &[u8]) -> Result<(), ErrorCode> {
        let campaign = decode(bytes)?.campaign;
        match self.campaigns.get(&campaign).ok_or(ErrorCode::NotFound)? {
            Slot::Gm(authority) => {
                let mut env = Env {
                    now_ms: self.clock.now_ms(),
                    entropy: &mut self.entropy,
                };
                let transition = authority.receive(from, bytes, &mut env)?;
                let changed = transition.next != *authority;
                self.commit_gm(campaign, transition, changed)
            }
            Slot::Player(replica) => {
                let transition = replica.receive(from, bytes)?;
                let changed = transition.next != *replica;
                self.commit_player(campaign, transition, changed)
            }
            Slot::Damaged => Err(ErrorCode::Storage),
        }
    }

    /// O transporte avisa que `peer` está alcançável.
    pub fn peer_connected(&mut self, peer: PlayerId) -> Result<(), ErrorCode> {
        for slot in self.campaigns.values() {
            if let Slot::Player(replica) = slot {
                self.outbox.extend(replica.connected(peer).outbound);
            }
        }
        Ok(())
    }

    pub fn snapshot(&self, campaign: Id) -> Option<Snapshot> {
        match self.campaigns.get(&campaign)? {
            Slot::Gm(a) => Some(Snapshot {
                view: view_for(a.state(), self.me),
                pending: Vec::new(),
                note: a.note().clone(),
                secrets: Some(a.secrets()),
            }),
            Slot::Player(r) => Some(Snapshot {
                view: r.view().cloned(),
                pending: r.pending().to_vec(),
                note: r.note().clone(),
                secrets: None,
            }),
            Slot::Damaged => None,
        }
    }

    pub fn take_outbox(&mut self) -> Vec<Outbound> {
        std::mem::take(&mut self.outbox)
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn save(&mut self, campaign: Id, bytes: &[u8]) -> Result<(), ErrorCode> {
        self.store
            .save(&campaign.to_string(), bytes)
            .map_err(|_| ErrorCode::Storage)
    }

    fn commit_gm(
        &mut self,
        campaign: Id,
        t: Transition<Authority>,
        changed: bool,
    ) -> Result<(), ErrorCode> {
        if changed {
            self.save(campaign, &t.next.to_bytes())?;
        }
        self.campaigns.insert(campaign, Slot::Gm(t.next));
        self.outbox.extend(t.outbound);
        self.events.extend(t.events);
        Ok(())
    }

    fn commit_player(
        &mut self,
        campaign: Id,
        t: Transition<Replica>,
        changed: bool,
    ) -> Result<(), ErrorCode> {
        if changed {
            self.save(campaign, &t.next.to_bytes())?;
        }
        self.campaigns.insert(campaign, Slot::Player(t.next));
        self.outbox.extend(t.outbound);
        self.events.extend(t.events);
        Ok(())
    }
}
