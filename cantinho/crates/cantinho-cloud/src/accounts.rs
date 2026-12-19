//! A conta neste aparelho: começar o login, receber o retorno, continuar logado, sair.

use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    access::Grant,
    api::{self, Http, Supabase},
    campaigns, pkce,
    realtime::{
        meet::{self, Rendezvous},
        socket::{self, Bus, Socket, Timing},
    },
    tables, CloudError, Profile, Provider, Remote, SecretStore, Tables,
};
use cantinho_lan::conn::{Accept, Dial};

const SESSION: &str = "sessao";
const PENDING: &str = "login";
const PATIENCE_SECS: u64 = 300;

#[derive(Clone)]
pub(crate) struct Access {
    pub user: String,
    pub token: String,
}

/// A conta logada, como o Realtime a vê.
struct Online(Arc<Accounts>);

impl Rendezvous for Online {
    fn account(&self) -> Result<String, CloudError> {
        Ok(self.0.access()?.1.user)
    }

    fn connect(&self) -> Result<Arc<dyn Bus>, CloudError> {
        let server = self.0.server()?;
        let host = server.base.replacen("http", "ws", 1);
        let url = format!(
            "{host}/realtime/v1/websocket?apikey={}&vsn=1.0.0",
            server.key
        );
        let accounts = self.0.clone();
        let token = move || Ok(accounts.access()?.1.token);
        let socket = Socket::start(socket::open(&url)?, Box::new(token), Timing::default());
        Ok(Arc::new(socket))
    }

    fn announce(&self, topic: &str, payload: serde_json::Value) -> Result<(), CloudError> {
        let (http, access) = self.0.access()?;
        let body = json!({ "messages": [
            { "topic": topic, "event": "m", "payload": payload, "private": true }
        ]});
        let (status, _) = http.post("/realtime/v1/api/broadcast", Some(&access.token), body)?;
        api::check(status)
    }

    fn devices(&self, campaign: &str) -> Result<Vec<(String, String)>, CloudError> {
        let devices = self.0.tables()?.member_devices(campaign)?;
        Ok(devices.into_iter().map(|d| (d.account, d.key)).collect())
    }
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AccountState {
    Unavailable,
    SignedOut,
    Waiting,
    SignedIn { profile: Profile, access: Grant },
}

#[derive(Serialize, Deserialize)]
struct Session {
    refresh: String,
    profile: Profile,
    /// O que o servidor disse que esta conta pode, da última vez que respondeu.
    #[serde(default)]
    access: Grant,
}

#[derive(Serialize, Deserialize)]
struct Pending {
    verifier: String,
    nonce: String,
    at: u64,
}

struct Server {
    http: Arc<dyn Http>,
    base: String,
    key: String,
}

pub struct Accounts {
    server: Option<Server>,
    secrets: Box<dyn SecretStore>,
    now: Box<dyn Fn() -> u64 + Send + Sync>,
    /// Uma mudança de sessão por vez: o refresh token do Supabase é de uso único.
    turn: Mutex<()>,
    /// O access token da sessão atual e até quando vale. Só em memória.
    access: Mutex<Option<(Access, u64)>>,
}

impl Accounts {
    pub fn open(secrets: Box<dyn SecretStore>) -> Accounts {
        let server = match (
            option_env!("CANTINHO_SUPABASE_URL"),
            option_env!("CANTINHO_SUPABASE_KEY"),
        ) {
            (Some(base), Some(key)) if !base.is_empty() && !key.is_empty() => Some(Server {
                http: Arc::new(Supabase::new(base, key)),
                base: base.trim_end_matches('/').into(),
                key: key.into(),
            }),
            _ => None,
        };
        let now = || {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |t| t.as_secs())
        };
        Accounts {
            server,
            secrets,
            now: Box::new(now),
            turn: Mutex::new(()),
            access: Mutex::default(),
        }
    }

    /// A nuvem das campanhas, presa à conta logada agora.
    pub fn remote(&self) -> Result<Box<dyn Remote>, CloudError> {
        let (http, access) = self.access()?;
        Ok(Box::new(campaigns::Supabase { http, access }))
    }

