# Cantinho: mesa pela internet (entrega 3) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** O mestre convida por link ou código e os jogadores entram na mesa de outras redes, no PC e no Android.

**Architecture:** `cantinho-lan` deixa de depender de TCP: o mesmo aperto de mão Noise, os mesmos quadros e o mesmo mestre/jogador rodam sobre um trait `Conn`. `cantinho-cloud` implementa `Conn` sobre canais privados do Supabase Realtime. O banco guarda só aparelhos, membros, convites e bloqueios.

**Tech Stack:** Rust (snow, tungstenite com rustls, ureq), Supabase (Postgres, RLS, Realtime Broadcast privado), Tauri 2 + React 19, Kotlin + Compose.

**Spec:** `docs/superpowers/specs/2026-12-16-cantinho-mesa-pela-internet-design.md`

## Global Constraints

- O aparelho do mestre é a autoridade; nenhuma regra do jogo em SQL, TypeScript ou Kotlin.
- O servidor nunca recebe conteúdo do jogo em claro.
- Nenhuma chave de serviço no app; tokens não chegam ao React nem ao Compose.
- Toda tabela com RLS; canais Realtime sempre privados.
- Até 16 participantes por campanha.
- Os testes atuais da rede local passam sem mudar asserções.
- **Param e esperam o OK do responsável:** qualquer coisa no projeto Supabase hospedado, publicar a página do link, juntar o PR.
- Branch `cantinho/mesa-internet`; commits por tarefa, com a linha de coautoria do repositório.

## Review Focus

1. O Realtime entrega fora de ordem, duplica ou perde uma mensagem: a conexão cai e refaz; nunca aplica um quadro errado. (Task 5)
2. O jogador é bloqueado enquanto está conectado: a conexão cai e ele não recebe mais nenhuma visão. (Task 6)
3. Um membro registra na própria conta a chave do aparelho de outro membro: não assume o lugar nem tranca o outro fora. (Tasks 4 e 6)
4. O token de acesso vence no meio de uma sessão de 3 horas: o canal renova o token sem derrubar a mesa. (Task 5)
5. O PC do mestre dorme e acorda com o socket meio aberto: os dois lados percebem pelo silêncio e reconectam. (Task 5)

---

### Task 1: Medir antes de construir

Não toca no projeto hospedado: grava o tráfego de uma sessão simulada sobre a rede local e compara com os limites publicados do plano gratuito.

**Files:** Create `cantinho/crates/cantinho-lan/examples/medir.rs` (descartável), `docs/superpowers/specs/2026-12-16-cantinho-mesa-medicao.md`

- [ ] Simular mestre + 5 jogadores, mapa com 1 imagem de fundo e 8 imagens de pino, 3 h comprimidas (600 movimentos, 300 rolagens, 100 edições de ficha, 2 reconexões por jogador); contar quadros, bytes por quadro e bytes totais por direção.
- [ ] Ler os limites atuais de Realtime do plano gratuito (mensagens/mês, mensagens/s, tamanho por mensagem, conexões, tráfego) na documentação do Supabase, com data.
- [ ] Escrever no documento: tabela medido × limite, tamanho de pedaço escolhido para a Task 5 e quantas sessões por mês cabem.
- [ ] **Se uma sessão estoura um limite ou cabem menos de 30 sessões por mês: parar e levar os números ao responsável.** Senão, apagar o exemplo e seguir.
- [ ] Commit: `docs(cantinho): medição da mesa pela internet`

### Task 2: `cantinho-lan` sobre uma conexão abstrata

**Files:** Create `cantinho-lan/src/conn.rs`; Modify `channel.rs`, `link.rs`, `master.rs`, `player.rs`, `lib.rs`; Test `cantinho-lan/tests/memoria.rs`

