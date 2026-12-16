# Cantinho: campanhas na nuvem (entrega 2) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** o mestre envia uma campanha para a conta dele e a abre em outro PC ou no celular, com fichas, mapa e imagens.

**Architecture:** o que sobe é a cópia de segurança que o núcleo já sabe gerar (`Authority::backup`), numa linha do Postgres com número de versão, e as imagens por hash num bucket privado. Ao baixar, o núcleo troca a chave do mestre pela do aparelho novo. `cantinho-cloud` fala com o Supabase; `cantinho-app` decide quando enviar e baixar; PC e Android só mostram.

**Tech Stack:** Rust (workspace `cantinho/`), ureq, Supabase (PostgREST, Storage, RLS), Tauri 2 + React 19, Compose.

**Spec:** `docs/superpowers/specs/2026-12-16-cantinho-contas-e-nuvem-design.md` (entrega 2 da seção 6)

## Global Constraints

- Branch `cantinho/nuvem`, a partir do `main`. Commits separados por tarefa.
- Código simples, sem redundância nem over-engineering. Nenhuma regra do jogo em SQL, TypeScript ou Kotlin.
- Nada sobe sozinho: só campanhas em que a pessoa clicou **Enviar para minha conta**.
- Nenhuma campanha é perdida ou sobrescrita em silêncio.
- Nenhuma chave de serviço no app. Tokens não chegam ao React nem ao Compose.
- Toda tabela e todo bucket com RLS.
- Antes de qualquer `db push` ou `functions deploy`: dizer ao responsável o que muda e esperar o OK. Nunca `supabase config push`. Nunca ler nem pedir segredos.
- Textos da tela em português.

## Fora desta entrega

- Campanhas em que a pessoa é **jogadora** em outro aparelho: dependem de convite e visão por jogador (entrega 3).
- Jogadores de uma campanha baixada reconectam pela rede local com um código novo.
- Edição simultânea com junção automática: em conflito a pessoa escolhe.

## Review Focus

1. O app fecha ou a rede cai no meio do envio: a nuvem continua com a versão anterior inteira, e o envio se repete depois. (Task 4)
2. O envio chegou ao servidor mas a resposta se perdeu: na volta, o app reconhece o próprio envio e não mostra conflito falso. (Task 4)
3. Outra conta entra no mesmo aparelho: as campanhas enviadas pela conta anterior não sobem para a nova. (Task 4)
4. A campanha foi apagada da nuvem por outro aparelho: a local continua intacta e não é reenviada sozinha. (Task 4)
5. Uma imagem falha ao baixar: a campanha abre sem ela e o app tenta de novo depois. (Task 4)

---

### Task 1: o núcleo troca o dono de uma cópia

**Files:**
- Modify: `cantinho/crates/cantinho-core/src/authority.rs`
- Test: `cantinho/crates/cantinho-core/tests/backup_owner.rs`

**Interfaces:**
- Produces:
  - `Backup::read_as(bytes: &[u8], me: PlayerId) -> Result<Backup, ErrorCode>`: como `read`, mas aceita uma cópia de outro `gm` e devolve com todas as ocorrências do `gm` antigo trocadas por `me` (membros, dono e controladores de fichas e peças, autores e destinatários de notas, `note_seq`, rolagens, iniciativa).
  - `Backup::as_copy(self, id: Id, name: &str) -> Backup`: a mesma cópia como outra campanha.
- `Backup::read` continua recusando cópia de outro mestre (arquivo aberto pela pessoa).

- [ ] **Step 1: testes que falham.** `read_as_moves_every_reference` (campanha com ficha, peça, rolagem, iniciativa e nota do mestre; asserta que o JSON do resultado não contém o hex de `old` e que `gm == new`), `read_as_keeps_other_players`, `read_as_refuses_when_new_owner_is_already_a_player` (`Err(Invalid)`), `read_as_same_owner_equals_read`, `as_copy_changes_only_id_and_name`, `read_still_refuses_other_gm` (`Err(Forbidden)`).
- [ ] **Step 2:** `cargo test -p cantinho-core --test backup_owner` → FAIL, funções não existem.
- [ ] **Step 3:** implementar, com a troca tipada campo a campo (sem substituir texto no JSON).
- [ ] **Step 4:** `cargo test -p cantinho-core` → PASS.
- [ ] **Step 5:** commit `feat(cantinho): cópia de campanha pode trocar de aparelho`.

### Task 2: tabela, bucket e regras no Supabase

**Files:**
- Create: `cantinho/supabase/migrations/0002_campaigns.sql`
- Modify: `cantinho/supabase/functions/delete-account/index.ts`
- Modify: `cantinho/crates/cantinho-cloud/tests/live.rs`

