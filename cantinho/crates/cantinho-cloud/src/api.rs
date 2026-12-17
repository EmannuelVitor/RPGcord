//! As chamadas ao Supabase Auth.

use std::time::Duration;

use serde_json::{json, Value};

use crate::{CloudError, Profile};

pub struct Tokens {
    pub access: String,
    pub refresh: String,
    pub profile: Profile,
    /// Por quantos segundos `access` vale.
    pub expires_in: u64,
}

pub trait Http: Send + Sync {
    fn post(
        &self,
        path: &str,
        bearer: Option<&str>,
        body: Value,
    ) -> Result<(u16, Value), CloudError>;

    /// Pedido cru, para o que não é JSON de ida e volta.
    fn send(
        &self,
        _method: &str,
        _path: &str,
        _bearer: Option<&str>,
        _headers: &[(&str, &str)],
        _body: &[u8],
    ) -> Result<(u16, Vec<u8>), CloudError> {
        Err(CloudError::Offline)
    }
}

pub fn exchange(h: &dyn Http, code: &str, verifier: &str) -> Result<Tokens, CloudError> {
    let body = json!({ "auth_code": code, "code_verifier": verifier });
    tokens(h.post("/auth/v1/token?grant_type=pkce", None, body)?)
}

pub fn refresh(h: &dyn Http, token: &str) -> Result<Tokens, CloudError> {
    let body = json!({ "refresh_token": token });
    let (status, body) = h.post("/auth/v1/token?grant_type=refresh_token", None, body)?;
    // só a resposta que fala da sessão desloga: chave trocada ou bloqueio no caminho também dão 401 e 403
    if check(status) == Err(CloudError::Rejected) && !session_is_over(&body) {
        return Err(CloudError::Offline);
    }
    tokens((status, body))
}

fn session_is_over(body: &Value) -> bool {
    matches!(
        body["error_code"].as_str(),
        Some(
            "refresh_token_not_found"
                | "refresh_token_already_used"
                | "session_not_found"
                | "session_expired"
                | "user_not_found"
                | "user_banned"
        )
    )
}

/// Só 400, 401 e 403 querem dizer "esta sessão não vale"; o resto é tentar de novo depois.
pub fn check(status: u16) -> Result<(), CloudError> {
    match status {
        200..=299 => Ok(()),
        400 | 401 | 403 => Err(CloudError::Rejected),
        _ => Err(CloudError::Offline),
    }
}

fn tokens((status, body): (u16, Value)) -> Result<Tokens, CloudError> {
    check(status)?;
    let text = |value: &Value| value.as_str().filter(|t| !t.is_empty()).map(str::to_owned);
    let user = &body["user"];
    let meta = &user["user_metadata"];
    let (Some(access), Some(refresh), Some(id)) = (
        text(&body["access_token"]),
        text(&body["refresh_token"]),
        text(&user["id"]),
    ) else {
        return Err(CloudError::Offline);
    };
    let name = text(&meta["full_name"]).or_else(|| text(&meta["name"]));
    Ok(Tokens {
        access,
        refresh,
        expires_in: body["expires_in"].as_u64().unwrap_or(3600),
        profile: Profile {
            id,
            // vêm do provedor sem limite, e o cofre do Windows tem um
            name: name.map_or_else(|| "Aventureiro".into(), |n| n.chars().take(80).collect()),
            avatar_url: text(&meta["avatar_url"])
                .or_else(|| text(&meta["picture"]))
                .filter(|url| url.len() <= 512),
        },
    })
}

/// O Supabase de verdade.
pub struct Supabase {
    base: &'static str,
    key: &'static str,
    agent: ureq::Agent,
}

impl Supabase {
    pub fn new(base: &'static str, key: &'static str) -> Supabase {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(15)))
            .http_status_as_error(false)
            .allow_non_standard_methods(true)
            .build();
        Supabase {
            base,
            key,
            agent: config.into(),
        }
    }
}

impl Http for Supabase {
    fn post(
        &self,
        path: &str,
        bearer: Option<&str>,
        body: Value,
    ) -> Result<(u16, Value), CloudError> {
        let headers = [("content-type", "application/json")];
        let (status, bytes) =
            self.send("POST", path, bearer, &headers, body.to_string().as_bytes())?;
        Ok((
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        ))
    }

    fn send(
        &self,
        method: &str,
        path: &str,
        bearer: Option<&str>,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Result<(u16, Vec<u8>), CloudError> {
        let mut request = ureq::http::Request::builder()
            .method(method)
            .uri(format!("{}{path}", self.base))
            .header("apikey", self.key);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if let Some(token) = bearer {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let request = request.body(body).map_err(|_| CloudError::Refused)?;
        let mut response = self.agent.run(request).map_err(|_| CloudError::Offline)?;
        let status = response.status().as_u16();
        let bytes = response
            .body_mut()
            .with_config()
            .limit(16 * 1024 * 1024)
            .read_to_vec()
            .map_err(|_| CloudError::Offline)?;
        Ok((status, bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Fake(u16, Value, Mutex<Vec<(String, Value)>>);
    impl Http for Fake {
        fn post(
            &self,
            path: &str,
            _: Option<&str>,
            body: Value,
        ) -> Result<(u16, Value), CloudError> {
            self.2.lock().unwrap().push((path.into(), body));
            Ok((self.0, self.1.clone()))
        }
    }
    fn fake(status: u16, body: Value) -> Fake {
        Fake(status, body, Mutex::default())
    }
    fn ok() -> Value {
        json!({"access_token": "a", "refresh_token": "r",
               "user": {"id": "u1", "user_metadata": {"full_name": "Ana", "avatar_url": "https://img"}}})
    }

    #[test]
    fn exchange_posts_code_and_verifier() {
        let h = fake(200, ok());
        let tokens = exchange(&h, "c", "v").unwrap();
        assert_eq!(tokens.profile.name, "Ana");
        assert_eq!(
            h.2.lock().unwrap()[0],
            (
                "/auth/v1/token?grant_type=pkce".to_string(),
                json!({"auth_code": "c", "code_verifier": "v"})
            )
        );
    }

    #[test]
    fn refresh_400_is_rejected() {
        assert_eq!(
            refresh(
                &fake(400, json!({"error_code": "refresh_token_not_found"})),
                "r"
            )
            .err(),
            Some(CloudError::Rejected)
        );
    }

    #[test]
    fn invalid_api_key_does_not_end_the_session() {
        let body = json!({"message": "Invalid API key"});
        assert_eq!(
            refresh(&fake(401, body), "r").err(),
            Some(CloudError::Offline)
        );
    }

    #[test]
    fn profile_from_the_provider_is_bounded() {
        let body = json!({"access_token": "a", "refresh_token": "r", "user": {"id": "u1",
            "user_metadata": {"full_name": "a".repeat(500), "avatar_url": "h".repeat(600)}}});
        let profile = exchange(&fake(200, body), "c", "v").unwrap().profile;
        assert_eq!((profile.name.len(), profile.avatar_url), (80, None));
    }

    #[test]
    fn refresh_503_is_offline() {
        assert_eq!(
            refresh(&fake(503, Value::Null), "r").err(),
            Some(CloudError::Offline)
        );
    }

    #[test]
    fn missing_name_falls_back() {
        let body = json!({"access_token": "a", "refresh_token": "r", "user": {"id": "u1"}});
        assert_eq!(
            exchange(&fake(200, body), "c", "v").unwrap().profile.name,
            "Aventureiro"
        );
    }
}