    /// As mesas pela internet, presas à conta logada agora.
    pub fn tables(&self) -> Result<Box<dyn Tables>, CloudError> {
        let (http, access) = self.access()?;
        Ok(Box::new(tables::Supabase { http, access }))
    }

    /// Por onde o mestre de `campaign` recebe os jogadores pela internet.
    pub fn acceptor(self: &Arc<Self>, campaign: &str) -> Box<dyn Accept> {
        meet::acceptor(Arc::new(Online(self.clone())), campaign)
    }

    /// Por onde o aparelho de chave `key` chega ao mestre de `campaign` pela internet.
    pub fn dialer(self: &Arc<Self>, campaign: &str, key: &str) -> Arc<dyn Dial> {
        meet::dialer(Arc::new(Online(self.clone())), campaign, key)
    }

    /// Um access token com pelo menos um minuto de vida.
    pub(crate) fn access(&self) -> Result<(Arc<dyn Http>, Access), CloudError> {
        let server = self.server()?;
        let _turn = self.turn();
        let fresh = self
            .cached()
            .clone()
            .filter(|(_, until)| (self.now)() + 60 < *until);
        let access = match fresh {
            Some((access, _)) => access,
            None => {
                self.renew(server)?;
                let cached = self.cached().clone();
                cached.ok_or(CloudError::Rejected)?.0
            }
        };
        Ok((server.http.clone(), access))
    }

    pub fn state(&self) -> AccountState {
        if self.server.is_none() {
            return AccountState::Unavailable;
        }
        if let Ok(Some(session)) = self.read::<Session>(SESSION) {
            return AccountState::SignedIn {
                profile: session.profile,
                access: session.access,
            };
        }
        match self.pending() {
            Some(_) => AccountState::Waiting,
            None => AccountState::SignedOut,
        }
    }

    /// Devolve o endereço que o navegador deve abrir.
    pub fn begin(&self, p: Provider, redirect: &str) -> Result<String, CloudError> {
        let server = self.server()?;
        let pending = Pending {
            verifier: pkce::secret()?,
            nonce: pkce::secret()?,
            at: (self.now)(),
        };
        self.write(PENDING, &pending)?;
        let back = format!("{redirect}?nonce={}", pending.nonce);
        Ok(pkce::authorize_url(
            &server.base,
            p,
            &back,
            &pkce::challenge(&pending.verifier),
        ))
    }

    /// Recebe o endereço de retorno. Só vale o do login que este aparelho começou, uma vez.
    pub fn finish(&self, callback_url: &str) -> Result<(), CloudError> {
        let server = self.server()?;
        let _turn = self.turn();
        let query = callback_url.split_once('?').map_or("", |(_, q)| q);
        let query = query.split('#').next().unwrap_or("");
        let value = |name: &str| {
            query
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .find(|(k, _)| *k == name)
                .map(|(_, v)| v)
        };
        let pending = self.pending().ok_or(CloudError::Rejected)?;
        if value("nonce") != Some(pending.nonce.as_str()) {
            return Err(CloudError::Rejected);
        }
        self.secrets.set(PENDING, None)?;
        if value("error").is_some() {
            return Err(CloudError::Cancelled);
        }
        let code = value("code").ok_or(CloudError::Rejected)?;
        let tokens = api::exchange(&*server.http, code, &pending.verifier)?;
        self.keep(tokens)
    }

    pub fn cancel(&self) {
        let _ = self.secrets.set(PENDING, None);
    }

    /// Confere a sessão ao abrir o app. Sem internet, a pessoa continua logada.
    pub fn resume(&self) -> Result<(), CloudError> {
        let server = self.server()?;
        let _turn = self.turn();
        self.renew(server)
    }

    fn renew(&self, server: &Server) -> Result<(), CloudError> {
        let Some(session) = self.read::<Session>(SESSION)? else {
            return Ok(());
        };
        // se a resposta se perdeu, repetir já: o Supabase aceita o mesmo token por alguns segundos
        let refreshed = match api::refresh(&*server.http, &session.refresh) {
            Err(CloudError::Offline) => api::refresh(&*server.http, &session.refresh),
            other => other,
        };
        match refreshed {
            Ok(tokens) => self.keep(tokens),
            Err(CloudError::Rejected) => {
                self.forget()?;
                Err(CloudError::Rejected)
            }
            Err(other) => Err(other),
        }
    }

