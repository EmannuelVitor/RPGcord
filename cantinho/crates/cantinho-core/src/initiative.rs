//! Ordem de turnos, como em `lib/initiative.ts`.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{id::Id, text::clean_line};

const MAX_ENTRIES: usize = 100;
const MAX_VALUE: i32 = 9999;
const MAX_ROUND: u32 = 9999;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: Id,
    pub token: Option<Id>,
    pub name: String,
    pub value: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Initiative {
    pub entries: Vec<Entry>,
    /// ID da entrada que está com o turno.
    pub active: Option<Id>,
    pub round: u32,
    pub running: bool,
}

impl Initiative {
    /// Limpa o que veio de fora e põe em ordem: maior valor primeiro, depois o nome.
    pub fn normalized(&self) -> Initiative {
        let mut seen = BTreeSet::new();
        let mut entries: Vec<Entry> = self
            .entries
            .iter()
            .filter(|entry| seen.insert(entry.id))
            .take(MAX_ENTRIES)
            .map(|entry| {
                let name = clean_line(&entry.name, 80);
                Entry {
                    name: if name.is_empty() {
                        "Sem nome".into()
                    } else {
                        name
                    },
                    value: entry.value.clamp(-MAX_VALUE, MAX_VALUE),
                    ..entry.clone()
                }
            })
            .collect();
        entries.sort_by(|a, b| {
            b.value
                .cmp(&a.value)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        let active = self.active.filter(|id| entries.iter().any(|e| e.id == *id));
        Initiative {
            entries,
            active,
            round: self.round.min(MAX_ROUND),
            running: self.running,
        }
    }

    /// A ordem nova do mestre. Se quem estava com o turno saiu, a vez passa a quem vinha depois.
    pub fn replaced_by(&self, requested: &Initiative) -> Initiative {
        let mut next = requested.normalized();
        if next.active.is_none() && requested.active == self.active {
            let gone = self.entries.iter().position(|e| Some(e.id) == self.active);
            if let Some(at) = gone {
                let after = self.entries[at..].iter().chain(&self.entries[..at]);
                next.active = after
                    .map(|e| e.id)
                    .find(|id| next.entries.iter().any(|e| e.id == *id));
            }
        }
        next
    }

    pub fn advanced(&self, forward: bool) -> Initiative {
        let Some(last) = self.entries.len().checked_sub(1) else {
            return self.clone();
        };
        let current = self
            .active
            .and_then(|id| self.entries.iter().position(|e| e.id == id));
        let mut round = self.round.max(1);
        let index = match (current, forward) {
            (None, true) => 0,
            (Some(i), true) if i < last => i + 1,
            (Some(_), true) => {
                round = round.saturating_add(1).min(MAX_ROUND);
                0
            }
            (Some(i), false) if i > 0 => i - 1,
            (_, false) => {
                round = round.saturating_sub(1).max(1);
                last
            }
        };
        Initiative {
            entries: self.entries.clone(),
            active: Some(self.entries[index].id),
            round,
            running: true,
        }
    }
}
