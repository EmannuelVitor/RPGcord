# Cantinho, entrega 1: contas — plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Entrar com Google ou Discord no Cantinho de PC e de Android, continuar logado, sair e excluir a conta.

**Architecture:** Um crate novo, `cantinho-cloud`, faz OAuth com PKCE no Supabase Auth e guarda a sessão. O PC recebe o retorno por HTTP em `127.0.0.1`; o Android, pelo link `app.cantinho://auth**`. Essa configuração é feita no painel; não rodar `supabase config push`. As telas só veem `AccountState`; nunca um token. A conta é independente do `App` atual: nada de campanhas ou rede local muda nesta entrega.

**Tech Stack:** Rust (ureq 3 + rustls, sha2, keyring 3), Tauri 2 + React 19, Kotlin + Compose via JNI, Supabase (Auth, Postgres, Edge Functions).

**Spec:** `docs/superpowers/specs/2026-12-16-cantinho-contas-e-nuvem-design.md`

## Global Constraints

- Provedores: Google e Discord. Sem e-mail e senha.
- "Usar sem conta" continua funcionando inteiro, inclusive sem internet.
- Projeto Supabase só do Cantinho; nunca o do Yoru nem o Firebase antigo.
- Nenhuma chave de serviço no app. Tokens não chegam ao React nem ao Compose, nem a logs ou mensagens de erro.
- Toda tabela com RLS.
- URL e chave publicável entram na compilação por `CANTINHO_SUPABASE_URL` e `CANTINHO_SUPABASE_KEY` (`option_env!`). Sem elas o app compila e a parte de conta não aparece.
- `cantinho-core` e `cantinho-store` não ganham dependências.
- Código simples, sem abstração que só tenha um uso; um commit por tarefa; identificadores em inglês, textos e comentários em português.

## Review Focus

1. A pessoa fecha o navegador sem terminar o login: o app volta a "desconectado" em até 5 min ou no botão Cancelar, sem travar (tarefa 2).
2. O app abre sem internet estando logado: continua logado e usável; só um `400/401` do refresh desloga (tarefa 2).
3. Chega um retorno de login que este app não pediu, ou repetido: é recusado e a sessão atual não muda (tarefas 2 e 6).
4. O Android mata o app enquanto o navegador está na frente: o retorno ainda conclui o login, porque o verificador PKCE fica em disco (tarefa 2).
5. Sair ou excluir a conta: as campanhas locais continuam no aparelho (tarefas 4 e 6).

## Antes de começar (responsável)

As tarefas 1 e 2 não dependem disto. Da 3 em diante, sim.

1. supabase.com → New project → nome `cantinho`, região São Paulo. Anotar **Project URL** e **Publishable key**.
2. console.cloud.google.com → novo projeto → OAuth consent screen (External) → Credentials → OAuth client ID, tipo **Web application**, redirect `https://<ref>.supabase.co/auth/v1/callback`.
3. discord.com/developers → New Application `Cantinho` → OAuth2 → Redirects: o mesmo endereço.
4. No Supabase → Authentication → Providers: ligar Google e Discord e **colar você mesmo** Client ID e Client Secret de cada um.
5. No Supabase → Authentication → URL Configuration → Redirect URLs: `http://127.0.0.1:*/**` e `app.cantinho://auth`.
6. Passar para a sessão só a Project URL e a Publishable key (as duas são públicas). Nenhum secret no chat.

## Arquivos

```
cantinho/crates/cantinho-cloud/   pkce.rs, api.rs, store.rs, accounts.rs, lib.rs
cantinho/supabase/                migrations/0001_profiles.sql, functions/delete-account/index.ts
cantinho/apps/desktop/src-tauri/src/account.rs   comandos e servidor de retorno
cantinho/apps/desktop/src/account/               api.ts, SignIn.tsx, AccountMenu.tsx
cantinho/crates/cantinho-android/src/account.rs   funções da ponte
cantinho/apps/android/.../app/cantinho/          Account.kt, AccountScreen.kt
```

---

