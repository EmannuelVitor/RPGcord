# Cantinho do RPG da Yoru: rede local (fase 4). Plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** um mestre e jogadores em processos separados, na mesma rede, jogam por um canal cifrado e autenticado.

**Architecture:** crate `cantinho-lan` sobre `std::net`. Ele autentica e cifra, decide quem entra e só então liga o par ao `Host` já existente: esvazia `take_outbox`, entrega em `receive` e avisa `peer_connected`. O núcleo não muda.

**Tech Stack:** Rust 2021, `snow` 0.10 (resolvedor padrão), `ed25519-dalek` 2, `sha2` 0.10, `getrandom` 0.3.

**Spec:** `docs/superpowers/specs/2026-12-05-cantinho-rede-local-design.md`

## Global Constraints

- Sem runtime assíncrono, sem código C, `#![forbid(unsafe_code)]`.
- Pedido do responsável: o mais fácil de manter, sem redundância nem excesso de engenharia, commits bem divididos.
- Canal `Noise_XX_25519_ChaChaPoly_SHA256`; chave de canal nova a cada execução.
- Assinatura Ed25519 sobre `b"cantinho/lan/v1"` seguido da chave pública de canal.
- Código: 26 caracteres base32 de Crockford (IPv4 4 bytes, porta 2, 10 bytes do SHA-256 da chave do mestre), mostrado como `XXXXX-XXXXX-XXXXX-XXXXX-XXXXXX`; leitura ignora maiúsculas, espaços e traços e lê `O` como `0`, `I` e `L` como `1`.
- Só endereços privados, de enlace ou de laço (`127.0.0.0/8`, `10/8`, `172.16/12`, `192.168/16`, `169.254/16`).
- Aperto de mão em 10 s; quem aguarda manda no máximo 4096 bytes e expira em 5 min; 32 conexões, 8 aguardando, uma por identidade.
- Sinal de vida a cada 15 s; 45 s de silêncio encerram; jogador reconecta com espera 1, 2, 4… até 30 s.
- Mensagem do motor até `MAX_MESSAGE_BYTES` (16 MiB).
- Nenhuma entrada da rede causa `panic`; erros são códigos estáveis.
- Cada tarefa termina com `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` e `cargo test` passando em `cantinho/`.
- Commits com o autor dos commits anteriores, sem gravar configuração. Sem push sem pedido.

## Review Focus

1. Código digitado errado (um caractere, curto, longo, com letras acentuadas): `invalid`, sem `panic` (Tarefa 1).
2. Par que conecta e não manda nada, ou manda devagar: encerrado no prazo, sem prender os outros (Tarefa 4).
3. O mestre fecha o app no meio de uma sessão: o jogador mantém a visão, a fila fica, e volta quando o mestre reabre na mesma porta (Tarefa 3).
4. Mesma identidade conectando duas vezes: a nova substitui, sem mensagens duplicadas nem trava (Tarefa 4).
5. Porta guardada ocupada por outro programa: erro claro `busy`, sem trocar a porta calado (Tarefa 3).

## Mapa de arquivos

```
cantinho/crates/cantinho-lan/src/{lib,identity,code,channel,frame,master,player}.rs
cantinho/crates/cantinho-lan/tests/{session,hostile}.rs
cantinho/crates/cantinho-lab/src/net.rs      (modo rede da bancada)
cantinho/apps/teste/{src-tauri/src/main.rs, ui/net.js}
```

---

### Task 1: Identidade e código

**Files:** Create `cantinho-lan/{Cargo.toml,src/lib.rs,src/identity.rs,src/code.rs}`; Modify `cantinho/Cargo.toml`.

**Interfaces — Produces:**
- `enum LanError { Invalid, Io, Busy, Handshake, WrongMaster, Rejected, Protocol, Storage }` (serde `snake_case`)
- `Identity::load_or_create(dir: &Path) -> Result<Identity, LanError>` (arquivo `identity.key`, 32 bytes; arquivo de outro tamanho: `Storage`, sem sobrescrever); `id(&self) -> PlayerId`; `sign(&self, &[u8]) -> [u8; 64]`; `fn verify(id: PlayerId, message: &[u8], signature: &[u8]) -> bool`
- `fn fingerprint(id: PlayerId) -> [u8; 10]`; `fn short_number(id: PlayerId) -> String` (8 dígitos `0000-0000` tirados da impressão)
- `struct Code { addr: SocketAddrV4, master: [u8; 10] }`; `Code::encode(&self) -> String`; `Code::parse(&str) -> Result<Code, LanError>`

