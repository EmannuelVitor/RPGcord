//! Estado oficial de uma campanha.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::{
    bestiary::{Creature, Npc},
    dice::{Outcome, RollSpec},
    error::ErrorCode,
    id::{Id, PlayerId},
    initiative::Initiative,
    map::{ImageRef, Scene},
    note::Note,
    pieces::{Asset, Token},
    presets::default_template,
    sheet::{FieldValue, Template},
    text::{clean_line, clean_text},
};

pub const MAX_MEMBERS: usize = 16;
pub const MAX_CHARACTERS: usize = 100;
pub const MAX_ROLLS: usize = 200;
pub const MAX_CHAT: usize = 200;
pub const MAX_CHAT_CHARS: usize = 1000;
// Índices da paleta de chat do app. O dourado é reservado ao mestre.
pub const CHAT_COLORS: u8 = 20;
pub const GM_CHAT_COLOR: u8 = 15;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub name: String,
    pub character: Option<Id>,
    #[serde(default)]
    pub chat_color: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Character {
    pub id: Id,
    pub owner: PlayerId,
    pub controllers: BTreeSet<PlayerId>,
    pub name: String,
    pub fields: BTreeMap<String, FieldValue>,
    #[serde(default)]
    pub image: Option<ImageRef>,
}

impl Character {
    /// Uma ficha em branco, controlada por quem a possui.
    pub(crate) fn new(id: Id, owner: PlayerId, name: &str) -> Character {
        let mut character = Character {
            id,
            owner,
            controllers: BTreeSet::from([owner]),
            name: String::new(),
            fields: BTreeMap::new(),
            image: None,
        };
        character.rename(name);
        character
    }

    pub(crate) fn rename(&mut self, name: &str) {
        self.name = clean_line(name, 100);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Roll {
    pub id: Id,
    pub player: PlayerId,
    pub player_name: String,
    pub spec: RollSpec,
    pub outcome: Outcome,
    pub created_at: u64,
}

/// A trilha que a mesa ouve junto: um vídeo do YouTube.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Music {
    pub video: String,
    pub playing: bool,
    /// Segundos já tocados quando o mestre mexeu pela última vez.
    pub position: u32,
    /// Quando foi isso, no relógio do mestre.
    pub since: u64,
}

impl Music {
    pub fn valid_video(video: &str) -> bool {
        video.len() == 11
            && video
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }

    /// Toca ou pausa; o mesmo vídeo continua de onde estava. Sem vídeo, silêncio.
    pub(crate) fn set(&self, video: &str, playing: bool, now: u64) -> Music {
        if video.is_empty() {
            return Music::default();
        }
        let elapsed = match self.playing {
            true => now.saturating_sub(self.since) / 1000,
            false => 0,
        };
        let position = match video == self.video {
            true => self
                .position
                .saturating_add(elapsed.try_into().unwrap_or(u32::MAX)),
            false => 0,
        };
        Music {
            video: video.into(),
            playing,
            position,
            since: now,
        }
    }
}

/// Uma mensagem do chat; com `to`, um sussurro que só os dois leem.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: Id,
    pub from: PlayerId,
    pub from_name: String,
    pub to: Option<PlayerId>,
    pub text: String,
    pub image: Option<ImageRef>,
    #[serde(default)]
    pub spoiler: bool,
    pub created_at: u64,
}

impl Message {
    pub fn read_by(&self, who: PlayerId) -> bool {
        self.to.is_none_or(|to| to == who || self.from == who)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub id: Id,
    pub name: String,
    pub description: String,
    pub gm: PlayerId,
    pub revision: u64,
    pub members: BTreeMap<PlayerId, Member>,
    pub template: Template,
    pub characters: BTreeMap<Id, Character>,
    pub rolls: VecDeque<Roll>,
    #[serde(default)]
    pub chat: VecDeque<Message>,
    #[serde(default)]
    pub journal: String,
    #[serde(default)]
    pub music: Music,
    #[serde(default)]
    pub initiative: Initiative,
    #[serde(default)]
    pub scene: Scene,
    #[serde(default)]
    pub tokens: BTreeMap<Id, Token>,
    #[serde(default)]
    pub assets: BTreeMap<Id, Asset>,
    /// Só do mestre.
    #[serde(default)]
    pub creatures: BTreeMap<Id, Creature>,
    /// Só do mestre.
    #[serde(default)]
    pub npcs: BTreeMap<Id, Npc>,
    /// Só as notas compartilhadas com alguém.
    #[serde(default)]
    pub notes: BTreeMap<PlayerId, Note>,
    /// Última publicação de nota aceita de cada pessoa.
    #[serde(default)]
    pub note_seq: BTreeMap<PlayerId, u64>,
}

/// Nome obrigatório: vazio depois de limpo é recusado.
pub(crate) fn required_name(raw: &str, max: usize) -> Result<String, ErrorCode> {
    let name = clean_line(raw, max);
    if name.is_empty() {
        return Err(ErrorCode::Invalid);
    }
    Ok(name)
}

pub(crate) fn campaign_texts(name: &str, description: &str) -> Result<(String, String), ErrorCode> {
    Ok((required_name(name, 80)?, clean_text(description, 1000)))
}

impl State {
    /// Mantém a cor de quem já está na mesa. Nas campanhas antigas, a ordem
    /// dos IDs reproduz a distribuição que a interface usava antes.
    pub(crate) fn assign_chat_colors(&mut self) {
        let mut used = BTreeSet::from([GM_CHAT_COLOR]);
        for (&who, member) in &mut self.members {
            if who == self.gm
                && member
                    .chat_color
                    .is_none_or(|c| c == GM_CHAT_COLOR || c >= CHAT_COLORS)
            {
                member.chat_color = Some(GM_CHAT_COLOR);
            } else {
                member.chat_color = member
                    .chat_color
                    .filter(|&c| c < CHAT_COLORS && used.insert(c));
            }
        }
        let mut free = (0..CHAT_COLORS).filter(|color| !used.contains(color));
        for member in self.members.values_mut().filter(|m| m.chat_color.is_none()) {
            member.chat_color = free.next();
        }
    }

    pub fn new(
        id: Id,
        gm: PlayerId,
        gm_name: &str,
        name: &str,
        description: &str,
    ) -> Result<State, ErrorCode> {
        let (name, description) = campaign_texts(name, description)?;
        let member = Member {
            name: required_name(gm_name, 80)?,
            character: None,
            chat_color: Some(GM_CHAT_COLOR),
        };
        Ok(State {
            id,
            name,
            description,
            gm,
            revision: 1,
            members: BTreeMap::from([(gm, member)]),
            template: default_template(),
            characters: BTreeMap::new(),
            rolls: VecDeque::new(),
            chat: VecDeque::new(),
            journal: String::new(),
            music: Music::default(),
            initiative: Initiative::default(),
            scene: Scene::default(),
            tokens: BTreeMap::new(),
            assets: BTreeMap::new(),
            creatures: BTreeMap::new(),
            npcs: BTreeMap::new(),
            notes: BTreeMap::new(),
            note_seq: BTreeMap::new(),
        })
    }
}
