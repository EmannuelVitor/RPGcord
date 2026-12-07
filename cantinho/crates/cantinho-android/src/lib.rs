//! A ponte do Android: o Kotlin chama estas funções e recebe sempre JSON, como a tela do PC.
//!
//! Toda resposta é `{"ok": ...}` ou `{"err": <código>}`. Nenhum panic atravessa a fronteira.
//! As regras ficam em `cantinho-app`; aqui só se converte texto em chamadas e de volta.

mod jni_glue;

use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard, PoisonError,
    },
};

use cantinho_app::{App, Error};
use cantinho_core::{error::ErrorCode, id::Id};
use cantinho_lan::Notify;
use serde::Serialize;
use serde_json::{json, Value};

/// O aplicativo aberto e a chave que liga o aviso à tela.
struct Open {
    app: App,
    live: Arc<AtomicBool>,
}

/// Fechar a mesa (ou abrir outra) desliga o aviso: threads da rede que ainda vivem não chamam mais a tela.
impl Drop for Open {
    fn drop(&mut self) {
        self.live.store(false, Ordering::SeqCst);
    }
}

/// Um aplicativo por processo, como o estado do Tauri no PC.
static APP: Mutex<Option<Open>> = Mutex::new(None);

const INVALID: Error = Error::Engine(ErrorCode::Invalid);

fn lock() -> MutexGuard<'static, Option<Open>> {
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

/// O aviso para o núcleo: chama `changed` enquanto `live` for verdadeiro.
fn gated(live: Arc<AtomicBool>, changed: impl Fn() + Send + Sync + 'static) -> Notify {
    Arc::new(move || {
        if live.load(Ordering::SeqCst) {
            // um panic na tela não pode derrubar a thread da rede
            let _ = catch_unwind(AssertUnwindSafe(&changed));
        }
    })
}

fn value(data: impl Serialize) -> Result<Value, Error> {
    serde_json::to_value(data).map_err(|_| INVALID)
}

/// Roda `act` no aplicativo aberto.
fn with_app<T: Serialize>(act: impl FnOnce(&mut App) -> Result<T, Error>) -> String {
    call(|| match lock().as_mut() {
        Some(open) => value(act(&mut open.app)?),
        None => Err(INVALID),
    })
}

fn parse_id(text: &str) -> Result<Id, Error> {
    serde_json::from_value(Value::String(text.into())).map_err(|_| INVALID)
}

/// Abre a mesa em `dir`; `changed` é chamado, de qualquer thread, quando algo muda na rede.
pub fn open(dir: &str, changed: impl Fn() + Send + Sync + 'static) -> String {
    call(|| {
        let live = Arc::new(AtomicBool::new(true));
        let app = App::open(PathBuf::from(dir), gated(live.clone(), changed))?;
        *lock() = Some(Open { app, live });
        Ok(Value::Null)
    })
}

/// Fecha a mesa: depois disso `changed` não é mais chamado.
pub fn close() {
    lock().take();
}

pub fn state(selected: Option<&str>) -> String {
    with_app(|app| app.state(selected.map(parse_id).transpose()?))
}

/// Os bytes da imagem; vazio se ela ainda não está neste aparelho. A exceção à resposta em JSON.
pub fn image(hash: &str) -> Vec<u8> {
    catch_unwind(|| lock().as_ref().and_then(|open| open.app.image(hash)))
        .ok()
        .flatten()
        .unwrap_or_default()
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
    use std::{
        net::Ipv4Addr,
        sync::atomic::AtomicUsize,
        thread,
        time::{Duration, Instant},
    };

    use cantinho_app::NetState;

    use super::*;

    fn parse(reply: String) -> Value {
        serde_json::from_str(&reply).unwrap()
    }

    fn until(what: &str, mut ready: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !ready() {
            assert!(Instant::now() < deadline, "não aconteceu: {what}");
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn named(dir: &std::path::Path, notify: Notify, name: &str) -> App {
        let mut app = App::open(dir.to_path_buf(), notify).unwrap();
        app.set_name(name).unwrap();
        app
    }

    #[test]
    fn full_cycle() {
        // antes de abrir, nada funciona, mas sem panic
        assert_eq!(parse(state(None)), json!({ "err": "invalid" }));

        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            parse(open(dir.path().to_str().unwrap(), || {})),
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

        // a imagem volta como bytes; a que não existe, vazia
        let webp = b"RIFF\0\0\0\0WEBPresto";
        let added = lock().as_mut().unwrap().app.add_image(webp, 1, 1);
        let hash = added.unwrap().hash;
        assert_eq!(image(&hash), webp);
        assert!(image("nada").is_empty());

        // fechada, volta a recusar
        close();
        assert_eq!(parse(state(None)), json!({ "err": "invalid" }));
        assert!(image(&hash).is_empty());
    }

    #[test]
    fn panic_becomes_storage_error() {
        let reply = call(|| panic!("falhou"));
        assert_eq!(parse(reply), json!({ "err": "storage" }));
    }

    #[test]
    fn gate_stops_calls_and_survives_panics() {
        let live = Arc::new(AtomicBool::new(true));
        let calls = Arc::new(AtomicUsize::new(0));
        let seen = calls.clone();
        let notify = gated(live.clone(), move || {
            seen.fetch_add(1, Ordering::SeqCst);
            panic!("tela quebrou");
        });
        notify();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        live.store(false, Ordering::SeqCst);
        notify();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    /// Um jogador pede para entrar na mesa: o mestre precisa ser avisado, e só enquanto aberta.
    #[test]
    fn network_change_reaches_the_listener() {
        let (gm_dir, ana_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let live = Arc::new(AtomicBool::new(true));
        let calls = Arc::new(AtomicUsize::new(0));
        let seen = calls.clone();
        let notify = gated(live.clone(), move || {
            seen.fetch_add(1, Ordering::SeqCst);
        });

        let mut gm = named(gm_dir.path(), notify, "Lia");
        let mut ana = named(ana_dir.path(), cantinho_lan::silent(), "Ana");
        let campaign = gm.create_campaign("Mesa", "").unwrap();
        gm.open_network(campaign, Ipv4Addr::LOCALHOST).unwrap();
        let Some(NetState::Master { code, .. }) = gm.state(None).unwrap().net else {
            panic!("a mesa não está aberta");
        };
        ana.join(&code).unwrap();
        until("aviso", || calls.load(Ordering::SeqCst) > 0);

        live.store(false, Ordering::SeqCst);
        let before = calls.load(Ordering::SeqCst);
        ana.disconnect();
        thread::sleep(Duration::from_millis(300));
        assert_eq!(calls.load(Ordering::SeqCst), before);
    }
}
