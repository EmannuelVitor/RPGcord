# Cantinho do RPG: tela do PC, entrega 1 (Entrar). Plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** um app de PC em que a pessoa diz o nome, cria ou entra numa campanha, abre a mesa na rede, cuida dos participantes e faz ou restaura a cópia de segurança.

**Architecture:** crate `cantinho-app` (sem Tauri) guarda o estado do aplicativo sobre `cantinho-host` e `cantinho-lan`. A janela Tauri só repassa comandos e emite o evento `changed`; a tela React pede o estado inteiro e desenha.

**Tech Stack:** Rust 2021, Tauri 2 + `tauri-plugin-dialog`, React 19, TypeScript, Vite, Tailwind 4, Vitest, `npm`.

**Spec:** `docs/superpowers/specs/2026-12-05-cantinho-tela-pc-design.md`

## Global Constraints

- A tela só fala com o Rust; chaves e arquivos não passam por ela. Diálogos de arquivo são abertos pelo Rust.
- Nenhuma regra do jogo em TypeScript. Erros chegam como código estável e são traduzidos em um só arquivo.
- Cores e fontes copiadas de `D:\Yoru Dev\Yoru\src\renderer\src\theme.css` para um arquivo de tema; **nada no repositório do Yoru é alterado**.
- Interface só em português; sem tema claro, instalador ou atualização automática.
- Uma conexão por vez. Dados em pasta própria (identificador `app.yoru.cantinho`), separada da bancada.
- Código simples, sem redundância nem excesso de engenharia, commits divididos.
- Rust sem runtime assíncrono próprio e sem código C no workspace do núcleo; `#![forbid(unsafe_code)]`.
- Cada tarefa termina com `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` e `cargo test` em `cantinho/`; as de tela também com `npm run build` e `npm test` em `cantinho/apps/desktop`.
- Commits com o autor dos commits anteriores, sem gravar configuração. Sem push sem pedido.

## Review Focus

1. `config.json` estragado: o app recusa abrir com `storage` e não sobrescreve o arquivo (Tarefa 2).
2. Nome vazio ou só de espaços: `invalid`, e nada é criado (Tarefa 2).
3. Restaurar sobre campanha existente sem confirmar, ou um arquivo qualquer: `exists` ou `invalid`, nada muda (Tarefa 2).
4. Porta guardada ocupada: `busy`, sem trocar a porta calado (Tarefa 3).
5. Sair de uma mesa sem conexão: apaga deste PC sem travar a janela (Tarefa 3).

## Mapa de arquivos

```
cantinho/crates/cantinho-lan/src/{lib,master,player}.rs      aviso de mudança, endereço local
cantinho/crates/cantinho-app/src/{lib,config,net,state,error}.rs
cantinho/crates/cantinho-app/tests/{offline,network}.rs
cantinho/apps/desktop/src-tauri/                             janela (workspace próprio)
cantinho/apps/desktop/src/{main,App}.tsx, theme.css
cantinho/apps/desktop/src/core/{types,api,errors}.ts         única ponte com o Rust
cantinho/apps/desktop/src/ui/                                botão, campo, diálogo
cantinho/apps/desktop/src/home/{Welcome,Home}.tsx
cantinho/apps/desktop/src/table/{Table,TablePanel,NetworkSection}.tsx
```

---

### Task 1: A rede avisa quando muda

**Files:** Modify `cantinho-lan/src/{lib,master,player}.rs`, `cantinho-lan/tests/common/mod.rs`, `cantinho-lan/tests/session.rs`, `cantinho-lab/src/net.rs`.

**Interfaces — Produces:**
- `pub type Notify = Arc<dyn Fn() + Send + Sync>;` e `pub fn silent() -> Notify`.
- `Master::open_with(host, me, campaign, name, bind, limits, notify: Notify)`; `Player::join_with(host, me, name, code, limits, notify: Notify)`; `open` e `join` usam `silent()`.
- `pub fn local_address() -> Ipv4Addr` (movida de `cantinho-lab::net`, que passa a usar esta).

