//! O acesso só por convite: quem pode usar o app e quem pode convidar. Quem decide é o banco.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{tables::Supabase, Accounts, CloudError};

/// O que a conta pode. Sem resposta do servidor, nada.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    pub allowed: bool,
    pub can_invite: bool,
    pub admin: bool,
}

/// Alguém com acesso, como o super admin vê.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub account: String,
    pub name: String,
    pub can_invite: bool,
    pub admin: bool,
}

impl Accounts {
    /// Pergunta ao servidor o que a conta pode e guarda, para abrir sem internet depois.
    pub fn check_access(&self) -> Result<(), CloudError> {
        let grant = self.rpc()?.read("my_access", json!({}))?;
        self.keep_grant(grant)
    }

    /// Usa um convite e passa a ter acesso.
    pub fn redeem(&self, code: &str) -> Result<(), CloudError> {
        let answer: Value = self
            .rpc()?
            .read("redeem_app_invite", json!({ "code": code }))?;
        match answer["error"].as_str() {
            None => self.check_access(),
            Some("slow") => Err(CloudError::TooManyTries),
            Some(_) => Err(CloudError::BadInvite),
        }
    }

    /// Um convite novo, para uma pessoa só.
    pub fn new_app_invite(&self) -> Result<String, CloudError> {
        self.rpc()?.read("new_app_invite", json!({}))
    }

    /// Quem tem acesso. Só o super admin.
    pub fn people(&self) -> Result<Vec<Person>, CloudError> {
        self.rpc()?.read("people", json!({}))
    }

    /// Dá ou tira de alguém a permissão de convidar. Só o super admin.
    pub fn set_can_invite(&self, account: &str, allow: bool) -> Result<(), CloudError> {
        let arguments = json!({ "account": account, "allow": allow });
        self.rpc()?.call("set_can_invite", arguments).map(drop)
    }

    fn rpc(&self) -> Result<Supabase, CloudError> {
        let (http, access) = self.access()?;
        Ok(Supabase { http, access })
    }
}
