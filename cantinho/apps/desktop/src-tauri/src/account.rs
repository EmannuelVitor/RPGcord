//! A conta no PC: comandos da tela e o retorno do navegador em 127.0.0.1.

use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use cantinho_cloud::{AccountState, Accounts, CloudError, Person, Provider, SecretStore};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::{with, Shared};

/// O Gerenciador de Credenciais do Windows.
struct Vault(String);

impl SecretStore for Vault {
    fn get(&self, key: &str) -> Result<Option<String>, CloudError> {
        match self.entry(key)?.get_password() {
            Ok(text) => Ok(Some(text)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(CloudError::Storage),
        }
    }

    fn set(&self, key: &str, value: Option<&str>) -> Result<(), CloudError> {
        let entry = self.entry(key)?;
        let result = match value {
            Some(text) => entry.set_password(text),
            None => match entry.delete_credential() {
                Err(keyring::Error::NoEntry) => Ok(()),
                other => other,
            },
        };
        result.map_err(|_| CloudError::Storage)
    }
}

impl Vault {
    fn entry(&self, key: &str) -> Result<keyring::Entry, CloudError> {
        keyring::Entry::new(&self.0, key).map_err(|_| CloudError::Storage)
    }

    fn new(window: &AppHandle, legacy: bool) -> Self {
        let name = if legacy {
            crate::LEGACY_ID
        } else {
            window.config().identifier.as_str()
        };
        // Só ao desenvolver, a janela com pasta própria também tem a sua conta.
        #[cfg(debug_assertions)]
        if let Some(dir) = std::env::var_os("CANTINHO_DADOS") {
            return Self(format!("{name}:{}", dir.to_string_lossy()));
        }
        Self(name.to_owned())
    }
}

pub struct Account {
    accounts: Arc<Accounts>,
    /// Muda a cada login começado ou cancelado; quem espera por um antigo desiste.
    attempt: Arc<AtomicU64>,
}

impl Account {
    pub fn accounts(&self) -> Arc<Accounts> {
        self.accounts.clone()
    }

    pub fn open(window: AppHandle, legacy: bool) -> Account {
        let accounts = Arc::new(Accounts::open(Box::new(Vault::new(&window, legacy))));
        let resumed = accounts.clone();
        std::thread::spawn(move || {
            let _ = resumed.resume();
            let _ = resumed.check_access();
            changed(&window);
        });
        Account {
            accounts,
            attempt: Arc::default(),
        }
    }
}

fn changed(window: &AppHandle) {
    let _ = window.emit("account-changed", ());
}

/// Espera o navegador pedir `/callback?...` e devolve o alvo. `None` se `keep` desistir.
fn wait_callback(listener: &TcpListener, keep: impl Fn() -> bool) -> Option<String> {
    listener.set_nonblocking(true).ok()?;
    while keep() {
        let Ok((mut stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        // uma conexão calada ou estragada não pode encerrar a espera
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let mut request = Vec::new();
        let mut chunk = [0u8; 2048];
        while !request.windows(2).any(|w| w == b"\r\n") && request.len() < 16 * 1024 {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => request.extend_from_slice(&chunk[..n]),
            }
        }
        let line = String::from_utf8_lossy(&request);
        let target = line
            .strip_prefix("GET ")
            .and_then(|rest| rest.split(' ').next())
            .filter(|target| target.starts_with("/callback?"));
        let (status, body) = match target {
            Some(_) => ("200 OK", include_str!("callback.html")),
            None => ("404 Not Found", ""),
        };
        let _ = write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        if let Some(target) = target {
            return Some(target.to_owned());
        }
    }
    None
}

#[tauri::command]
pub fn account_state(account: State<Account>) -> AccountState {
    account.accounts.state()
}

#[tauri::command]
pub fn sign_in(
    window: AppHandle,
    account: State<Account>,
    provider: Provider,
) -> Result<(), CloudError> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|_| CloudError::Storage)?;
    let port = listener
        .local_addr()
        .map_err(|_| CloudError::Storage)?
        .port();
    // antes de começar: uma espera antiga que vença agora não pode cancelar este login
    let mine = account.attempt.fetch_add(1, Ordering::SeqCst) + 1;
    let url = account
        .accounts
        .begin(provider, &format!("http://127.0.0.1:{port}/callback"))?;
    if window.opener().open_url(url, None::<&str>).is_err() {
        account.accounts.cancel();
        return Err(CloudError::Storage);
    }
    let (accounts, attempt) = (account.accounts.clone(), account.attempt.clone());
    std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(300);
        let current = || attempt.load(Ordering::SeqCst) == mine;
        loop {
            let Some(target) = wait_callback(&listener, || current() && Instant::now() < deadline)
            else {
                if current() {
                    accounts.cancel();
                }
                break;
            };
            let result = accounts.finish(&target);
            // um retorno que não é deste login não encerra a espera
            if result == Err(CloudError::Rejected) && accounts.state() == AccountState::Waiting {
                continue;
            }
            if let Err(error) = result.and_then(|()| accounts.check_access()) {
                let _ = window.emit("account-error", error);
            }
            if let Some(main) = window.get_webview_window("main") {
                let _ = main.set_focus();
            }
            break;
        }
        changed(&window);
    });
    Ok(())
}