**Interfaces:**
- Produces:
  - `public.campaigns(owner uuid default auth.uid() references auth.users on delete cascade, id text, name text, version bigint, body text, digest text, updated_at timestamptz default now(), primary key (owner, id))`; `name` 1–80 caracteres, `body` até 8 MB, `digest` = SHA-256 hex do `body`; no máximo 100 linhas por dono (trigger).
  - Bucket privado `images`, objetos em `<uid>/<sha256>`, só `image/webp`, até 3 MB.
  - RLS: `select`, `insert`, `update`, `delete` só com `owner = auth.uid()`; no Storage, só com o primeiro segmento do caminho igual a `auth.uid()`.
- `delete-account` apaga os objetos de `images/<uid>/` antes de apagar o usuário, e não apaga o usuário se isso falhar.

- [ ] **Step 1:** testes `#[ignore]` em `live.rs` com `CANTINHO_TOKEN_A/B`: A lê a própria linha; B não lê, não altera e não apaga a de A; B não insere com `owner` de A; anônimo recebe 401; B não baixa nem grava em `images/<uid de A>/…`.
- [ ] **Step 2:** escrever a migração e a mudança na função.
- [ ] **Step 3:** **parar e pedir o OK** para `supabase db push` e `functions deploy delete-account --no-verify-jwt`.
- [ ] **Step 4:** conferir sem login: `GET /rest/v1/campaigns` → 401. Rodar os testes live se houver dois tokens; se não houver, anotar no PR como não verificado.
- [ ] **Step 5:** commit `feat(cantinho): tabela de campanhas e bucket de imagens`.

### Task 3: cliente da nuvem

**Files:**
- Create: `cantinho/crates/cantinho-cloud/src/campaigns.rs`
- Modify: `cantinho/crates/cantinho-cloud/src/{api.rs,accounts.rs,lib.rs}`

**Interfaces:**
- Produces:
  - `Accounts::access(&self) -> Result<Access, CloudError>`, com `Access { user: String, token: String }`; guarda o access token em memória e só renova quando faltam menos de 60 s.
  - `trait Remote: Send + Sync` com:
    - `list(&self) -> Result<Vec<Head>, CloudError>`
    - `fetch(&self, id: &str) -> Result<Option<Stored>, CloudError>`
    - `put(&self, id: &str, name: &str, body: &str, base: Option<u64>) -> Result<Put, CloudError>`
    - `delete(&self, id: &str) -> Result<(), CloudError>`
    - `has_image / put_image / get_image(&self, hash: &str, ...)`
  - `Head { id, name, version: u64, digest: String }`, `Stored { head: Head, body: String }`, `enum Put { Saved(u64), Stale }`.
  - `put` com `base: None` insere a versão 1; com `Some(v)` atualiza filtrando `version=eq.v` para `v + 1`. Zero linhas ou chave duplicada → `Stale`.
- `Http` ganha método, cabeçalhos e corpo em bytes; um só ponto de envio.

- [ ] **Step 1:** testes com `Http` falso: `put_new_inserts_version_one`, `put_filters_by_base_version`, `put_zero_rows_is_stale`, `duplicate_is_stale`, `offline_is_offline`, `access_reuses_token_until_near_expiry`, `get_image_rejects_wrong_hash`.
- [ ] **Step 2:** `cargo test -p cantinho-cloud` → FAIL.
- [ ] **Step 3:** implementar.
- [ ] **Step 4:** `cargo test -p cantinho-cloud` → PASS.
- [ ] **Step 5:** commit `feat(cantinho): cliente de campanhas na nuvem`.

### Task 4: sincronização

**Files:**
- Create: `cantinho/crates/cantinho-app/src/sync.rs`, `cantinho/crates/cantinho-app/tests/cloud.rs`
- Modify: `cantinho/crates/cantinho-app/src/{lib.rs,config.rs,state.rs,error.rs}`, `cantinho/crates/cantinho-host/src/lib.rs`

**Interfaces:**
- Consumes: `Backup::read_as`, `Backup::as_copy`, `Remote`.
- Produces:
  - `config::Data.cloud: BTreeMap<Id, Link>`, `Link { user: String, version: u64, digest: String }`.
  - `Host::images_of(&self, campaign: Id) -> BTreeSet<String>`: todas as imagens que o estado do mestre usa, inclusive as ocultas.
  - `App::send_to_cloud(campaign)`, `App::download(campaign)`, `App::resolve(campaign, keep: Keep)` com `enum Keep { Mine, Cloud }`, `App::sync()`.
  - `CampaignItem.cloud: CloudState` = `Local | Synced | Pending | Conflict | RemoteOnly | Gone`; campanhas só na nuvem entram na lista como `RemoteOnly`.
- Regras de `sync()`, por campanha vinculada à conta logada:

| local mudou | versão na nuvem | ação |
|---|---|---|
| não | igual | nada |
| sim | igual | envia imagens que faltam, depois o estado |
| não | maior | baixa |
| sim | maior, `digest` igual ao local | adota a versão (era o nosso envio) |
| sim | maior, `digest` diferente | `Conflict`, não toca em nada |
| qualquer | linha sumiu | `Gone`, não reenvia |