**Produces:**
- `trait Conn: Read + Write + Send { fn timeouts(&self, read: Option<Duration>, write: Option<Duration>) -> io::Result<()>; fn try_clone(&self) -> io::Result<Box<dyn Conn>>; fn shutdown(&self, how: Shutdown); }`
- `trait Accept: Send { fn accept(&mut self, wait: Duration) -> Option<Box<dyn Conn>>; }`
- `trait Dial: Send + Sync { fn dial(&self, timeout: Duration) -> Result<Box<dyn Conn>, LanError>; }`
- `trait Door: Send + Sync { fn knock(&self, peer: &Peer, proof: &[u8]) -> Entry; }` com `enum Entry { Ask, Admit { name: String }, Refuse }`; a rede local usa `Ask` para não membros.
- `Master::open_on(host, me, campaign, name, Box<dyn Accept>, Arc<dyn Door>, Limits, Notify)`; `Player::join_on(host, me, name, Arc<dyn Dial>, master: PlayerId, proof: Vec<u8>, Limits, Notify)`.
- O hello do jogador ganha `proof` (até 64 bytes, dentro da assinatura), vazio na rede local.

- [ ] Teste falhando em `tests/memoria.rs`, com um `Conn` em memória: `a_table_works_over_any_conn` (jogador admitido recebe a visão e um comando dele chega ao mestre), `refused_peer_gets_no_frames_from_the_engine`, `a_changed_proof_fails_the_handshake`.
- [ ] Implementar; TCP vira uma implementação de `Conn`/`Accept`/`Dial` e mantém `is_local` e o limite por endereço dentro dela.
- [ ] `cargo test -p cantinho-lan -p cantinho-app` → tudo passa, sem editar asserções existentes.
- [ ] Commit: `refactor(cantinho): rede local sobre uma conexão abstrata`

### Task 3: Trocar o aparelho de um participante

O núcleo identifica participante por chave de aparelho. Quando a conta entra por outro aparelho, o participante muda de chave e leva fichas, pinos, notas e permissões.

**Files:** Modify `cantinho-core/src/{command.rs,authority.rs}`, `cantinho-host/src/lib.rs`; Test `cantinho-core/src/move_member_tests.rs`

**Consumes:** o `rekey` usado por `Backup::read_as`.
**Produces:** `Host::move_member(campaign: Id, from: PlayerId, to: PlayerId) -> Result<(), ErrorCode>`; só o mestre, `from` é membro e não é o mestre, `to` não é membro. Não é um `Command`: não pode chegar pela rede.

- [ ] Testes falhando: `characters_tokens_and_notes_follow`, `the_new_device_receives_a_full_view`, `the_old_device_receives_nothing_more`, `the_master_cannot_be_moved`, `onto_an_existing_member_is_invalid`.
- [ ] Implementar e rodar `cargo test -p cantinho-core -p cantinho-host` → PASS.
- [ ] Commit: `feat(cantinho): participante muda de aparelho sem perder a ficha`

### Task 4: Banco: aparelhos, convites, membros e bloqueios

**Files:** Create `cantinho/supabase/migrations/0003_tables.sql`; Modify `cantinho-cloud/src/lib.rs`, `cantinho-cloud/tests/live.rs`; Create `cantinho-cloud/src/tables.rs`

**Produces:**
- Tabelas `devices(owner, key)` com PK `(owner, key)`, `tables(campaign, owner, host_key)`, `members(campaign, account)`, `invites(campaign, code_hash)`, `blocks(campaign, account)`, `join_attempts(account, at)`.
- RPCs `security definer` com `search_path` fixo: `open_table(campaign, host_key)`, `new_invite(campaign) -> text` (12 símbolos Crockford; só o hash fica guardado), `join_table(code) -> {campaign, host_key}` (10 tentativas por hora, bloqueio, 16 membros), `remove_member(campaign, account, block bool)`, `unblock(campaign, account)`, `member_devices(campaign)` (só o dono).
- Políticas em `realtime.messages`: em `mesa:<campaign>` membro só envia e dono só lê; em `mesa:<campaign>:<account>:<key>` só o dono e aquela conta, enquanto for membro.
- Rust: `trait Tables: Send + Sync` com um método por RPC mais `register_device(key)`.