O aviso é chamado sem nenhuma trava na mão, depois de: pedido de entrada, aceitação, recusa, expiração, saída de uma conexão, mensagem do motor recebida e mudança de `Status`.

- [ ] **Step 1: Testes que falham** em `tests/session.rs`: `the_screen_is_told_when_the_table_changes` — com um contador no `Notify` do mestre e outro no do jogador, cada um sobe depois de (a) o pedido de entrada, (b) a aceitação, (c) uma rolagem do outro lado, (d) a saída do outro; e `a_notice_may_read_the_host` — um `Notify` que faz `host.lock()` não trava a sessão (rolagem chega dentro de `until`).
- [ ] **Step 2:** `cargo test -p cantinho-lan --test session` falha por não compilar.
- [ ] **Step 3:** implementar conforme as interfaces.
- [ ] **Step 4:** verificação completa de `cantinho/`.
- [ ] **Step 5:** commit `feat(cantinho): a rede avisa quando a mesa muda`.

### Task 2: `cantinho-app`, parte sem rede

**Files:** Create `cantinho-app/{Cargo.toml,src/{lib,config,state,error}.rs,tests/offline.rs}`; Modify `cantinho/Cargo.toml`.

**Interfaces — Consumes:** `Host`, `FileStore`, `Identity::load_or_create`, `cantinho_core::backup::Backup`. **Produces:**

```rust
pub struct App { /* pasta, identidade, Host compartilhado, config, rede, aviso */ }
impl App {
    pub fn open(dir: PathBuf, notify: Notify) -> Result<App, Error>;
    pub fn state(&mut self, selected: Option<Id>) -> Result<AppState, Error>;
    pub fn set_name(&mut self, name: &str) -> Result<(), Error>;          // 1 a 80 caracteres após limpar
    pub fn create_campaign(&mut self, name: &str, description: &str) -> Result<Id, Error>;
    pub fn execute(&mut self, campaign: Id, command: serde_json::Value) -> Result<(), Error>;
    pub fn delete(&mut self, campaign: Id) -> Result<(), Error>;          // só o mestre; jogador: forbidden
    pub fn backup(&self, campaign: Id) -> Result<Vec<u8>, Error>;
    pub fn restore(&mut self, bytes: &[u8], replace: bool) -> Result<Id, Error>;
}
#[derive(Serialize)] pub struct AppState {
    pub me: PlayerId, pub name: Option<String>,
    pub campaigns: Vec<CampaignItem>,                 // Summary achatado + `has_code: bool`
    pub snapshot: Option<cantinho_host::Snapshot>,    // da campanha `selected`
    pub net: Option<NetState>,                        // Tarefa 3; aqui sempre None
}
pub enum Error { Engine(ErrorCode), Lan(LanError), Exists }  // Serialize como a string do código; Exists = "exists"
```

`config.json` na pasta: `{ "name": string|null, "codes": {campanha: código}, "ports": {campanha: porta} }`, gravado por arquivo temporário e renomeação. A identidade fica na mesma pasta; os dados em `dados/`. `delete` também tira código e porta.

- [ ] **Step 1: Testes que falham** em `tests/offline.rs`:
  - `a_new_device_has_no_name_and_remembers_it`: `name == None`; após `set_name("  Lia ")` e reabrir, `Some("Lia")`, mesmo `me`.
  - `blank_names_are_refused`: `set_name("   ")` e `create_campaign` sem nome definido dão `Error::Engine(ErrorCode::Invalid)`; `campaigns` vazio.
  - `campaigns_are_created_renamed_and_deleted`: criar, `execute` com `{"type":"rename_campaign","name":"Torre","description":""}`, conferir no `snapshot`, `delete`, lista vazia após reabrir.
  - `an_unknown_command_is_invalid`: `execute(id, json!({"type":"nada"}))`.
  - `backup_restores_only_with_consent`: `restore(&copia, false)` → `Error::Exists` e a campanha intacta; com `true` volta; após `delete`, `false` basta; `restore(b"lixo", true)` → `invalid`.
  - `a_damaged_config_is_not_overwritten`: gravar `config.json` com `{`; `App::open` → `Error::Engine(ErrorCode::Storage)`; bytes iguais.