### Tarefa 1: PKCE e chamadas ao Supabase Auth

**Files:** Create `crates/cantinho-cloud/{Cargo.toml,src/lib.rs,src/pkce.rs,src/api.rs}`; Modify `cantinho/Cargo.toml` (membro).

**Interfaces — Produces:**
```rust
pub enum Provider { Google, Discord }               // serde: "google" | "discord"
pub struct Profile { pub id: String, pub name: String, pub avatar_url: Option<String> }
pub enum CloudError { Offline, Rejected, Cancelled, Storage, NotConfigured } // serde snake_case
pub(crate) struct Tokens { access: String, refresh: String }   // sem Debug nem Serialize público
pub(crate) trait Http: Send + Sync {
    fn send(&self, method: &str, path: &str, bearer: Option<&str>, body: Option<Value>)
        -> Result<(u16, Value), CloudError>;
}
pub(crate) fn challenge(verifier: &str) -> String;
pub(crate) fn authorize_url(base: &str, p: Provider, redirect: &str, challenge: &str) -> String;
pub(crate) fn exchange(h: &dyn Http, code: &str, verifier: &str) -> Result<Tokens, CloudError>;
pub(crate) fn refresh(h: &dyn Http, token: &str) -> Result<Tokens, CloudError>;
```

- [ ] Escrever os testes, com um `Http` falso:
  - `challenge_matches_rfc7636`: `challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk") == "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"`
  - `authorize_url_encodes_redirect`: contém `provider=discord`, `code_challenge_method=s256`, `redirect_to=http%3A%2F%2F127.0.0.1%3A5123%2Fcallback`
  - `exchange_posts_code_and_verifier`: path `/auth/v1/token?grant_type=pkce`, corpo `{"auth_code":"c","code_verifier":"v"}`
  - `refresh_400_is_rejected` e `refresh_503_is_offline`
- [ ] `cargo test -p cantinho-cloud` → falha por símbolos inexistentes.
- [ ] Implementar; `Http` real com ureq 3 + rustls, timeout de 15 s; status 400/401/403 → `Rejected`, 5xx e erro de transporte → `Offline`.
- [ ] `cargo test -p cantinho-cloud` → passa.
- [ ] Commit `feat(cantinho): PKCE e cliente do Supabase Auth`

### Tarefa 2: Sessão

**Files:** Create `crates/cantinho-cloud/src/{store.rs,accounts.rs}`.

**Interfaces — Consumes:** tarefa 1. **Produces:**
```rust
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, CloudError>;
    fn set(&self, key: &str, value: Option<&str>) -> Result<(), CloudError>;
}
pub struct FileSecrets;   // Android: FileSecrets::new(dir: PathBuf), pasta privada do app
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AccountState { Unavailable, SignedOut, Waiting, SignedIn { profile: Profile } }
impl Accounts {
    pub fn open(secrets: Box<dyn SecretStore>) -> Accounts;          // lê option_env!
    pub fn state(&self) -> AccountState;
    pub fn begin(&self, p: Provider, redirect: &str) -> Result<String, CloudError>; // URL a abrir
    pub fn finish(&self, callback_url: &str) -> Result<(), CloudError>;
    pub fn cancel(&self);
    pub fn resume(&self) -> Result<(), CloudError>;   // renova ao abrir o app
    pub fn sign_out(&self) -> Result<(), CloudError>;
    pub fn delete_account(&self) -> Result<(), CloudError>; // POST /functions/v1/delete-account
}
```
O redirect passado a `begin` leva `?nonce=<aleatório>`; `finish` só aceita o mesmo nonce. Verificador, nonce e horário ficam no `SecretStore` até `finish`, `cancel` ou 5 min. O perfil fica guardado junto do refresh token, para abrir logado sem internet.