- [ ] **Step 1: Testes que falham:** `identity_is_stable_across_reopen`, `damaged_key_file_is_not_overwritten`, `signature_only_verifies_for_its_owner_and_message`, `code_roundtrip_with_dashes_lowercase_and_lookalikes`, `bad_codes_are_invalid` (`""`, 25 e 27 caracteres, `U`, `é`, bits finais não zerados), `short_number_has_8_digits`.
- [ ] **Step 2:** `cargo test -p cantinho-lan` — falha de compilação.
- [ ] **Step 3:** Implementar. 16 bytes viram 26 símbolos (130 bits, os 2 finais zero).
- [ ] **Step 4:** verificações — PASS.
- [ ] **Step 5:** Commit `feat(cantinho): identidade e código de entrada`.

### Task 2: Canal cifrado e quadros

**Files:** Create `src/channel.rs`, `src/frame.rs`.

**Interfaces — Consumes:** Task 1. **Produces:**
- `struct Peer { id: PlayerId, name: String }`
- `fn accept(stream: TcpStream, me: &Identity, my_name: &str) -> Result<(Sender, Receiver, Peer), LanError>` (lado do mestre)
- `fn connect(stream: TcpStream, me: &Identity, my_name: &str, expected: [u8; 10]) -> Result<(Sender, Receiver, Peer), LanError>`: impressão diferente é `WrongMaster` **antes** de enviar a própria identidade
- `Sender::send(&mut self, frame: &Frame) -> Result<(), LanError>`; `Receiver::receive(&mut self, limit: usize) -> Result<Frame, LanError>`; `Sender::close(&self)`
- `enum Frame { Waiting, Welcome { campaign: Id }, Rejected, Ping, Engine(Vec<u8>) }`; 1 byte de tipo e o corpo

Fio: cada registro Noise precedido de `u16` big-endian. Um quadro é: `u32` com o tamanho total no começo do primeiro registro, em pedaços de até 65519 bytes. `StatelessTransportState` com um contador por direção, para ler e escrever em threads diferentes.

- [ ] **Step 1: Testes que falham** (pares reais em `127.0.0.1:0`): `both_sides_learn_each_other`, `wrong_master_is_refused_before_the_player_speaks` (o lado do mestre recebe erro e nunca um `Peer`), `stolen_signature_is_refused` (carga com identidade de outro: `Handshake`), `sixteen_megabytes_cross`, `frame_over_the_limit_is_protocol_without_allocating_it`, `tampered_record_ends_the_channel`, `garbage_during_handshake_is_an_error_not_a_panic`.
- [ ] **Step 2:** falha. **Step 3:** Implementar; ajudante de teste que adultera bytes no meio por um repassador local. **Step 4:** PASS.
- [ ] **Step 5:** Commit `feat(cantinho): canal Noise preso à identidade`.

### Task 3: Mestre e jogador sobre o Host

**Files:** Create `src/master.rs`, `src/player.rs`, `tests/session.rs`.

**Interfaces — Produces:**
- `type Shared<S, C, E> = Arc<Mutex<Host<S, C, E>>>`
- `Master::open(host, identity, campaign: Id, name: &str, bind: SocketAddrV4) -> Result<Master, LanError>` (porta ocupada: `Busy`); `code(&self, advertise: Ipv4Addr) -> String`; `waiting(&self) -> Vec<Waiting { id, name, number }>`; `accept(&self, id) -> Result<(), LanError>` (executa `AddMember`, envia `Welcome`); `reject(&self, id)`; `connected(&self) -> Vec<PlayerId>`; `flush(&self)`; `stop(self)`
- `Player::join(host, identity, name: &str, code: &str) -> Result<Player, LanError>`; `status(&self) -> Status { Connecting, Waiting, Online { campaign }, Offline, Rejected, WrongMaster }`; `flush(&self)`; `stop(self)`
- Quem usa chama `flush` depois de agir no `Host`; o que chega da rede já esvazia sozinho.
- `Welcome`: o jogador chama `join_campaign(campaign, mestre)` (se ainda não tiver) e `peer_connected(mestre)`. O mestre chama `peer_connected(jogador)`.
- Depois de entregar a saída, o mestre encerra quem deixou de ser membro.

