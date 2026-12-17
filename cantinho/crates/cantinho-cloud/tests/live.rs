//! Contra o projeto de verdade: `cargo test -p cantinho-cloud --test live -- --ignored`.
//! Precisa de CANTINHO_SUPABASE_URL, CANTINHO_SUPABASE_KEY e dos access tokens de duas contas
//! de teste em CANTINHO_TOKEN_A e CANTINHO_TOKEN_B.

use serde_json::Value;

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("falta {name}"))
}

fn call(method: &str, path: &str, token: Option<&str>, body: &str) -> (u16, Value) {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let url = format!("{}{path}", var("CANTINHO_SUPABASE_URL"));
    let key = var("CANTINHO_SUPABASE_KEY");
    let auth = token.map(|t| format!("Bearer {t}"));
    let mut response = match method {
        "GET" => {
            let mut r = agent.get(&url).header("apikey", &key);
            if let Some(a) = &auth {
                r = r.header("authorization", a);
            }
            r.call()
        }
        "PATCH" => {
            let mut r = agent
                .patch(&url)
                .header("apikey", &key)
                .header("content-type", "application/json")
                .header("prefer", "return=representation");
            if let Some(a) = &auth {
                r = r.header("authorization", a);
            }
            r.send(body)
        }
        _ => agent.post(&url).header("apikey", &key).send(body),
    }
    .unwrap();
    let status = response.status().as_u16();
    let text = response.body_mut().read_to_string().unwrap_or_default();
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

fn mine(token_var: &str) -> Vec<Value> {
    let (status, rows) = call(
        "GET",
        "/rest/v1/profiles?select=id",
        Some(&var(token_var)),
        "",
    );
    assert_eq!(status, 200);
    rows.as_array().unwrap().clone()
}

#[test]
#[ignore]
fn anon_reads_nothing() {
    let (status, rows) = call("GET", "/rest/v1/profiles?select=id", None, "");
    assert!(status >= 400 || rows.as_array().is_some_and(Vec::is_empty));
}

#[test]
#[ignore]
fn user_reads_only_self() {
    let (a, b) = (mine("CANTINHO_TOKEN_A"), mine("CANTINHO_TOKEN_B"));
    assert_eq!((a.len(), b.len()), (1, 1));
    assert_ne!(a, b);
}

#[test]
#[ignore]
fn user_cannot_update_other() {
    let other = mine("CANTINHO_TOKEN_B")[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let path = format!("/rest/v1/profiles?id=eq.{other}");
    let (status, rows) = call(
        "PATCH",
        &path,
        Some(&var("CANTINHO_TOKEN_A")),
        r#"{"name":"invadido"}"#,
    );
    assert!(status >= 400 || rows.as_array().is_some_and(Vec::is_empty));
}

#[test]
#[ignore]
fn delete_without_jwt_is_401() {
    assert_eq!(
        call("POST", "/functions/v1/delete-account", None, "{}").0,
        401
    );
}

#[test]
#[ignore]
fn anon_reads_no_campaign() {
    let (status, rows) = call("GET", "/rest/v1/campaigns?select=id", None, "");
    assert!(status >= 400 || rows.as_array().is_some_and(Vec::is_empty));
}

/// A conta A precisa ter ao menos uma campanha enviada.
#[test]
#[ignore]
fn user_cannot_see_or_change_other_campaigns() {
    let (a, b) = (var("CANTINHO_TOKEN_A"), var("CANTINHO_TOKEN_B"));
    let owner = mine("CANTINHO_TOKEN_A")[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let path = format!("/rest/v1/campaigns?owner=eq.{owner}");
    let (status, rows) = call("GET", &path, Some(&a), "");
    assert_eq!(status, 200);
    assert!(!rows.as_array().unwrap().is_empty());
    let (_, seen) = call("GET", &path, Some(&b), "");
    assert!(seen.as_array().is_none_or(Vec::is_empty));
    let (status, changed) = call("PATCH", &path, Some(&b), r#"{"name":"invadida"}"#);
    assert!(status >= 400 || changed.as_array().is_some_and(Vec::is_empty));
}

#[test]
#[ignore]
fn table_data_is_closed_to_the_api() {
    for table in [
        "devices",
        "tables",
        "members",
        "invites",
        "blocks",
        "join_attempts",
    ] {
        let path = format!("/rest/v1/{table}?select=*");
        let (status, _) = call("GET", &path, Some(&var("CANTINHO_TOKEN_A")), "");
        assert!(matches!(status, 401 | 403), "{table}: {status}");
    }
}
