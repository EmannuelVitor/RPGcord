//! As campanhas guardadas na conta: a cópia de cada uma e as imagens, pelo conteúdo.

use std::{collections::BTreeSet, sync::Arc};

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::{accounts::Access, api::Http, CloudError};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Head {
    pub id: String,
    pub name: String,
    pub version: u64,
    pub digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Stored {
    #[serde(flatten)]
    pub head: Head,
    pub body: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Put {
    Saved(u64),
    /// A nuvem tem outra versão: nada foi gravado.
    Stale,
}

/// Uma passada pela nuvem, sempre com a mesma conta.
pub trait Remote: Send + Sync {
    fn user(&self) -> &str;
    fn list(&self) -> Result<Vec<Head>, CloudError>;
    fn fetch(&self, id: &str) -> Result<Option<Stored>, CloudError>;
    /// Sem `base`, cria a campanha; com `base`, só grava se a nuvem ainda está nessa versão e com
    /// esse conteúdo (a contagem recomeça quando a campanha é apagada e enviada de novo).
    fn put(&self, id: &str, name: &str, body: &str, base: Option<&Head>)
        -> Result<Put, CloudError>;
    fn delete(&self, id: &str) -> Result<(), CloudError>;
    fn images(&self) -> Result<BTreeSet<String>, CloudError>;
    fn put_image(&self, hash: &str, bytes: &[u8]) -> Result<(), CloudError>;
    fn get_image(&self, hash: &str) -> Result<Vec<u8>, CloudError>;
}

pub fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(crate) struct Supabase {
    pub http: Arc<dyn Http>,
    pub access: Access,
}

const TABLE: &str = "/rest/v1/campaigns";
const PAGE: usize = 1000;

/// O que entra num endereço: ids e hashes são só hexadecimais.
fn hex(text: &str) -> Result<&str, CloudError> {
    let ok = !text.is_empty() && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    ok.then_some(text).ok_or(CloudError::Refused)
}

impl Supabase {
    fn call(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Result<(u16, Vec<u8>), CloudError> {
        let (status, body) =
            self.http
                .send(method, path, Some(&self.access.token), headers, body)?;
        match status {
            200..=299 | 409 => Ok((status, body)),
            401 => Err(CloudError::Rejected),
            400..=499 if !matches!(status, 408 | 429) => Err(CloudError::Refused),
            _ => Err(CloudError::Offline),
        }
    }

    fn rows<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Result<Vec<T>, CloudError> {
        let (status, body) = self.call(method, path, headers, body)?;
        if status == 409 {
            return Err(CloudError::Refused);
        }
        serde_json::from_slice(&body).map_err(|_| CloudError::Offline)
    }
}

impl Remote for Supabase {
    fn user(&self) -> &str {
        &self.access.user
    }

    fn list(&self) -> Result<Vec<Head>, CloudError> {
        let path = format!("{TABLE}?select=id,name,version,digest");
        self.rows("GET", &path, &[], &[])
    }

    fn fetch(&self, id: &str) -> Result<Option<Stored>, CloudError> {
        let path = format!(
            "{TABLE}?id=eq.{}&select=id,name,version,digest,body",
            hex(id)?
        );
        Ok(self.rows::<Stored>("GET", &path, &[], &[])?.pop())
    }

    fn put(
        &self,
        id: &str,
        name: &str,
        body: &str,
        base: Option<&Head>,
    ) -> Result<Put, CloudError> {
        let id = hex(id)?;
        let version = base.map_or(1, |head| head.version + 1);
        let mut row = json!({ "name": name, "version": version, "body": body,
                              "digest": digest(body.as_bytes()) });
        let json_body = ("content-type", "application/json");
        let Some(base) = base else {
            row["id"] = Value::from(id);
            let (status, _) = self.call("POST", TABLE, &[json_body], row.to_string().as_bytes())?;
            return Ok(if status == 409 {
                Put::Stale
            } else {
                Put::Saved(1)
            });
        };
        let (was, sum) = (base.version, hex(&base.digest)?);
        let path = format!("{TABLE}?id=eq.{id}&version=eq.{was}&digest=eq.{sum}&select=version");
        let headers = [json_body, ("prefer", "return=representation")];
        let changed: Vec<Value> =
            self.rows("PATCH", &path, &headers, row.to_string().as_bytes())?;
        Ok(if changed.is_empty() {
            Put::Stale
        } else {
            Put::Saved(version)
        })
    }

    fn delete(&self, id: &str) -> Result<(), CloudError> {
        let path = format!("{TABLE}?id=eq.{}", hex(id)?);
        self.call("DELETE", &path, &[], &[]).map(drop)
    }

    fn images(&self) -> Result<BTreeSet<String>, CloudError> {
        #[derive(Deserialize)]
        struct File {
            name: String,
        }
        let mut all = BTreeSet::new();
        loop {
            let query = json!({ "prefix": self.access.user, "limit": PAGE, "offset": all.len() });
            let page: Vec<File> = self.rows(
                "POST",
                "/storage/v1/object/list/images",
                &[("content-type", "application/json")],
                query.to_string().as_bytes(),
            )?;
            let last = page.len() < PAGE;
            let before = all.len();
            all.extend(page.into_iter().map(|file| file.name));
            if last || all.len() == before {
                return Ok(all);
            }
        }
    }

    fn put_image(&self, hash: &str, bytes: &[u8]) -> Result<(), CloudError> {
        let path = format!(
            "/storage/v1/object/images/{}/{}",
            self.access.user,
            hex(hash)?
        );
        self.call("POST", &path, &[("content-type", "image/webp")], bytes)
            .map(drop)
    }

    fn get_image(&self, hash: &str) -> Result<Vec<u8>, CloudError> {
        let path = format!(
            "/storage/v1/object/authenticated/images/{}/{}",
            self.access.user,
            hex(hash)?
        );
        let (_, bytes) = self.call("GET", &path, &[], &[])?;
        if digest(&bytes) != hash {
            return Err(CloudError::Refused);
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(version: u64) -> Head {
        Head {
            id: "ab".into(),
            name: "Mina".into(),
            version,
            digest: "ab".into(),
        }
    }
    use std::sync::Mutex;

    #[derive(Default)]
    struct Fake {
        reply: (u16, Vec<u8>),
        seen: Mutex<Vec<String>>,
    }
    impl Http for Fake {
        fn post(&self, _: &str, _: Option<&str>, _: Value) -> Result<(u16, Value), CloudError> {
            unreachable!()
        }
        fn send(
            &self,
            method: &str,
            path: &str,
            _: Option<&str>,
            _: &[(&str, &str)],
            _: &[u8],
        ) -> Result<(u16, Vec<u8>), CloudError> {
            self.seen.lock().unwrap().push(format!("{method} {path}"));
            if self.reply.0 == 0 {
                return Err(CloudError::Offline);
            }
            Ok(self.reply.clone())
        }
    }

    fn remote(status: u16, body: &[u8]) -> (Supabase, Arc<Fake>) {
        let http = Arc::new(Fake {
            reply: (status, body.to_vec()),
            ..Fake::default()
        });
        let access = Access {
            user: "u1".into(),
            token: "t".into(),
        };
        let remote = Supabase {
            http: http.clone(),
            access,
        };
        (remote, http)
    }

    #[test]
    fn put_new_inserts_version_one() {
        let (r, http) = remote(201, b"");
        assert_eq!(r.put("ab", "Mina", "{}", None), Ok(Put::Saved(1)));
        assert_eq!(http.seen.lock().unwrap()[0], "POST /rest/v1/campaigns");
    }

    #[test]
    fn put_filters_by_base_version() {
        let (r, http) = remote(200, br#"[{"version":5}]"#);
        assert_eq!(r.put("ab", "Mina", "{}", Some(&at(4))), Ok(Put::Saved(5)));
        assert!(http.seen.lock().unwrap()[0].contains("version=eq.4"));
    }

    #[test]
    fn put_zero_rows_is_stale() {
        assert_eq!(
            remote(200, b"[]").0.put("ab", "M", "{}", Some(&at(4))),
            Ok(Put::Stale)
        );
    }

    #[test]
    fn duplicate_is_stale() {
        assert_eq!(
            remote(409, b"").0.put("ab", "M", "{}", None),
            Ok(Put::Stale)
        );
    }

    #[test]
    fn offline_is_offline() {
        assert_eq!(remote(0, b"").0.list(), Err(CloudError::Offline));
        assert_eq!(remote(503, b"").0.list(), Err(CloudError::Offline));
    }

    #[test]
    fn get_image_rejects_wrong_hash() {
        assert_eq!(
            remote(200, b"outra").0.get_image("ab"),
            Err(CloudError::Refused)
        );
        let hash = digest(b"certa");
        assert_eq!(
            remote(200, b"certa").0.get_image(&hash),
            Ok(b"certa".to_vec())
        );
    }

    #[test]
    fn ids_cannot_change_the_address() {
        let (r, http) = remote(200, b"[]");
        assert_eq!(r.fetch("ab&owner=eq.x"), Err(CloudError::Refused));
        assert!(http.seen.lock().unwrap().is_empty());
    }
}
