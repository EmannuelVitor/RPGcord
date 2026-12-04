//! A nota de cada pessoa. Sem compartilhar, ela não sai do aparelho de quem escreveu.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{command::Command, id::PlayerId, state::MAX_MEMBERS, text::clean_text};

pub const MAX_NOTE_CHARS: usize = 20_000;
/// Acima disto não há publicação honesta, e o próximo número poderia não existir.
pub const MAX_NOTE_SEQ: u64 = u64::MAX / 2;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub content: String,
    pub with_gm: bool,
    pub with: BTreeSet<PlayerId>,
}

impl Note {
    pub fn cleaned(&self) -> Note {
        Note {
            content: clean_text(&self.content, MAX_NOTE_CHARS),
            with_gm: self.with_gm,
            with: self.with.iter().take(MAX_MEMBERS).copied().collect(),
        }
    }

    pub fn is_shared(&self) -> bool {
        self.with_gm || !self.with.is_empty()
    }

    /// O comando que leva esta nota ao mestre. Recolhida, ela vai sem o texto.
    pub(crate) fn publication(&self, seq: u64) -> Command {
        Command::PublishNote {
            seq,
            content: if self.is_shared() {
                self.content.clone()
            } else {
                String::new()
            },
            with_gm: self.with_gm,
            with: self.with.clone(),
        }
    }
}
