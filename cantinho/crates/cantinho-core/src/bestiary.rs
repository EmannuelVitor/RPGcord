//! Bestiário e NPCs: preparação do mestre, que nunca vai pela rede.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    id::Id,
    map::ImageRef,
    text::{clean_line, clean_text, hex_color},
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
    pub image: Option<ImageRef>,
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

impl MonsterSheet {
    pub fn normalized(&self) -> MonsterSheet {
        let max_hp = self.max_hp.clamp(1, MAX_HEALTH);
        MonsterSheet {
            level: self.level.clamp(0, 999),
            hp: self.hp.clamp(0, max_hp),
            max_hp,
            attributes: details(&self.attributes),
            weaknesses: details(&self.weaknesses),
            abilities: details(&self.abilities),
        }
    }

    fn lists(&self) -> [(&'static str, &Vec<Detail>); 3] {
        [
            ("attribute", &self.attributes),
            ("weakness", &self.weaknesses),
            ("ability", &self.abilities),
        ]
    }

    /// Tudo o que pode ser revelado.
    pub fn keys(&self) -> BTreeSet<String> {
        let details = self
            .lists()
            .into_iter()
            .flat_map(|(list, items)| items.iter().map(move |d| format!("{list}:{}", d.id)));
        details
            .chain(["level".to_string(), "health".to_string()])
            .collect()
    }

    /// O que os jogadores recebem: o oculto vai zerado ou nem vai.
    pub fn public(&self, revealed: &BTreeSet<String>) -> MonsterSheet {
        let shown = |list: &str, items: &[Detail]| {
            items
                .iter()
                .filter(|d| revealed.contains(&format!("{list}:{}", d.id)))
                .cloned()
                .collect()
        };
        let health = revealed.contains("health");
        MonsterSheet {
            level: if revealed.contains("level") {
                self.level
            } else {
                0
            },
            hp: if health { self.hp } else { 0 },
            max_hp: if health { self.max_hp } else { 1 },
            attributes: shown("attribute", &self.attributes),
            weaknesses: shown("weakness", &self.weaknesses),
            abilities: shown("ability", &self.abilities),
        }
    }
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
        Creature {
            id: self.id,
            initials,
            name,
            color: hex_color(&self.color, "#b75252"),
            image: ImageRef::checked(&self.image),
            sheet: self.sheet.normalized(),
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