- [ ] Testes com `Http` e `SecretStore` falsos:
  - `finish_signs_in_and_persists`: depois de reabrir `Accounts` com o mesmo store, `state()` é `SignedIn`
  - `finish_after_restart_works`: `begin`, descartar o `Accounts`, abrir outro, `finish` → `Ok`
  - `finish_with_other_nonce_is_rejected` e `finish_twice_is_rejected`: `Err(Rejected)`, estado inalterado
  - `cancel_returns_to_signed_out` e `waiting_expires_after_5_min` (relógio injetado)
  - `provider_error_in_callback_is_cancelled`: `?error=access_denied` → `Err(Cancelled)`, `SignedOut`
  - `resume_offline_stays_signed_in` e `resume_rejected_signs_out`
  - `errors_do_not_contain_tokens`: `format!("{err:?}")` e o JSON do erro não contêm o refresh token
- [ ] Rodar → falham. Implementar. Rodar → passam.
- [ ] Commit `feat(cantinho): sessão da conta com retorno verificado`

### Tarefa 3: Perfil e exclusão no Supabase

**Files:** Create `cantinho/supabase/migrations/0001_profiles.sql`, `cantinho/supabase/functions/delete-account/index.ts`, `crates/cantinho-cloud/tests/live.rs`.

**Interfaces — Produces:** tabela `public.profiles(id uuid pk references auth.users on delete cascade, name text not null check (char_length(name) between 1 and 80), avatar_url text)`, criada por trigger em `auth.users` a partir de `full_name`/`name`/`avatar_url` dos metadados, com `'Aventureiro'` se faltar nome. RLS: `select` e `update` só com `auth.uid() = id`. A função `delete-account` valida o JWT do chamador e apaga **só esse usuário** com a chave de serviço do ambiente dela.

- [ ] Escrever `live.rs` (`#[ignore]`, lê URL, chave e dois access tokens de teste do ambiente): `anon_reads_nothing`, `user_reads_only_self`, `user_cannot_update_other`, `delete_without_jwt_is_401`.
- [ ] Escrever a migração e a função.
- [ ] Aplicar no projeto `cantinho` (SQL Editor e Edge Functions do painel, ou CLI se já houver; não instalar nada sem pedir).
- [ ] `cargo test -p cantinho-cloud --test live -- --ignored` → 4 passam. Se não houver duas contas de teste, registrar no PR quais ficaram sem rodar.
- [ ] Commit `feat(cantinho): perfis com RLS e exclusão de conta`

### Tarefa 4: PC, comandos e retorno do navegador

**Files:** Create `apps/desktop/src-tauri/src/account.rs`; Modify `apps/desktop/src-tauri/{Cargo.toml,src/main.rs}`.

**Interfaces — Consumes:** `Accounts`. **Produces:** comandos Tauri `account_state() -> AccountState`, `sign_in(provider)`, `cancel_sign_in()`, `sign_out()`, `delete_account()`; evento `account-changed`. `SecretStore` do PC sobre `keyring` (Credential Manager), serviço `app.yoru.cantinho`. `sign_in` abre um `TcpListener` em `127.0.0.1:0` só enquanto espera, chama `begin` com `http://127.0.0.1:<porta>/callback` e abre o navegador com `tauri-plugin-opener`. Todos os comandos que tocam rede são `async` e não seguram o mutex do `App`.

- [ ] Testes em `account.rs`: `listener_returns_callback_target` (GET `/callback?code=x` → devolve o alvo e responde 200 com "Pode voltar ao Cantinho."), `listener_ignores_other_paths` (GET `/favicon.ico` → 404 e continua esperando), `listener_stops_on_cancel`.
- [ ] Rodar → falham. Implementar. `cargo test` em `src-tauri` → passa.
- [ ] Commit `feat(cantinho): login pelo navegador no PC`

### Tarefa 5: PC, telas

**Files:** Create `apps/desktop/src/account/{api.ts,SignIn.tsx,AccountMenu.tsx}`, `apps/desktop/src/account/SignIn.test.tsx`; Modify `src/App.tsx`, `src/home/Welcome.tsx`, `src/home/Home.tsx`, `src/core/errors.ts`.

**Interfaces — Consumes:** comandos da tarefa 4. **Produces:** `useAccount(): { account: AccountState; signIn; cancel; signOut; remove }`.