    /// Sai deste aparelho, com ou sem internet.
    pub fn sign_out(&self) -> Result<(), CloudError> {
        let server = self.server()?;
        let _turn = self.turn();
        let session = self.read::<Session>(SESSION).ok().flatten();
        self.forget()?;
        if let Some(Ok(tokens)) = session.map(|s| api::refresh(&*server.http, &s.refresh)) {
            let _ = server.http.post(
                "/auth/v1/logout?scope=local",
                Some(&tokens.access),
                json!({}),
            );
        }
        Ok(())
    }

    pub fn delete_account(&self) -> Result<(), CloudError> {
        let server = self.server()?;
        let _turn = self.turn();
        let session = self.read::<Session>(SESSION)?.ok_or(CloudError::Rejected)?;
        let tokens = api::refresh(&*server.http, &session.refresh)?;
        let access = tokens.access.clone();
        self.keep(tokens)?;
        let (status, _) =
            server
                .http
                .post("/functions/v1/delete-account", Some(&access), json!({}))?;
        api::check(status)?;
        self.forget()
    }

    fn forget(&self) -> Result<(), CloudError> {
        *self.cached() = None;
        self.secrets.set(SESSION, None)
    }

    fn cached(&self) -> MutexGuard<'_, Option<(Access, u64)>> {
        self.access.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn server(&self) -> Result<&Server, CloudError> {
        self.server.as_ref().ok_or(CloudError::NotConfigured)
    }

    fn turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn pending(&self) -> Option<Pending> {
        let pending = self.read::<Pending>(PENDING).ok().flatten()?;
        ((self.now)().saturating_sub(pending.at) <= PATIENCE_SECS).then_some(pending)
    }

    fn keep(&self, tokens: api::Tokens) -> Result<(), CloudError> {
        let access = Access {
            user: tokens.profile.id.clone(),
            token: tokens.access,
        };
        *self.cached() = Some((access, (self.now)() + tokens.expires_in));
        // renovar a sessão da mesma conta mantém o que ela pode
        let known = self.read::<Session>(SESSION).ok().flatten();
        let access = known
            .filter(|session| session.profile.id == tokens.profile.id)
            .map(|session| session.access)
            .unwrap_or_default();
        self.write(
            SESSION,
            &Session {
                refresh: tokens.refresh,
                profile: tokens.profile,
                access,
            },
        )
    }

    pub(crate) fn keep_grant(&self, access: Grant) -> Result<(), CloudError> {
        let _turn = self.turn();
        let mut session = self.read::<Session>(SESSION)?.ok_or(CloudError::Rejected)?;
        session.access = access;
        self.write(SESSION, &session)
    }

    fn read<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<Option<T>, CloudError> {
        let Some(text) = self.secrets.get(key)? else {
            return Ok(None);
        };
        serde_json::from_str(&text)
            .map(Some)
            .map_err(|_| CloudError::Storage)
    }

