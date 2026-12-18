//! As mesas pela internet, do lado do servidor: aparelhos, convites, membros e bloqueios.
//! Tudo passa por funções do banco; as tabelas não são acessíveis direto.

use std::sync::Arc;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{accounts::Access, api::Http, CloudError};

/// Uma mesa de outra pessoa e a chave do aparelho que a hospeda.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Joined {
    pub campaign: String,
    pub host_key: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MemberDevice {
    pub account: String,
    pub key: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blocked {
    pub account: String,
    pub name: String,
}

/// As mesas vistas pela conta logada.
pub trait Tables: Send + Sync {
    fn user(&self) -> &str;
    fn register_device(&self, key: &str) -> Result<(), CloudError>;
    fn open_table(&self, campaign: &str, host_key: &str) -> Result<(), CloudError>;
    /// O código novo. O anterior deixa de valer.
    fn new_invite(&self, campaign: &str) -> Result<String, CloudError>;
    fn join_table(&self, code: &str) -> Result<Joined, CloudError>;
    /// As mesas em que esta conta joga.
    fn mine(&self) -> Result<Vec<Joined>, CloudError>;
    /// Os aparelhos de quem é membro. Só o dono da mesa.
    fn member_devices(&self, campaign: &str) -> Result<Vec<MemberDevice>, CloudError>;
    fn blocked(&self, campaign: &str) -> Result<Vec<Blocked>, CloudError>;
    fn remove_member(&self, campaign: &str, account: &str, block: bool) -> Result<(), CloudError>;
    fn unblock(&self, campaign: &str, account: &str) -> Result<(), CloudError>;
}

pub(crate) struct Supabase {
    pub http: Arc<dyn Http>,
    pub access: Access,
}

impl Supabase {
    pub(crate) fn call(&self, function: &str, arguments: Value) -> Result<Value, CloudError> {
        let path = format!("/rest/v1/rpc/{function}");
        let (status, body) = self.http.post(&path, Some(&self.access.token), arguments)?;
        match status {
            200..=299 => Ok(body),
            401 => Err(CloudError::Rejected),
            400..=499 if !matches!(status, 408 | 429) => Err(CloudError::Refused),
            _ => Err(CloudError::Offline),
        }
    }

    pub(crate) fn read<T: DeserializeOwned>(
        &self,
        function: &str,
        arguments: Value,
    ) -> Result<T, CloudError> {
        serde_json::from_value(self.call(function, arguments)?).map_err(|_| CloudError::Offline)
    }
}

impl Tables for Supabase {
    fn user(&self) -> &str {
        &self.access.user
    }

    fn register_device(&self, key: &str) -> Result<(), CloudError> {
        self.call("register_device", json!({ "device": key }))
            .map(drop)
    }

    fn open_table(&self, campaign: &str, host_key: &str) -> Result<(), CloudError> {
        let arguments = json!({ "campaign": campaign, "host_key": host_key });
        self.call("open_table", arguments).map(drop)
    }

    fn new_invite(&self, campaign: &str) -> Result<String, CloudError> {
        self.read("new_invite", json!({ "campaign": campaign }))
    }

    fn join_table(&self, code: &str) -> Result<Joined, CloudError> {
        let answer = self.call("join_table", json!({ "code": code }))?;
        match answer["error"].as_str() {
            None => serde_json::from_value(answer).map_err(|_| CloudError::Offline),
            Some("blocked") => Err(CloudError::Blocked),
            Some("full") => Err(CloudError::TableFull),
            Some("slow") => Err(CloudError::TooManyTries),
            Some(_) => Err(CloudError::BadInvite),
        }
    }

    fn mine(&self) -> Result<Vec<Joined>, CloudError> {
        self.read("my_tables", json!({}))
    }

    fn member_devices(&self, campaign: &str) -> Result<Vec<MemberDevice>, CloudError> {
        self.read("member_devices", json!({ "campaign": campaign }))
    }

    fn blocked(&self, campaign: &str) -> Result<Vec<Blocked>, CloudError> {
        self.read("blocked_accounts", json!({ "campaign": campaign }))
    }

    fn remove_member(&self, campaign: &str, account: &str, block: bool) -> Result<(), CloudError> {
        let arguments = json!({ "campaign": campaign, "account": account, "block": block });
        self.call("remove_member", arguments).map(drop)
    }

    fn unblock(&self, campaign: &str, account: &str) -> Result<(), CloudError> {
        let arguments = json!({ "campaign": campaign, "account": account });
        self.call("unblock", arguments).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::sync::Mutex;

    struct Fake {
        reply: (u16, &'static str),
        seen: Mutex<Vec<(String, Value)>>,
    }
    impl Http for Fake {
        fn post(
            &self,
            path: &str,
            bearer: Option<&str>,
            body: Value,
        ) -> Result<(u16, Value), CloudError> {
            assert_eq!(bearer, Some("t"));
            self.seen.lock().unwrap().push((path.into(), body));
            if self.reply.0 == 0 {
                return Err(CloudError::Offline);
            }
            Ok((self.reply.0, serde_json::from_str(self.reply.1).unwrap()))
        }
    }

    fn tables(status: u16, body: &'static str) -> (Supabase, Arc<Fake>) {
        let http = Arc::new(Fake {
            reply: (status, body),
            seen: Mutex::default(),
        });
        let access = Access {
            user: "u1".into(),
            token: "t".into(),
        };
        (
            Supabase {
                http: http.clone(),
                access,
            },
            http,
        )
    }

    fn asked(http: &Fake) -> (String, Value) {
        http.seen.lock().unwrap().last().unwrap().clone()
    }

    #[test]
    fn each_call_goes_to_its_function_with_its_arguments() {
        let (t, http) = tables(204, "null");
        t.register_device("k1").unwrap();
        assert_eq!(
            asked(&http),
            (
                "/rest/v1/rpc/register_device".into(),
                json!({"device": "k1"})
            )
        );
        t.open_table("c1", "k1").unwrap();
        assert_eq!(
            asked(&http),
            (
                "/rest/v1/rpc/open_table".into(),
                json!({"campaign": "c1", "host_key": "k1"})
            )
        );
        t.remove_member("c1", "u2", true).unwrap();
        assert_eq!(
            asked(&http),
            (
                "/rest/v1/rpc/remove_member".into(),
                json!({"campaign": "c1", "account": "u2", "block": true})
            )
        );
        t.unblock("c1", "u2").unwrap();
        assert_eq!(
            asked(&http),
            (
                "/rest/v1/rpc/unblock".into(),
                json!({"campaign": "c1", "account": "u2"})
            )
        );
    }

    #[test]
    fn an_invite_is_the_code_the_server_answers() {
        let (t, _) = tables(200, r#""ABCD1234EFGH""#);
        assert_eq!(t.new_invite("c1").unwrap(), "ABCD1234EFGH");
    }

    #[test]
    fn joining_answers_the_table_and_who_hosts_it() {
        let (t, http) = tables(200, r#"{"campaign": "c1", "host_key": "k1"}"#);
        let joined = t.join_table("ABCD1234EFGH").unwrap();
        assert_eq!(
            (joined.campaign.as_str(), joined.host_key.as_str()),
            ("c1", "k1")
        );
        assert_eq!(asked(&http).1, json!({"code": "ABCD1234EFGH"}));
    }

    #[test]
    fn each_refusal_has_its_own_error() {
        for (answer, expected) in [
            (r#"{"error": "invalid"}"#, CloudError::BadInvite),
            (r#"{"error": "blocked"}"#, CloudError::Blocked),
            (r#"{"error": "full"}"#, CloudError::TableFull),
            (r#"{"error": "slow"}"#, CloudError::TooManyTries),
        ] {
            let (t, _) = tables(200, answer);
            assert_eq!(t.join_table("x").err(), Some(expected), "{answer}");
        }
    }

    #[test]
    fn devices_blocked_and_mine_are_lists() {
        let (t, _) = tables(200, r#"[{"account": "u2", "key": "k2", "name": "Ana"}]"#);
        assert_eq!(t.member_devices("c1").unwrap()[0].key, "k2");
        let (t, _) = tables(200, r#"[{"account": "u3", "name": "Beto"}]"#);
        assert_eq!(t.blocked("c1").unwrap()[0].name, "Beto");
        let (t, _) = tables(200, r#"[{"campaign": "c1", "host_key": "k1"}]"#);
        assert_eq!(t.mine().unwrap()[0].campaign, "c1");
    }

    #[test]
    fn status_becomes_the_right_error() {
        for (status, expected) in [
            (0, CloudError::Offline),
            (401, CloudError::Rejected),
            (400, CloudError::Refused),
            (403, CloudError::Refused),
            (429, CloudError::Offline),
            (503, CloudError::Offline),
        ] {
            let (t, _) = tables(status, "null");
            assert_eq!(t.open_table("c1", "k1").err(), Some(expected), "{status}");
        }
    }
}
