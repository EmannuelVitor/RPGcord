//! O que a tela recebe.

use cantinho_core::id::{Id, PlayerId};
use cantinho_host::{Snapshot, Summary};
use cantinho_lan::{Status, Waiting};
use serde::Serialize;

#[derive(Serialize)]
pub struct CampaignItem {
    #[serde(flatten)]
    pub summary: Summary,
    /// Dá para reconectar sem digitar o código.
    pub has_code: bool,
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
        code: String,
        waiting: Vec<Waiting>,
        connected: Vec<PlayerId>,
    },
    Player {
        /// A mesa que se está procurando; desconhecida até a primeira aceitação.
        campaign: Option<Id>,
        status: Status,
        /// O número que o mestre confere.
        number: String,
    },
}