Comportamento:
- Boas-vindas: "Entrar com Google", "Entrar com Discord", "Usar sem conta" (leva ao campo de nome de hoje). `unavailable` mostra só o campo de nome.
- `waiting`: "Termine o login no navegador" + "Cancelar".
- Logado e sem nome local: o campo de nome vem preenchido com `profile.name`.
- Início: menu da conta no cabeçalho com nome, avatar (inicial se não carregar), "Sair" e "Excluir conta" em vermelho, com confirmação "Sua conta será apagada. As campanhas deste aparelho continuam aqui."
- Avatar remoto exige `img-src https://cdn.discordapp.com https://lh3.googleusercontent.com` no CSP de `tauri.conf.json`.

- [ ] Testes Vitest, no padrão dos `*.test.ts` existentes (lógica pura, sem DOM): função `welcomeStep(account, name)` → `"choose" | "waiting" | "name" | "done"` para os quatro estados de conta, com e sem nome.
- [ ] Rodar → falham. Implementar. `npm test` e `npm run build` → passam.
- [ ] Conferir na janela real os cinco estados acima.
- [ ] Commit `feat(cantinho): tela de login e menu da conta no PC`

### Tarefa 6: Android, ponte e link de retorno

**Files:** Create `crates/cantinho-android/src/account.rs`, `apps/android/app/src/main/kotlin/app/cantinho/Account.kt`, teste `apps/android/app/src/test/kotlin/app/cantinho/AccountTest.kt`; Modify `crates/cantinho-android/{Cargo.toml,src/jni_glue.rs}`, `Core.kt`, `MainActivity.kt`, `AndroidManifest.xml`, `app/build.gradle.kts`.

**Interfaces — Consumes:** `Accounts`, `FileSecrets`. **Produces:** na ponte, com o envelope `{"ok"}`/`{"err"}` de sempre: `accountOpen(dir)`, `accountState()`, `accountBegin(provider)` (devolve a URL; redirect fixo `app.cantinho://auth`), `accountFinish(url)`, `accountCancel()`, `accountResume()`, `accountSignOut()`, `accountDelete()`. Em Kotlin, `sealed interface AccountState` + `fun parseAccount(json: String): AccountState`.

`MainActivity` vira `singleTask` e entrega `intent.data` de `onCreate` e `onNewIntent` a `accountFinish`. O navegador abre com `Intent.ACTION_VIEW`. Chamadas de rede em `Dispatchers.IO`, fora do lock de `APP`.

- [ ] Testes: em Rust `finish_without_begin_is_rejected`; em Kotlin `parseAccount` para os quatro estados.
- [ ] Rodar → falham. Implementar. `cargo test -p cantinho-android` e `gradlew testDebugUnitTest assembleDebug` → passam.
- [ ] Commit `feat(cantinho): conta na ponte do Android`

### Tarefa 7: Android, telas

**Files:** Create `AccountScreen.kt`; Modify `HomeScreen.kt`, `MainActivity.kt`, `Errors.kt`, `FlowTest`.

**Interfaces — Consumes:** tarefa 6. Mesmos textos e estados da tarefa 5; a conta entra no menu `⋮` do início que já existe; botões com os componentes de `Controls.kt`.

- [ ] Ajustar o `FlowTest` para passar por "Usar sem conta" quando a tela de escolha aparecer.
- [ ] Implementar. `gradlew testDebugUnitTest connectedDebugAndroidTest` no AVD `cantinho-teste` → passa.
- [ ] Commit `feat(cantinho): tela de login e conta no Android`

### Tarefa 8: Prova de ponta a ponta

- [ ] PC com credenciais reais: entrar com Google, fechar e abrir (continua logado), sair, entrar com Discord, excluir uma conta de teste (campanhas locais continuam).
- [ ] Android no emulador: o mesmo, e uma vez com o app morto durante o navegador. O login com a conta real é digitado pelo responsável.
- [ ] Sem internet, nos dois: o app abre e "Usar sem conta" funciona.
- [ ] PR contra a `main`, listando o que foi e o que não foi conferido.