- [ ] Testes falhando em `tables.rs` contra o `Http` falso: caminho, corpo e mapeamento de erro de cada RPC; código inválido, bloqueado e mesa cheia viram `Refused`.
- [ ] Escrever a migração e, em `live.rs` (ignorados), um teste por linha: estranho não lê membros; membro não lê bloqueios; bloqueado não entra; código antigo morre após `new_invite`; 17º não entra; 11ª tentativa é recusada; removido não entra no canal.
- [ ] Conferir que excluir a conta apaga tudo por `on delete cascade` a partir de `auth.users`.
- [ ] **Parar: dizer ao responsável o que a migração muda e esperar o OK** para `db push`. Depois rodar os testes `live` com a sessão dele.
- [ ] Commit: `feat(cantinho): convites, membros e bloqueios da mesa`

### Task 5: `Conn` sobre o Realtime

**Files:** Create `cantinho-cloud/src/realtime/{mod.rs,socket.rs,conn.rs}`, `conn_tests.rs`; Modify `cantinho-cloud/Cargo.toml` (`cantinho-lan`, `tungstenite` com rustls)

**Consumes:** `Conn`, `Accept`, `Dial` (Task 2); tamanho de pedaço (Task 1).
**Produces:** `Accounts::dialer(campaign: &str, key: PlayerId) -> Arc<dyn Dial>`, `Accounts::acceptor(campaign: &str) -> Box<dyn Accept>`.

Cada mensagem leva `{session, seq, data}`. `session` é sorteado a cada `dial`; `seq` começa em 0 por direção. Duplicata é descartada; lacuna ou `seq` adiantado fecha o `Conn`, e o `Player` já reconecta sozinho. O acceptor descobre conexões novas pelo aviso no canal `mesa:<campaign>`.

- [ ] Testes falhando contra um `Socket` falso: `bytes_arrive_in_order_across_chunks`, `a_duplicate_is_ignored`, `a_gap_closes_the_connection`, `an_old_session_is_ignored`, `a_new_token_is_pushed_before_the_old_expires`, `a_silent_socket_times_out_the_read`.
- [ ] Implementar (protocolo Phoenix: `phx_join` privado, `broadcast`, `heartbeat`, `access_token`); `cargo test -p cantinho-cloud` → PASS.
- [ ] Commit: `feat(cantinho): conexão da mesa pelo Supabase Realtime`

### Task 6: A mesa pela internet no `cantinho-app`

**Files:** Create `cantinho-app/src/online.rs`; Modify `net.rs`, `state.rs`, `config.rs`, `lib.rs`; `cantinho-lan/src/frame.rs` (quadro `Elsewhere`); Test `cantinho-app/tests/online.rs`

**Consumes:** Tasks 2 a 5.
**Produces:** `App::open_online(campaign)`, `App::invite(campaign) -> String`, `App::join_online(code)`, `App::remove_member_online(campaign, player, block)`, `App::unblock(campaign, account)`; `NetState` ganha `online: bool` e, no mestre, `blocked`; `Status` ganha `Elsewhere` (não reconecta sozinho).

A porta da internet admite uma chave só se `(conta do proof, chave)` está em `member_devices`. Conta já sentada com outra chave: `Host::move_member`, e a conexão antiga recebe `Elsewhere`. A lista de membros é relida a cada 10 s; quem saiu dela é cortado e removido no núcleo.

