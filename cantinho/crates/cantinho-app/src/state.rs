//! O que a tela recebe.

use cantinho_core::id::PlayerId;
use cantinho_host::{Snapshot, Summary};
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
}