#[tauri::command]
pub fn cancel_sign_in(account: State<Account>) {
    account.attempt.fetch_add(1, Ordering::SeqCst);
    account.accounts.cancel();
}

/// Sem conta o app fecha: a mesa aberta também.
#[tauri::command(async)]
pub fn sign_out(app: State<Shared>, account: State<Account>) -> Result<(), CloudError> {
    let _ = with(&app, |app| {
        app.disconnect();
        Ok(())
    });
    account.accounts.sign_out()
}

#[tauri::command(async)]
pub fn redeem_invite(account: State<Account>, code: String) -> Result<(), CloudError> {
    account.accounts.redeem(&code)
}

#[tauri::command(async)]
pub fn new_app_invite(account: State<Account>) -> Result<String, CloudError> {
    account.accounts.new_app_invite()
}

#[tauri::command(async)]
pub fn people(account: State<Account>) -> Result<Vec<Person>, CloudError> {
    account.accounts.people()
}

#[tauri::command(async)]
pub fn set_can_invite(
    account: State<Account>,
    account_id: String,
    allow: bool,
) -> Result<(), CloudError> {
    account.accounts.set_can_invite(&account_id, allow)
}

#[tauri::command(async)]
pub fn delete_account(account: State<Account>) -> Result<(), CloudError> {
    account.accounts.delete_account()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpStream;

    fn get(port: u16, path: &str) -> std::thread::JoinHandle<String> {
        let path = path.to_owned();
        std::thread::spawn(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(stream, "GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let mut reply = String::new();
            let _ = stream.read_to_string(&mut reply);
            reply
        })
    }

    fn listener() -> (TcpListener, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        (listener, port)
    }

    #[test]
    fn listener_returns_callback_target() {
        let (listener, port) = listener();
        let browser = get(port, "/callback?code=x");
        assert_eq!(
            wait_callback(&listener, || true).as_deref(),
            Some("/callback?code=x")
        );
        let reply = browser.join().unwrap();
        assert!(reply.starts_with("HTTP/1.1 200") && reply.contains("Pode voltar ao Cantinho"));
    }

    #[test]
    fn listener_ignores_other_paths() {
        let (listener, port) = listener();
        let client = std::thread::spawn(move || {
            let first = get(port, "/favicon.ico").join().unwrap();
            get(port, "/callback?code=y").join().unwrap();
            first
        });
        assert_eq!(
            wait_callback(&listener, || true).as_deref(),
            Some("/callback?code=y")
        );
        assert!(client.join().unwrap().starts_with("HTTP/1.1 404"));
    }

    #[test]
    fn listener_stops_on_cancel() {
        let (listener, _) = listener();
        assert_eq!(wait_callback(&listener, || false), None);
    }
}