- [ ] **Step 1: Testes que falham** em `session.rs` (com espera por condição e prazo de 10 s, nunca `sleep` fixo): `join_wait_accept_and_play` (rolagem, ficha, nota), `nothing_reaches_the_engine_before_acceptance` (host do mestre sem mudança de revisão; jogador sem visão), `rejected_player_stops_trying`, `scene_image_of_3_mb_arrives`, `player_survives_master_restart_on_the_same_port` (comando feito com o mestre fora chega depois), `members_enter_without_asking_again`, `removed_player_is_disconnected_and_loses_the_view`, `busy_port_is_reported`.
- [ ] **Step 2:** falha. **Step 3:** Implementar: uma thread aceitando, uma lendo por conexão; escrita sob `Mutex` do `Sender`. Ordem de travas: nunca escrever na rede segurando o `Host`. **Step 4:** PASS.
- [ ] **Step 5:** Commit `feat(cantinho): mesa pela rede local, com aceitação e reconexão`.

### Task 4: Limites contra abuso

**Files:** Modify `master.rs`, `channel.rs`; Create `tests/hostile.rs`.

**Interfaces — Produces:** `struct Limits { handshake: Duration, waiting: Duration, heartbeat: Duration, silence: Duration, connections: usize, queue: usize }` com `Default` nos valores das restrições; `Master::open_with(…, limits)`. `fn is_local(addr: Ipv4Addr) -> bool`.

- [ ] **Step 1: Testes que falham** (prazos curtos via `Limits`): `only_local_addresses` (`8.8.8.8` e `100.64.0.1` falsos; os cinco blocos verdadeiros), `silent_connection_is_dropped_and_others_play`, `connections_over_the_cap_are_closed`, `ninth_waiting_player_is_turned_away`, `waiting_player_sending_big_or_engine_frames_is_dropped`, `waiting_expires`, `second_connection_replaces_the_first`, `random_bytes_never_take_the_master_down` (200 conexões com lixo e depois uma entrada normal funciona).
- [ ] **Step 2:** falha. **Step 3:** Implementar. **Step 4:** PASS.
- [ ] **Step 5:** Commit `feat(cantinho): limites da rede local`.

### Task 5: Modos na bancada

**Files:** Create `cantinho-lab/src/net.rs`, `apps/teste/ui/net.js`; Modify `lab/src/lib.rs`, `main.rs`, `index.html`, `app.js`, `README.md`.

**Interfaces — Produces:** `NetLab::master(dir: &Path, name: &str) -> Result<NetLab, String>` (porta guardada em `porta.txt`; cria a campanha na primeira vez); `NetLab::player(dir, name, code) -> Result<NetLab, String>`; `state(&self) -> Value` no formato de `Lab::state` com um só ator, mais `net: { role, code?, waiting?, status? }`; `execute`, `note`, `add_image`, `image`, `accept`, `reject`. Pastas `simulada`, `mestre`, `jogador`. A tela atualiza o estado a cada segundo nos modos de rede.

- [ ] **Step 1: Teste que falha:** `two_net_labs_play_over_loopback` (aceitar e ver a rolagem dos dois lados; reabrir os dois pela mesma pasta e continuar).
- [ ] **Step 2:** falha. **Step 3:** Implementar. O endereço do código é o da interface usada para sair à rede (`UdpSocket::connect` para um endereço privado, sem enviar), ou `127.0.0.1` se não houver.
- [ ] **Step 4:** testes PASS; abrir **dois processos** da janela neste PC (mestre e jogador), aceitar, rolar, enviar imagem de mapa, fechar e reabrir um deles.
- [ ] **Step 5:** `cantinho/README.md` e `apps/teste/README.md`: como jogar em dois PCs, o aviso do firewall e o que não foi validado. Commit `feat(cantinho): bancada joga pela rede local`.

Depois: revisão independente de segurança da branch inteira antes de juntar.
