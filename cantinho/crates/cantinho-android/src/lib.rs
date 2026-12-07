//! A ponte do Android: o Kotlin chama estas funções e recebe sempre JSON, como a tela do PC.
//!
//! Toda resposta é `{"ok": ...}` ou `{"err": <código>}`. Nenhum panic atravessa a fronteira.
//! As regras ficam em `cantinho-app`; aqui só se converte texto em chamadas e de volta.

mod jni_glue;

use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
};

use cantinho_app::{App, Error};
use cantinho_core::{error::ErrorCode, id::Id};
use serde::Serialize;
use serde_json::{json, Value};

/// Um aplicativo por processo, como o estado do Tauri no PC.
static APP: Mutex<Option<App>> = Mutex::new(None);

const INVALID: Error = Error::Engine(ErrorCode::Invalid);

fn lock() -> MutexGuard<'static, Option<App>> {
    APP.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Roda o pedido e o transforma na resposta JSON.
fn call(act: impl FnOnce() -> Result<Value, Error>) -> String {
    let reply = match catch_unwind(AssertUnwindSafe(act)) {
        Ok(Ok(value)) => json!({ "ok": value }),
        Ok(Err(error)) => json!({ "err": error }),
        Err(_) => json!({ "err": ErrorCode::Storage }),
    };
    reply.to_string()
}

fn value(data: impl Serialize) -> Result<Value, Error> {
    serde_json::to_value(data).map_err(|_| INVALID)
}

/// Roda `act` no aplicativo aberto.
fn with_app<T: Serialize>(act: impl FnOnce(&mut App) -> Result<T, Error>) -> String {
    call(|| match lock().as_mut() {
        Some(app) => value(act(app)?),
        None => Err(INVALID),
    })
}

fn parse_id(text: &str) -> Result<Id, Error> {
    serde_json::from_value(Value::String(text.into())).map_err(|_| INVALID)
}

pub fn open(dir: &str) -> String {
    call(|| {
        let app = App::open(PathBuf::from(dir), cantinho_lan::silent())?;
        *lock() = Some(app);
        Ok(Value::Null)
    })
}

pub fn state(selected: Option<&str>) -> String {
    with_app(|app| app.state(selected.map(parse_id).transpose()?))
}

pub fn catalog() -> String {
    call(|| value(cantinho_app::catalog()))
}

pub fn set_name(name: &str) -> String {
    with_app(|app| app.set_name(name))
}

pub fn create_campaign(name: &str, description: &str) -> String {
    with_app(|app| app.create_campaign(name, description))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(reply: String) -> Value {
        serde_json::from_str(&reply).unwrap()
    }

    #[test]
    fn full_cycle() {
        // antes de abrir, nada funciona, mas sem panic
        assert_eq!(parse(state(None)), json!({ "err": "invalid" }));

        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            parse(open(dir.path().to_str().unwrap())),
            json!({ "ok": null })
        );

        // sem nome, não cria campanha
        assert_eq!(
            parse(create_campaign("Mesa", "")),
            json!({ "err": "invalid" })
        );
        assert_eq!(parse(set_name("Ana")), json!({ "ok": null }));

        let created = parse(create_campaign("Mesa", "teste"));
        let id = created["ok"].as_str().unwrap().to_owned();

        let listed = parse(state(None));
        let campaigns = listed["ok"]["campaigns"].as_array().unwrap();
        assert_eq!(campaigns.len(), 1);
        assert_eq!(campaigns[0]["name"], "Mesa");
        assert_eq!(campaigns[0]["campaign"], id);
        assert!(parse(state(Some(&id)))["ok"]["snapshot"].is_object());

        assert_eq!(parse(state(Some("xx"))), json!({ "err": "invalid" }));
        assert!(parse(catalog())["ok"]["dice"].is_array());
    }
}
