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
    map::ImageRef,
    note::Note,
    protocol::{decode, encode, Body, Envelope, Event, Outbound, Transition},
    replica::{Pending, Replica},
    state::State,
    view::{view_for, View},
};
use cantinho_store::Storage;
use serde::Serialize;
use sha2::{Digest, Sha256};

pub use cantinho_core::map::MAX_IMAGE_BYTES;

const IMAGE_PREFIX: &str = "img-";

fn hash_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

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
    /// Imagens que já tenho, pelo conteúdo.
    images: BTreeSet<String>,
    /// Imagens que pedi e ainda não chegaram, por campanha.
    wanted: BTreeSet<(Id, String)>,
    /// O que já entreguei a cada um desde a última vez que ele se apresentou.
    handed: BTreeSet<(PlayerId, String)>,
    outbox: Vec<Outbound>,
    events: Vec<Event>,
}

impl<S: Storage, C: Clock, E: Entropy> Host<S, C, E> {
    pub fn open(me: PlayerId, store: S, clock: C, entropy: E) -> Result<Self, ErrorCode> {
        let mut campaigns = BTreeMap::new();
        let mut images = BTreeSet::new();
        for key in store.keys().map_err(|_| ErrorCode::Storage)? {
            if let Some(hash) = key.strip_prefix(IMAGE_PREFIX) {
                images.insert(hash.to_string());
                continue;
            }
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
            images,
            wanted: BTreeSet::new(),
            handed: BTreeSet::new(),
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
        self.wanted.retain(|(wanted, _)| *wanted != campaign);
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

    /// Um participante de uma campanha minha passa a jogar por outro aparelho. Não é um comando:
    /// só quem hospeda decide, nada disso chega pela rede.
    pub fn move_member(
        &mut self,
        campaign: Id,
        from: PlayerId,
        to: PlayerId,
    ) -> Result<(), ErrorCode> {
        let transition = match self.campaigns.get(&campaign).ok_or(ErrorCode::NotFound)? {
            Slot::Gm(authority) => authority.move_member(from, to)?,
            _ => return Err(ErrorCode::Forbidden),
        };
        self.commit_gm(campaign, transition, false)
    }

    /// Traz para `campaign` a cópia guardada na conta, feita por qualquer aparelho dela.
    pub fn adopt_backup(&mut self, campaign: Id, bytes: &[u8]) -> Result<(), ErrorCode> {
        let backup = Backup::read_as(bytes, self.me)?;
        if backup.campaign() != campaign {
            return Err(ErrorCode::Invalid);
        }
        let current = match self.campaigns.get(&campaign) {
            Some(Slot::Gm(authority)) => Some(authority),
            None => None,
            Some(_) => return Err(ErrorCode::Invalid),
        };
        let mut env = Env {
            now_ms: self.clock.now_ms(),
            entropy: &mut self.entropy,
        };
        let transition = Authority::adopt(backup, current, &mut env);
        self.commit_gm(campaign, transition, true)
    }

    /// Guarda uma cópia como outra campanha, "(cópia)".
    pub fn copy_backup(&mut self, bytes: &[u8]) -> Result<Id, ErrorCode> {
        let backup = Backup::read_as(bytes, self.me)?;
        let name = format!(
            "{} (cópia)",
            backup.name().chars().take(72).collect::<String>()
        );
        let campaign = self.new_id();
        let mut env = Env {
            now_ms: self.clock.now_ms(),
            entropy: &mut self.entropy,
        };
        let transition = Authority::adopt(backup.as_copy(campaign, &name), None, &mut env);
        self.commit_gm(campaign, transition, true)?;
        Ok(campaign)
    }

    /// Todas as imagens de uma campanha minha, inclusive as que ninguém vê ainda.
    pub fn images_of(&self, campaign: Id) -> BTreeSet<String> {
        match self.campaigns.get(&campaign) {
            Some(Slot::Gm(authority)) => authority.images(),
            _ => BTreeSet::new(),
        }
    }

    /// Guarda uma imagem que veio de fora, se o conteúdo confere com o nome.
    pub fn put_image(&mut self, hash: &str, bytes: &[u8]) -> Result<(), ErrorCode> {
        if bytes.len() > MAX_IMAGE_BYTES || hash_of(bytes) != hash {
            return Err(ErrorCode::Invalid);
        }
        self.keep_image(hash, bytes)
    }

    /// Guarda uma imagem já reduzida pela interface: WebP, até 4096 px e 3 MB.
    pub fn add_image(
        &mut self,
        bytes: &[u8],
        width: u16,
        height: u16,
    ) -> Result<ImageRef, ErrorCode> {
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(ErrorCode::Full);
        }
        let webp = bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP");
        if !webp || !ImageRef::side_fits(width) || !ImageRef::side_fits(height) {
            return Err(ErrorCode::Invalid);
        }
        let hash = hash_of(bytes);
        self.keep_image(&hash, bytes)?;
        Ok(ImageRef {
            hash,
            width,
            height,
        })
    }

    pub fn image(&self, hash: &str) -> Option<Vec<u8>> {
        if !self.images.contains(hash) {
            return None;
        }
        self.store
            .load(&format!("{IMAGE_PREFIX}{hash}"))
            .ok()
            .flatten()
    }

    fn keep_image(&mut self, hash: &str, bytes: &[u8]) -> Result<(), ErrorCode> {
        self.store
            .save(&format!("{IMAGE_PREFIX}{hash}"), bytes)
            .map_err(|_| ErrorCode::Storage)?;
        self.images.insert(hash.to_string());
        Ok(())
    }

    /// Só entrega a quem vê algo que usa a imagem, e uma vez: repetir o pedido não custa 3 MB.
    fn hand_out(&mut self, campaign: Id, to: PlayerId, hash: String) {
        let Some(Slot::Gm(authority)) = self.campaigns.get(&campaign) else {
            return;
        };
        let key = (to, hash);
        let allowed = !self.handed.contains(&key)
            && view_for(authority.state(), to)
                .is_some_and(|view| view.images().contains(key.1.as_str()));
        if !allowed {
            return;
        }
        if let Some(data) = self.image(&key.1) {
            let hash = key.1.clone();
            self.handed.insert(key);
            self.send(campaign, to, Body::Image { hash, data });
        }
    }

    /// Aceita só uma imagem que pedi ou que a minha visão usa, e cujo conteúdo confere.
    fn take_in(
        &mut self,
        campaign: Id,
        from: PlayerId,
        hash: &str,
        data: &[u8],
    ) -> Result<(), ErrorCode> {
        let replica = match self.campaigns.get(&campaign) {
            Some(Slot::Player(replica)) => replica,
            // a imagem que um membro vai dizer no chat chega antes da mensagem
            Some(Slot::Gm(authority)) => {
                if view_for(authority.state(), from).is_none() {
                    return Err(ErrorCode::Forbidden);
                }
                return self.put_image(hash, data).map_err(|_| ErrorCode::Protocol);
            }
            _ => return Err(ErrorCode::Protocol),
        };
        if from != replica.gm() {
            return Err(ErrorCode::Forbidden);
        }
        let used = replica
            .view()
            .is_some_and(|view| view.images().contains(hash));
        // pode ter saído da tela enquanto viajava: se pedi, ainda serve
        let asked = self.wanted.remove(&(campaign, hash.to_string()));
        if !(used || asked) || data.len() > MAX_IMAGE_BYTES || hash_of(data) != hash {
            return Err(ErrorCode::Protocol);
        }
        self.keep_image(hash, data)?;
        self.events.push(Event::Changed { campaign });
        Ok(())
    }

    /// Pede ao mestre o que a visão usa e ainda falta. O que acabou de (re)aparecer é pedido
    /// mesmo que um pedido antigo esteja aberto: o mestre pode tê-lo recusado enquanto oculto.
    fn request_images(&mut self, campaign: Id, before: &BTreeSet<String>) {
        let Some(Slot::Player(replica)) = self.campaigns.get(&campaign) else {
            return;
        };
        let Some(view) = replica.view() else {
            return;
        };
        let gm = replica.gm();
        let missing: Vec<String> = view
            .images()
            .into_iter()
            .map(str::to_string)
            .filter(|hash| {
                let open = self.wanted.contains(&(campaign, hash.clone()));
                !self.images.contains(hash) && (!open || !before.contains(hash))
            })
            .collect();
        for hash in missing {
            self.wanted.insert((campaign, hash.clone()));
            self.send(campaign, gm, Body::WantImage { hash });
        }
    }

    fn images_in_view(&self, campaign: Id) -> BTreeSet<String> {
        let Some(Slot::Player(replica)) = self.campaigns.get(&campaign) else {
            return BTreeSet::new();
        };
        let images = replica.view().map(View::images).unwrap_or_default();
        images.into_iter().map(str::to_string).collect()
    }

    fn send(&mut self, campaign: Id, to: PlayerId, body: Body) {
        let bytes = encode(&Envelope::new(campaign, body));
        self.outbox.push(Outbound { to, bytes });
    }

    /// Mensagem entregue pelo transporte, que já conferiu a identidade de `from`.
    pub fn receive(&mut self, from: PlayerId, bytes: &[u8]) -> Result<(), ErrorCode> {
        let Envelope { campaign, body, .. } = decode(bytes)?;
        match body {
            Body::WantImage { hash } => {
                self.hand_out(campaign, from, hash);
                return Ok(());
            }
            Body::Image { hash, data } => return self.take_in(campaign, from, &hash, &data),
            // quem se apresenta de novo pode ter perdido o que mandei
            Body::Hello { .. } => self.handed.retain(|(peer, _)| *peer != from),
            _ => {}
        }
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
        // um pedido a este mestre pode ter se perdido
        let campaigns = &self.campaigns;
        self.wanted.retain(|(campaign, _)| {
            !matches!(campaigns.get(campaign), Some(Slot::Player(r)) if r.gm() == peer)
        });
        let mut waiting = Vec::new();
        for (campaign, slot) in &self.campaigns {
            if let Slot::Player(replica) = slot {
                waiting.push((*campaign, replica.connected(peer).outbound));
            }
        }
        for (campaign, outbound) in waiting {
            self.queue_to_gm(campaign, outbound);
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

    /// Como jogador: a imagem de uma mensagem ou de uma ficha segue na frente do comando.
    fn queue_to_gm(&mut self, campaign: Id, outbound: Vec<Outbound>) {
        for message in outbound {
            let image = match decode(&message.bytes).map(|envelope| envelope.body) {
                Ok(Body::Command {
                    command: Command::Say { image, .. } | Command::SetPortrait { image, .. },
                    ..
                }) => image,
                _ => None,
            };
            if let Some(hash) = image.map(|image| image.hash) {
                if let Some(data) = self.image(&hash) {
                    self.send(campaign, message.to, Body::Image { hash, data });
                }
            }
            self.outbox.push(message);
        }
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
        let before = self.images_in_view(campaign);
        self.campaigns.insert(campaign, Slot::Player(t.next));
        self.queue_to_gm(campaign, t.outbound);
        self.events.extend(t.events);
        self.request_images(campaign, &before);
        Ok(())
    }
}