- [ ] **Step 2:** `cargo test -p cantinho-app` falha.
- [ ] **Step 3:** implementar conforme as interfaces.
- [ ] **Step 4:** verificação completa.
- [ ] **Step 5:** commit `feat(cantinho): estado do aplicativo sem rede`.

### Task 3: `cantinho-app`, a mesa na rede

**Files:** Create `cantinho-app/src/net.rs`, `tests/network.rs`; Modify `src/{lib,state}.rs`.

**Interfaces — Consumes:** Tarefas 1 e 2. **Produces** (métodos de `App`):

```rust
pub fn open_network(&mut self, campaign: Id, advertise: Ipv4Addr) -> Result<(), Error>; // loopback escuta só nele
pub fn join(&mut self, code: &str) -> Result<(), Error>;
pub fn reconnect(&mut self, campaign: Id) -> Result<(), Error>;   // sem código guardado: not_found
pub fn disconnect(&mut self);
pub fn accept(&mut self, id: PlayerId) -> Result<(), Error>;
pub fn reject(&mut self, id: PlayerId) -> Result<(), Error>;
pub fn leave(&mut self, campaign: Id) -> Result<(), Error>;       // só jogador
#[derive(Serialize)] #[serde(tag = "role", rename_all = "snake_case")]
pub enum NetState {
    Master { campaign: Id, code: String, waiting: Vec<Waiting>, connected: Vec<PlayerId> },
    Player { campaign: Option<Id>, status: Status, number: String },
}
```

- Abrir outra conexão fecha a atual antes. `create`, `execute`, `delete` e `restore` chamam `flush`; `delete` e `restore` da campanha ligada fecham a rede primeiro.
- `state()` guarda o código em `config.codes` quando o jogador está `Online { campaign }`.
- `leave`: se `Online` nessa campanha, executa `Command::Leave`, `flush` e espera até 3 s a visão sumir; depois `forget_campaign` em qualquer caso e tira o código.

- [ ] **Step 1: Testes que falham** em `tests/network.rs`, com duas pastas e `127.0.0.1`:
  - `a_player_joins_is_accepted_and_comes_back`: `join` → `waiting` no mestre com o mesmo `number`; `accept`; jogador `Online` e `has_code`; reabrir os dois, `open_network` dá o mesmo código, `reconnect` entra sem pedido.
  - `a_busy_saved_port_is_reported`: ocupar a porta com `TcpListener`; `open_network` → `Error::Lan(LanError::Busy)`; `config.json` igual.
  - `reconnect_without_a_code_is_not_found`.
  - `leaving_online_tells_the_master`: depois de `leave`, o jogador some de `members` no mestre.
  - `leaving_offline_forgets_without_hanging`: mestre fechado; `leave` retorna em menos de 1 s e a campanha some.
  - `only_the_owner_opens_and_only_a_player_leaves`: `open_network` pelo jogador → erro; `leave` pelo mestre → `forbidden`.
- [ ] **Step 2:** `cargo test -p cantinho-app --test network` falha.
- [ ] **Step 3:** implementar conforme as interfaces.
- [ ] **Step 4:** verificação completa.
- [ ] **Step 5:** commit `feat(cantinho): aplicativo abre e entra em mesas pela rede`.

### Task 4: Janela, nome e início

**Files:** Create `apps/desktop/{package.json,package-lock.json,tsconfig.json,vite.config.ts,index.html,.gitignore}`, `src-tauri/{Cargo.toml,Cargo.lock,build.rs,tauri.conf.json,capabilities/default.json,icons/,src/main.rs}`, `src/{main.tsx,App.tsx,theme.css}`, `src/core/{types.ts,api.ts,errors.ts,errors.test.ts}`, `src/ui/`, `src/home/{Welcome,Home}.tsx`.

