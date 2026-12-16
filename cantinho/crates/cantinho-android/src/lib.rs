//! A ponte do Android: o Kotlin chama estas funções e recebe sempre JSON, como a tela do PC.
//!
//! Toda resposta é `{"ok": ...}` ou `{"err": <código>}`. Nenhum panic atravessa a fronteira.
//! As regras ficam em `cantinho-app`; aqui só se converte texto em chamadas e de volta.

mod account;
mod cloud;
mod jni_glue;

pub use account::account;
pub use cloud::cloud;

use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard, PoisonError,
    },
};

use cantinho_app::{App, Error};
use cantinho_core::error::ErrorCode;
use cantinho_lan::{local_address, Notify};
use serde::{de::DeserializeOwned, Serialize};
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

/// Um `Id` ou `PlayerId`, como o texto que o estado entrega.
fn parse_id<T: DeserializeOwned>(text: &str) -> Result<T, Error> {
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

fn parse_json(text: &str) -> Result<Value, Error> {
    serde_json::from_str(text).map_err(|_| INVALID)
}

pub fn delete(campaign: &str) -> String {
    with_app(|app| app.delete(parse_id(campaign)?))
}

/// Os arquivos do núcleo são JSON: vão como texto, e o erro vem como nos outros pedidos.
fn text(bytes: Vec<u8>) -> Result<String, Error> {
    String::from_utf8(bytes).map_err(|_| INVALID)
}

pub fn backup(campaign: &str) -> String {
    with_app(|app| text(app.backup(parse_id(campaign)?)?))
}

pub fn template_file(campaign: &str) -> String {
    with_app(|app| text(app.template_file(parse_id(campaign)?)?))
}

/// Sem `replace`, a campanha que já existe responde `exists` e fica como está.
pub fn restore(copy: &[u8], replace: bool) -> String {
    with_app(|app| app.restore(copy, replace))
}

/// `webp` já reduzido pela tela; quem decide se serve é o núcleo.
pub fn add_image(webp: &[u8], width: i32, height: i32) -> String {
    let side = |value| u16::try_from(value).map_err(|_| INVALID);
    with_app(|app| app.add_image(webp, side(width)?, side(height)?))
}

/// `command` é o mesmo JSON que a tela do PC manda; quem valida é o núcleo.
pub fn execute(campaign: &str, command: &str) -> String {
    with_app(|app| app.execute(parse_id(campaign)?, parse_json(command)?))
}

pub fn save_note(campaign: &str, note: &str) -> String {
    with_app(|app| app.save_note(parse_id(campaign)?, parse_json(note)?))
}

/// Anuncia o endereço deste aparelho na rede local; sem rede, a mesa avisa que só ele alcança.
pub fn open_network(campaign: &str) -> String {
    with_app(|app| app.open_network(parse_id(campaign)?, local_address()))
}

pub fn forget_port(campaign: &str) -> String {
    with_app(|app| app.forget_port(parse_id(campaign)?))
}

pub fn join(code: &str) -> String {
    with_app(|app| app.join(code))
}

pub fn reconnect(campaign: &str) -> String {
    with_app(|app| app.reconnect(parse_id(campaign)?))
}

pub fn disconnect() -> String {
    with_app(|app| {
        app.disconnect();
        Ok(())
    })
}

pub fn accept(player: &str) -> String {
    with_app(|app| app.accept(parse_id(player)?))
}

pub fn reject(player: &str) -> String {
    with_app(|app| app.reject(parse_id(player)?))
}

/// Espera até uns segundos o mestre confirmar: chamar fora da tela.
pub fn leave(campaign: &str) -> String {
    with_app(|app| app.leave(parse_id(campaign)?))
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

    /// A rede pela ponte: a mesa aberta aqui é a do jogador; o mestre é outro aparelho.
    fn play_over_the_network() {
        let gm_dir = tempfile::tempdir().unwrap();
        let mut gm = named(gm_dir.path(), cantinho_lan::silent(), "Lia");
        let campaign = gm.create_campaign("Longe", "").unwrap();
        gm.open_network(campaign, Ipv4Addr::LOCALHOST).unwrap();
        let Some(NetState::Master { code, .. }) = gm.state(None).unwrap().net else {
            panic!("a mesa não abriu");
        };
        let id = serde_json::to_value(campaign).unwrap();
        let id = id.as_str().unwrap();
        let net = || parse(state(Some(id)))["ok"]["net"].clone();
        let me = parse(state(None))["ok"]["me"].as_str().unwrap().to_owned();

        // só o mestre com a mesa aberta aceita ou recusa
        assert_eq!(parse(accept(&me)), json!({ "err": "forbidden" }));
        assert_eq!(parse(reject(&me)), json!({ "err": "forbidden" }));
        assert_eq!(parse(accept("xx")), json!({ "err": "invalid" }));
        // a mesa dos outros não se abre daqui
        assert_eq!(parse(open_network(id)), json!({ "err": "invalid" }));
        assert_eq!(parse(forget_port(id)), json!({ "ok": null }));
        assert_eq!(parse(join("nada")), json!({ "err": "invalid" }));
        assert_eq!(parse(reconnect(id)), json!({ "err": "not_found" }));

        assert_eq!(parse(join(&code)), json!({ "ok": null }));
        until(
            "pedido",
            || matches!(gm.state(None).unwrap().net, Some(NetState::Master { waiting, .. }) if !waiting.is_empty()),
        );
        gm.accept(serde_json::from_value(json!(me)).unwrap())
            .unwrap();
        until("visão", || {
            parse(state(Some(id)))["ok"]["snapshot"]["view"].is_object()
        });
        assert_eq!(net()["status"]["state"], "online");

        assert_eq!(parse(disconnect()), json!({ "ok": null }));
        assert_eq!(net(), Value::Null);
        assert_eq!(parse(reconnect(id)), json!({ "ok": null }));
        until("volta", || net()["status"]["state"] == "online");

        assert_eq!(parse(leave(id)), json!({ "ok": null }));
        assert_eq!(net(), Value::Null);
        assert_eq!(parse(leave(id)), json!({ "err": "not_found" }));
    }

    fn copy_delete_and_restore(id: &str) {
        let text = |reply: String| parse(reply)["ok"].as_str().unwrap().to_owned();
        let copy = text(backup(id));
        assert!(text(template_file(id)).starts_with(['{', '[']));
        assert_eq!(
            parse(restore(copy.as_bytes(), false)),
            json!({ "err": "exists" })
        );
        assert_eq!(parse(restore(copy.as_bytes(), true)), json!({ "ok": id }));
        assert_eq!(parse(delete(id)), json!({ "ok": null }));
        assert_eq!(parse(backup(id)), json!({ "err": "not_found" }));
        assert_eq!(parse(restore(copy.as_bytes(), false)), json!({ "ok": id }));
        assert_eq!(parse(restore(b"nada", false)), json!({ "err": "protocol" }));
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
        let added = parse(add_image(webp, 1, 1));
        let hash = added["ok"]["hash"].as_str().unwrap().to_owned();
        assert_eq!(image(&hash), webp);
        // medida que não cabe no núcleo é recusada, não truncada
        assert_eq!(
            parse(add_image(webp, 65537, 1)),
            json!({ "err": "invalid" })
        );
        assert_eq!(parse(add_image(b"png", 1, 1)), json!({ "err": "invalid" }));
        assert!(image("nada").is_empty());

        // um comando como o da tela do PC: o pino anda, e o que o núcleo recusa volta como código
        let pin = format!("{:032x}", 1);
        let place = json!({ "type": "save_token", "token": { "id": pin, "x": 10, "y": 10,
            "color": "#b75252", "hidden": false, "kind": { "monster": { "name": "Lobo" } } } });
        assert_eq!(
            parse(execute(&id, &place.to_string())),
            json!({ "ok": null })
        );
        let walk = json!({ "type": "move_token", "id": pin, "x": 40, "y": 60 });
        assert_eq!(
            parse(execute(&id, &walk.to_string())),
            json!({ "ok": null })
        );
        let moved = parse(state(Some(&id)));
        let token = &moved["ok"]["snapshot"]["view"]["tokens"][&pin];
        assert_eq!(token["x"].as_f64(), Some(40.0));
        assert_eq!(token["y"].as_f64(), Some(60.0));
        let nobody = json!({ "type": "move_token", "id": format!("{:032x}", 2), "x": 1, "y": 1 });
        assert_eq!(
            parse(execute(&id, &nobody.to_string())),
            json!({ "err": "not_found" })
        );
        assert_eq!(parse(execute(&id, "{")), json!({ "err": "invalid" }));

        let note = json!({ "content": "pista", "with_gm": false, "with": [] });
        assert_eq!(
            parse(save_note(&id, &note.to_string())),
            json!({ "ok": null })
        );
        assert_eq!(parse(state(Some(&id)))["ok"]["snapshot"]["note"], note);
        assert_eq!(parse(save_note(&id, "1")), json!({ "err": "invalid" }));

        copy_delete_and_restore(&id);

        // no mesmo teste porque a mesa aberta é uma só por processo
        play_over_the_network();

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