- [ ] Testes falhando, com `Tables` falso e `Conn` em memória: `invited_account_enters_without_approval`, `stranger_is_refused`, `blocked_while_connected_is_cut`, `second_device_takes_the_seat_and_the_first_sees_elsewhere`, `someone_elses_key_on_my_account_gains_nothing`, `master_back_online_and_the_player_reconnects`, `a_campaign_is_open_one_way_at_a_time`.
- [ ] Implementar; `cargo test -p cantinho-app -p cantinho-lan` → PASS.
- [ ] Commit: `feat(cantinho): mesa pela internet`

### Task 7: Tela do PC

**Files:** Modify `apps/desktop/src-tauri/src/{main.rs,cloud.rs}`, `apps/desktop/src/table/{NetworkSection.tsx,Joining.tsx,TablePanel.tsx,status.ts}`, `home/Home.tsx`, `core/{api.ts,errors.ts,types.ts}`; Create `table/Invite.tsx`; Test `table/status.test.ts`

Textos: **Abrir pela internet**, **Convidar**, **Gerar novo**, **Remover e bloquear**, **Desbloquear**, "O mestre não está online", "Aberta em outro aparelho". Código de 12 símbolos em **Entrar com código** vai pela internet; o de 26, pela rede local.

- [ ] Testes falhando em `status.test.ts`: um por estado e texto acima, e `kindOfCode` para 12, 26 e lixo.
- [ ] Implementar; `npm test && npm run build` → PASS.
- [ ] Teste real com duas janelas e duas contas (o responsável loga a segunda); capturas para o chat e para a página do Erick.
- [ ] Commit: `feat(cantinho): convidar e entrar pela internet no PC`

### Task 8: Android

**Files:** Modify `cantinho-android/src/{lib.rs,cloud.rs,jni_glue.rs}`, `apps/android/**/{Core.kt,Net.kt,TableScreen.kt,CantinhoViewModel.kt,Errors.kt}`; Test `apps/android/**/NetTest.kt`

Mesmos textos e ações da Task 7. Na tela do mestre com a mesa aberta: "Mantenha o Cantinho aberto na tela enquanto durar a sessão."

- [ ] Testes falhando em `NetTest.kt` para os estados novos.
- [ ] Implementar; `./gradlew testDebugUnitTest assembleDebug` → PASS.
- [ ] No emulador: entrar numa mesa aberta pelo PC, mover o próprio pino, fechar e reabrir o app do mestre.
- [ ] Commit: `feat(cantinho): mesa pela internet no Android`

### Task 9: Link de convite

**Files:** Create `cantinho/convite/index.html`; Modify `apps/android/app/src/main/AndroidManifest.xml`, `MainActivity.kt`, `apps/desktop/src-tauri/{Cargo.toml,tauri.conf.json,src/main.rs}`

Página estática, sem script de terceiros: lê o código de `location.hash`, tenta `app.cantinho://entrar#<código>` e mostra o código com **Copiar**. Só 12 símbolos Crockford são aceitos do hash. Receber o link preenche **Entrar com código** e espera a pessoa tocar em **Entrar**.

- [ ] Teste falhando: o extrator de código aceita um link válido e recusa hash com outro conteúdo (Vitest e teste unitário Kotlin).
- [ ] Implementar página e registro do esquema nas duas plataformas.
- [ ] **Parar: pedir o OK para publicar a página** e combinar onde (GitHub Pages do repositório).
- [ ] Commit: `feat(cantinho): link de convite`

### Task 10: Revisão de segurança, teste entre redes e PR

- [ ] Revisão independente do branch inteiro, com foco em: entrar sem convite, ler canal alheio, assumir o lugar de outro, continuar recebendo depois de bloqueado. Corrigir críticos e importantes com teste que falha antes.
- [ ] Teste entre duas redes, com duas contas: mestre no PC em casa, jogador no 4G. Precisa do responsável.
- [ ] Atualizar a página do Erick com as telas novas.
- [ ] PR contra `main`, listando o verificado e o não verificado. **Perguntar antes de juntar.** Lembrar de publicar o login do Google antes de chamar jogadores de fora.