**Interfaces — Consumes:** `App`. **Produces:**
- Comandos Tauri com os nomes dos métodos de `App`; `open_network` usa `local_address()`. Mais `export_backup(campaign)` (diálogo de salvar; cancelar não é erro), `pick_backup() -> "restored" | "exists" | "cancelled"` e `confirm_restore()` (usa o arquivo escolhido por último).
- Evento `changed`, emitido pelo `Notify`.
- `core/api.ts`: `useApp(selected): { state?: AppState, error?: string, run(action: () => Promise<unknown>): Promise<boolean> }`, que refaz `state` após cada ação e a cada `changed`.
- `core/errors.ts`: `message(code: string): string` para `not_member, forbidden, not_found, invalid, full, protocol, storage, io, busy, handshake, wrong_master, rejected, exists`; outro texto → "Algo deu errado.".

Tela: `Welcome` quando `name` é nulo; `Home` como no desenho (nova campanha, entrar com código, restaurar, abrir, cópia, apagar/sair com confirmação, trocar nome), com o aviso de que **a cópia não leva as imagens**. CSP igual à da bancada, mais `font-src 'self'`. Fontes por pacotes `@fontsource-variable/*`.

- [ ] **Step 1: Teste que falha** `errors.test.ts`: cada código da lista tem texto próprio diferente de "Algo deu errado."; `message("xyz")` é "Algo deu errado.".
- [ ] **Step 2:** `npm install` e `npm test` falha.
- [ ] **Step 3:** implementar janela e telas.
- [ ] **Step 4:** `npm run build`, `npm test`, `cargo build --manifest-path cantinho/apps/desktop/src-tauri/Cargo.toml`.
- [ ] **Step 5: Janela real** (WebView2 com porta de depuração): nome → criar → fechar e reabrir mantém; apagar pede confirmação; sem erros no console; conferir a aparência por captura.
- [ ] **Step 6:** commit `feat(cantinho): app de PC com nome e campanhas`.

### Task 5: Mesa, rede e participantes

**Files:** Create `src/table/{Table,TablePanel,NetworkSection}.tsx`, `apps/desktop/README.md`; Modify `src/App.tsx`, `src/home/Home.tsx`, `cantinho/README.md`.

**Interfaces — Consumes:** Tarefa 4.

- `Table`: barra à esquerda (voltar, Mesa; as outras abas aparecem desabilitadas), centro vazio com o lugar do mapa, painel à direita que abre, fecha e alarga.
- `TablePanel`: renomear campanha (mestre), participantes, remover com confirmação (mestre).
- `NetworkSection`: mestre — abrir/fechar na rede, código com copiar, pedidos com número, aceitar e recusar, quem está conectado; selo na barra quando há pedido. Jogador — estado em palavras, número enquanto aguarda, aviso de fila quando sem conexão (`snapshot.pending` não vazio), campo para código novo.
- Entrar com código: tela de espera com o número e **Cancelar**; ao ficar `online`, vai para a mesa. **Abrir** numa campanha de jogador com código guardado chama `reconnect`.

- [ ] **Step 1:** implementar as telas.
- [ ] **Step 2:** `npm run build`, `npm test`, `cargo build` da janela, verificação completa de `cantinho/`.
- [ ] **Step 3: Duas janelas reais** (pastas de dados separadas por `CANTINHO_DADOS`, lida só em compilação de depuração): criar e abrir na rede → entrar → números iguais → aceitar → o jogador vê a mesa → renomear chega ao jogador sem recarregar → fechar o mestre mostra "sem conexão" → reabrir volta → remover avisa o jogador; sem erros no console.
- [ ] **Step 4:** README do app com o comando para abrir.
- [ ] **Step 5:** commit `feat(cantinho): mesa com rede e participantes`.