    fn write(&self, key: &str, value: &impl Serialize) -> Result<(), CloudError> {
        let text = serde_json::to_string(value).map_err(|_| CloudError::Storage)?;
        self.secrets.set(key, Some(&text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::{
        collections::HashMap,
        sync::atomic::{AtomicU64, Ordering},
    };

    #[derive(Clone, Default)]
    struct Memory(Arc<Mutex<HashMap<String, String>>>);
    impl SecretStore for Memory {
        fn get(&self, key: &str) -> Result<Option<String>, CloudError> {
            Ok(self.0.lock().unwrap().get(key).cloned())
        }
        fn set(&self, key: &str, value: Option<&str>) -> Result<(), CloudError> {
            let mut map = self.0.lock().unwrap();
            match value {
                Some(v) => drop(map.insert(key.into(), v.into())),
                None => drop(map.remove(key)),
            }
            Ok(())
        }
    }

    /// O segundo campo: quantos dos próximos pedidos perdem a resposta.
    struct Fake(Mutex<u16>, Mutex<u32>, Mutex<Value>);
    impl Http for Fake {
        fn post(&self, path: &str, _: Option<&str>, _: Value) -> Result<(u16, Value), CloudError> {
            let mut lost = self.1.lock().unwrap();
            if *lost > 0 {
                *lost -= 1;
                return Err(CloudError::Offline);
            }
            if path.starts_with("/rest/v1/rpc/") {
                return Ok((200, self.2.lock().unwrap().clone()));
            }
            Ok((
                *self.0.lock().unwrap(),
                json!({"error_code": "session_not_found", "access_token": "a", "refresh_token": "segredo",
                "user": {"id": "u1", "user_metadata": {"full_name": "Ana"}}}),
            ))
        }
    }

    struct Rig {
        store: Memory,
        http: Arc<Fake>,
        clock: Arc<AtomicU64>,
    }
    impl Rig {
        fn new() -> Rig {
            Rig {
                store: Memory::default(),
                http: Arc::new(Fake(Mutex::new(200), Mutex::new(0), Mutex::default())),
                clock: Arc::default(),
            }
        }
        fn open(&self) -> Accounts {
            let clock = self.clock.clone();
            Accounts {
                server: Some(Server {
                    http: self.http.clone(),
                    base: "https://x".into(),
                    key: "k".into(),
                }),
                secrets: Box::new(self.store.clone()),
                now: Box::new(move || clock.load(Ordering::SeqCst)),
                turn: Mutex::new(()),
                access: Mutex::default(),
            }
        }
        /// O retorno que o navegador traria para o login em andamento.
        fn callback(&self) -> String {
            let pending: Pending =
                serde_json::from_str(&self.store.get(PENDING).unwrap().unwrap()).unwrap();
            format!("app.cantinho://auth?nonce={}&code=c", pending.nonce)
        }
        fn signed_in(&self) -> Accounts {
            let a = self.open();
            a.begin(Provider::Google, "app.cantinho://auth").unwrap();
            a.finish(&self.callback()).unwrap();
            a
        }
    }

    fn is_in(a: &Accounts) -> bool {
        matches!(a.state(), AccountState::SignedIn { .. })
    }

    fn grant(a: &Accounts) -> Grant {
        match a.state() {
            AccountState::SignedIn { access, .. } => access,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn access_is_closed_until_the_server_opens_it() {
        let rig = Rig::new();
        let a = rig.signed_in();
        assert_eq!(grant(&a), Grant::default());
        *rig.http.2.lock().unwrap() = json!({"allowed": true, "can_invite": true, "admin": false});
        a.check_access().unwrap();
        assert!(grant(&a).allowed && grant(&a).can_invite);
    }

    #[test]
    fn a_granted_account_stays_open_offline_and_closes_on_sign_out() {
        let rig = Rig::new();
        let a = rig.signed_in();
        *rig.http.2.lock().unwrap() = json!({"allowed": true, "can_invite": false, "admin": false});
        a.check_access().unwrap();
        // renovar a sessão e reabrir o app não perde o acesso
        a.resume().unwrap();
        *rig.http.1.lock().unwrap() = 100;
        assert!(grant(&rig.open()).allowed);
        rig.open().sign_out().unwrap();
        *rig.http.1.lock().unwrap() = 0;
        assert!(!grant(&rig.signed_in()).allowed);
    }

    #[test]
    fn a_wrong_or_repeated_invite_says_so() {
        let rig = Rig::new();
        let a = rig.signed_in();
        for (answer, expected) in [
            ("invalid", CloudError::BadInvite),
            ("slow", CloudError::TooManyTries),
        ] {
            *rig.http.2.lock().unwrap() = json!({ "error": answer });
            assert_eq!(a.redeem("X"), Err(expected));
        }
    }

    #[test]
    fn finish_signs_in_and_persists() {
        let rig = Rig::new();
        rig.signed_in();
        assert!(is_in(&rig.open()));
    }

    #[test]
    fn finish_after_restart_works() {
        let rig = Rig::new();
        rig.open()
            .begin(Provider::Discord, "app.cantinho://auth")
            .unwrap();
        assert_eq!(rig.open().finish(&rig.callback()), Ok(()));
    }

    #[test]
    fn finish_with_other_nonce_is_rejected() {
        let rig = Rig::new();
        let a = rig.open();
        a.begin(Provider::Google, "app.cantinho://auth").unwrap();
        assert_eq!(
            a.finish("app.cantinho://auth?nonce=outro&code=c"),
            Err(CloudError::Rejected)
        );
        assert_eq!(a.state(), AccountState::Waiting);
    }

    #[test]
    fn finish_twice_is_rejected() {
        let rig = Rig::new();
        let a = rig.open();
        a.begin(Provider::Google, "app.cantinho://auth").unwrap();
        let back = rig.callback();
        a.finish(&back).unwrap();
        assert_eq!(a.finish(&back), Err(CloudError::Rejected));
        assert!(is_in(&a));
    }

    #[test]
    fn cancel_returns_to_signed_out() {
        let a = Rig::new().open();
        a.begin(Provider::Google, "app.cantinho://auth").unwrap();
        a.cancel();
        assert_eq!(a.state(), AccountState::SignedOut);
    }

    #[test]
    fn waiting_expires_after_5_min() {
        let rig = Rig::new();
        let a = rig.open();
        a.begin(Provider::Google, "app.cantinho://auth").unwrap();
        let back = rig.callback();
        rig.clock.store(301, Ordering::SeqCst);
        assert_eq!(a.state(), AccountState::SignedOut);
        assert_eq!(a.finish(&back), Err(CloudError::Rejected));
    }

    #[test]
    fn provider_error_in_callback_is_cancelled() {
        let rig = Rig::new();
        let a = rig.open();
        a.begin(Provider::Google, "app.cantinho://auth").unwrap();
        let back = rig.callback().replace("code=c", "error=access_denied");
        assert_eq!(a.finish(&back), Err(CloudError::Cancelled));
        assert_eq!(a.state(), AccountState::SignedOut);
    }

    #[test]
    fn resume_offline_stays_signed_in() {
        let rig = Rig::new();
        let a = rig.signed_in();
        *rig.http.0.lock().unwrap() = 503;
        assert_eq!(a.resume(), Err(CloudError::Offline));
        assert!(is_in(&a));
    }

    #[test]
    fn resume_rejected_signs_out() {
        let rig = Rig::new();
        let a = rig.signed_in();
        *rig.http.0.lock().unwrap() = 400;
        assert_eq!(a.resume(), Err(CloudError::Rejected));
        assert_eq!(a.state(), AccountState::SignedOut);
    }

    #[test]
    fn resume_retries_a_lost_answer_at_once() {
        let rig = Rig::new();
        let a = rig.signed_in();
        *rig.http.1.lock().unwrap() = 1;
        assert_eq!(a.resume(), Ok(()));
    }

    #[test]
    fn sign_out_works_offline() {
        let rig = Rig::new();
        let a = rig.signed_in();
        *rig.http.0.lock().unwrap() = 503;
        a.sign_out().unwrap();
        assert_eq!(a.state(), AccountState::SignedOut);
    }

    #[test]
    fn failed_delete_keeps_the_session() {
        let rig = Rig::new();
        let a = rig.signed_in();
        *rig.http.0.lock().unwrap() = 503;
        assert_eq!(a.delete_account(), Err(CloudError::Offline));
        assert!(is_in(&a));
    }

    #[test]
    fn access_is_reused_until_near_expiry() {
        let rig = Rig::new();
        let a = rig.signed_in();
        *rig.http.0.lock().unwrap() = 503;
        rig.clock.store(3000, Ordering::SeqCst);
        assert!(a.remote().is_ok());
        rig.clock.store(3550, Ordering::SeqCst);
        assert_eq!(a.remote().err(), Some(CloudError::Offline));
    }

    #[test]
    fn state_does_not_contain_tokens() {
        let a = Rig::new().signed_in();
        assert!(!serde_json::to_string(&a.state())
            .unwrap()
            .contains("segredo"));
    }
}
