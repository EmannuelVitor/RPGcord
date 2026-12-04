//! Bestiário e NPCs: preparação do mestre, que nunca vai pela rede.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    id::Id,
    text::{clean_line, clean_text},
};

pub const MAX_CREATURES: usize = 200;
pub const MAX_NPCS: usize = 200;
const MAX_HEALTH: i64 = 1_000_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Detail {
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MonsterSheet {
    pub level: i64,
    pub hp: i64,
    pub max_hp: i64,
    pub attributes: Vec<Detail>,
    pub weaknesses: Vec<Detail>,
    pub abilities: Vec<Detail>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Creature {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub initials: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub sheet: MonsterSheet,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Npc {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub appearance: String,
    #[serde(default)]
    pub personality: String,
    #[serde(default)]
    pub goals: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

/// O que só o aparelho do mestre mostra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Secrets {
    pub creatures: BTreeMap<Id, Creature>,
    pub npcs: BTreeMap<Id, Npc>,
}

fn or_default(text: String, fallback: &str) -> String {
    if text.is_empty() {
        fallback.into()
    } else {
        text
    }
}

fn details(list: &[Detail]) -> Vec<Detail> {
    list.iter()
        .take(40)
        .map(|d| Detail {
            id: clean_line(&d.id, 100),
            label: or_default(clean_line(&d.label, 80), "Informação"),
            value: clean_text(&d.value, 2000),
        })
        .collect()
}

impl Creature {
    pub fn normalized(&self) -> Creature {
        let name = or_default(clean_line(&self.name, 100), "Criatura sem nome");
        let initials = name
            .split_whitespace()
            .take(2)
            .filter_map(|word| word.chars().next())
            .collect::<String>()
            .to_uppercase();
        let hex = self
            .color
            .strip_prefix('#')
            .is_some_and(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()));
        let max_hp = self.sheet.max_hp.clamp(1, MAX_HEALTH);
        Creature {
            id: self.id,
            initials,
            name,
            color: if hex {
                self.color.clone()
            } else {
                "#b75252".into()
            },
            sheet: MonsterSheet {
                level: self.sheet.level.clamp(0, 999),
                hp: self.sheet.hp.clamp(0, max_hp),
                max_hp,
                attributes: details(&self.sheet.attributes),
                weaknesses: details(&self.sheet.weaknesses),
                abilities: details(&self.sheet.abilities),
            },
        }
    }
}

impl Npc {
    pub fn normalized(&self, created_at: u64, now_ms: u64) -> Npc {
        let mut seen = BTreeSet::new();
        Npc {
            id: self.id,
            name: or_default(clean_line(&self.name, 100), "NPC sem nome"),
            role: clean_line(&self.role, 120),
            location: clean_line(&self.location, 120),
            description: clean_text(&self.description, 4000),
            appearance: clean_text(&self.appearance, 2000),
            personality: clean_text(&self.personality, 2000),
            goals: clean_text(&self.goals, 2000),
            notes: clean_text(&self.notes, 10_000),
            tags: self
                .tags
                .iter()
                .map(|tag| clean_line(tag, 40))
                .filter(|tag| !tag.is_empty() && seen.insert(tag.clone()))
                .take(20)
                .collect(),
            created_at,
            updated_at: now_ms,
        }
    }
}