- `resolve` sempre guarda o lado perdedor como outra campanha, `"<nome> (cópia)"`, antes de trocar.
- A rede roda fora do `Mutex` do `App`; uma campanha que mudou durante o download vira `Conflict` em vez de ser substituída.

- [ ] **Step 1:** em `tests/cloud.rs`, dois `App` em pastas diferentes e um `Remote` em memória: `nothing_uploads_until_asked`, `second_device_downloads_with_sheets_and_images`, `edit_on_one_reaches_the_other`, `both_edited_is_conflict`, `keep_mine_saves_cloud_side_as_copy`, `keep_cloud_saves_local_side_as_copy`, `lost_response_is_not_a_conflict`, `failed_image_upload_does_not_publish_state`, `failed_image_download_retries_later`, `other_account_does_not_upload`, `deleted_remotely_stays_local`.
- [ ] **Step 2:** `cargo test -p cantinho-app --test cloud` → FAIL.
- [ ] **Step 3:** implementar.
- [ ] **Step 4:** `cargo test -p cantinho-app -p cantinho-host` → PASS.
- [ ] **Step 5:** commit `feat(cantinho): sincronização das campanhas do mestre`.

### Task 5: a tela no PC

**Files:**
- Create: `cantinho/apps/desktop/src/home/cloud.ts`, `cloud.test.ts`, `Conflict.tsx`
- Modify: `cantinho/apps/desktop/src/home/*`, `src/core/*`, `src-tauri/src/{main.rs,account.rs}`

**Interfaces:**
- Consumes: os métodos de `App` e `CloudState` da Task 4.
- Produces: comandos `send_to_cloud`, `download`, `resolve`, `delete_from_cloud`; uma thread chama `sync` ao entrar, ao abrir o app e a cada 15 s enquanto logado, e avisa a tela pelo evento de mudança que já existe.
- `cloud.ts`: `badge(state: CloudState) -> { label: string; action: string | null }`:

| estado | etiqueta | ação |
|---|---|---|
| `local` | Só neste aparelho | Enviar para minha conta |
| `synced` | Na nuvem | — |
| `pending` | Enviando… | — |
| `conflict` | Mudou em dois aparelhos | Escolher |
| `remote_only` | Na sua conta | Baixar |
| `gone` | Apagada da nuvem | Enviar de novo |

- Apagar uma campanha enviada pergunta: **Só deste aparelho** ou **Deste aparelho e da nuvem**. Sem conta, nada disso aparece.

- [ ] **Step 1:** `cloud.test.ts` com uma asserção por linha da tabela.
- [ ] **Step 2:** `npm test` → FAIL.
- [ ] **Step 3:** implementar etiqueta e ação no cartão da campanha, o diálogo de conflito e o de apagar.
- [ ] **Step 4:** `npm test`, `npm run build`, `cargo test` em `src-tauri` → PASS.
- [ ] **Step 5:** commit `feat(cantinho): campanhas na nuvem no PC`.

### Task 6: prova no PC, com o Supabase de verdade

Dois aparelhos no mesmo PC: a build de debug aceita `CANTINHO_DADOS=<pasta>` (`main.rs:214`), então a segunda janela usa uma pasta nova no scratchpad. O login é feito pelo responsável.

- [ ] Criar campanha com ficha e mapa com imagem na janela A, enviar, baixar na B: tudo aparece.
- [ ] Editar em B: chega em A.
- [ ] Editar nas duas com uma fechada: aparece a escolha, e o lado perdedor vira "(cópia)".
- [ ] Apagar da nuvem em B: em A a campanha continua.
- [ ] Capturas de tela para o responsável; push.

### Task 7: Android (por último)

**Files:**
- Modify: `cantinho/crates/cantinho-android/src/{lib.rs,jni_glue.rs,account.rs}`, `cantinho/apps/android/**/{Core.kt,HomeScreen.kt,Errors.kt}`
- Test: `cantinho/apps/android/**/CloudTest.kt`

**Interfaces:**
- Consumes: `App` da Task 4; a mesma tabela de etiquetas e ações da Task 5.
- Produces: uma função JNI `cloud(action, campaign, arg)` no formato de `account(action, arg)`; `sync` roda em `onResume` e a cada 15 s com o app na frente.

- [ ] **Step 1:** `CloudTest.kt` com uma asserção por estado. Rodar → FAIL.
- [ ] **Step 2:** implementar ponte e tela.
- [ ] **Step 3:** `./gradlew testDebugUnitTest assembleDebug` → PASS.
- [ ] **Step 4:** no emulador `cantinho-teste`: o login pendente da entrega 1, o teste sem internet pendente, e baixar a campanha enviada pelo PC.
- [ ] **Step 5:** commit, push e PR contra `main`, listando o que foi e o que não foi verificado. Perguntar antes de juntar.
