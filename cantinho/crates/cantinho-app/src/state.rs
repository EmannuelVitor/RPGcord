//! O que a tela recebe.

use cantinho_core::{
    dice,
    id::{Id, PlayerId},
    presets::presets,
};
use cantinho_host::{Snapshot, Summary};
use cantinho_lan::{Status, Waiting};
use serde::Serialize;

use crate::CloudState;

#[derive(Serialize)]
pub struct CampaignItem {
    #[serde(flatten)]
    pub summary: Summary,
    /// Dá para reconectar sem digitar o código.
    pub has_code: bool,
    /// É uma mesa da internet em que jogo.
    pub online: bool,
    /// `None` sem conta, e nas mesas em que sou jogador.
    pub cloud: Option<CloudState>,
}

/// O que não muda: os dados que existem e os modelos de ficha prontos.
#[derive(Serialize)]
pub struct Catalog {
    pub dice: &'static [u16],
    pub presets: Vec<PresetItem>,
}

#[derive(Serialize)]
pub struct PresetItem {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub fn catalog() -> Catalog {
    Catalog {
        dice: &dice::DICE,
        presets: presets()
            .iter()
            .map(|preset| PresetItem {
                id: &preset.id,
                name: &preset.name,
                description: &preset.description,
            })
            .collect(),
    }
}

#[derive(Serialize)]
pub struct AppState {
    pub me: PlayerId,
    pub name: Option<String>,
    pub campaigns: Vec<CampaignItem>,
    /// Da campanha que a tela está mostrando.
    pub snapshot: Option<Snapshot>,
    pub net: Option<NetState>,
}

#[derive(Serialize)]
#[serde(tag = "role", rename_all = "snake_case")]
pub enum NetState {
    Master {
        campaign: Id,
        /// Vazio pela internet: lá se entra por convite.
        code: String,
        online: bool,
        /// Só este PC alcança: não há rede local.
        local_only: bool,
        waiting: Vec<Waiting>,
        connected: Vec<PlayerId>,
    },
    Player {
        /// A mesa que se está procurando; desconhecida até a primeira aceitação.
        campaign: Option<Id>,
        status: Status,
        online: bool,
        /// O número que o mestre confere.
        number: String,
    },
}
