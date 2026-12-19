//! A conta do Cantinho: login pelo Supabase Auth e a sessão guardada neste aparelho.
#![forbid(unsafe_code)]

mod access;
mod accounts;
mod api;
mod campaigns;
mod pkce;
mod realtime;
mod store;
mod tables;

pub use access::{Grant, Person};
pub use accounts::{AccountState, Accounts};
pub use campaigns::{digest, Head, Put, Remote, Stored};
pub use store::{FileSecrets, SecretStore};
pub use tables::{Blocked, Joined, MemberDevice, Tables};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Google,
    Discord,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub avatar_url: Option<String>,
}

/// Sem detalhes de propósito: nada que venha do servidor chega à tela ou aos logs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CloudError {
    Offline,
    #[serde(rename = "login_rejected")]
    Rejected,
    Cancelled,
    Storage,
    NotConfigured,
    /// A nuvem respondeu que não aceita: grande demais, acima do limite ou estragado.
    Refused,
    /// O código de convite não vale.
    BadInvite,
    Blocked,
    TableFull,
    TooManyTries,
}
