//! A nota de cada pessoa. Sem compartilhar, ela não sai do aparelho de quem escreveu.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    command::Command,
    id::PlayerId,
    state::{Member, MAX_MEMBERS},
    text::clean_text,
};

pub const MAX_NOTE_CHARS: usize = 20_000;
/// Acima disto não há publicação honesta, e o próximo número poderia não existir.
pub const MAX_NOTE_SEQ: u64 = u64::MAX / 2;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sharing {
    pub with_gm: bool,
    pub with: BTreeSet<PlayerId>,
}

/// O que o mestre diz ao autor sobre a nota dele.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnNote {
    /// Última publicação aceita.
    pub seq: u64,
    /// Com quem está compartilhada, se o mestre a guarda.
    pub held: Option<Sharing>,
}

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

    /// Com quem `me` de fato a compartilha, numa mesa com estes membros.
    pub fn sharing_among(
        &self,
        me: PlayerId,
        gm: PlayerId,
        members: &BTreeMap<PlayerId, Member>,
    ) -> Option<Sharing> {
        let sharing = Sharing {
            with_gm: self.with_gm && me != gm,
            with: self
                .with
                .iter()
                .filter(|p| **p != me && members.contains_key(p))
                .copied()
                .collect(),
        };
        (sharing.with_gm || !sharing.with.is_empty()).then_some(sharing)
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
