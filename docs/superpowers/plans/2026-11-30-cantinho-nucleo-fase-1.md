# Cantinho do RPG da Yoru: núcleo, fase 1. Plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** núcleo em Rust com campanha, membros, autoridade do mestre, sincronização, armazenamento, dados e fichas, provado por uma sessão completa em memória.

**Architecture:** `cantinho-core` é uma máquina sem entrada e saída: cada entrada produz o próximo estado, as mensagens a enviar e os avisos. `cantinho-host` grava o próximo estado por `cantinho-store` e só então o adota e libera as mensagens. O transporte é quem esvazia a caixa de saída e entrega o que chega.

**Tech Stack:** Rust 2021 (cargo 1.100), `serde`, `serde_json`, `base64` 0.22, `getrandom` 0.3 (só no host).

**Spec:** `docs/superpowers/specs/2026-11-30-cantinho-nucleo-design.md`

## Global Constraints

- Tudo em `cantinho/`; o app Next.js não muda (exceção: `.gitignore` ganha `cantinho/target/`).
- Branch `cantinho/nucleo-rust`. O Git não tem autor configurado: commitar com `git -c user.name=... -c user.email=...`, usando o autor dos commits anteriores do responsável, sem gravar configuração. Sem push sem pedido.
- `cantinho-core` não usa `std::fs`, `std::net`, `std::time` nem gera aleatoriedade própria.
- Sem dependências com código C. `#![forbid(unsafe_code)]` nos três crates.
- Identidade: chave pública Ed25519, 32 bytes, base64 padrão (44 caracteres).
- Até 16 membros por campanha, contando o mestre. Até 100 personagens. Últimas 200 rolagens.
- Dados d4, d6, d8, d10, d12, d20, d100; quantidade 1 a 20; modos soma, maior, menor.
- Até 120 campos por modelo.
- Protocolo versão 1; versão desconhecida é recusada.
- Nenhuma entrada vinda de fora pode causar `panic`.
- Erros cruzam a fronteira como códigos estáveis, sem texto para o usuário.
- Cada tarefa termina com `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` e `cargo test` passando em `cantinho/`.

## Review Focus

1. Edição de ficha feita fora do ar chega depois que o mestre trocou o modelo: os campos que ainda existem valem, os outros são ignorados, o comando não é recusado inteiro (Tarefa 5).
2. Arquivo salvo truncado ou corrompido: erro claro, arquivo intocado, demais campanhas abrem (Tarefa 10).
3. Bytes recebidos que não são JSON, grandes demais, muito aninhados ou de outra versão: código `protocol`, sem `panic` e sem mudar estado (Tarefa 7).
4. Valor de ficha com tipo errado ou número enorme: o campo é ignorado ou preso aos limites (Tarefa 3).
5. Dois membros usam o mesmo ID de comando: um não é tratado como repetição do outro (Tarefa 7).

## Mapa de arquivos

```
cantinho/Cargo.toml
cantinho/crates/cantinho-core/src/{lib,id,text,env,error,dice,sheet,presets,state,command,view,protocol,authority,replica}.rs
cantinho/crates/cantinho-core/assets/sheet-presets.json
cantinho/crates/cantinho-core/tests/convergence.rs
cantinho/crates/cantinho-store/src/lib.rs
cantinho/crates/cantinho-host/src/lib.rs
cantinho/crates/cantinho-host/tests/session.rs
cantinho/README.md
```

Testes unitários ficam em `#[cfg(test)] mod tests` no próprio arquivo. Ajudantes de teste compartilhados do núcleo (`FixedEntropy`, que preenche com bytes em sequência) ficam em `env.rs` sob a feature `test-support`.

---

### Task 1: Workspace, identificadores e texto

**Files:** Create `cantinho/Cargo.toml`, `cantinho-core/{Cargo.toml, src/lib.rs, src/id.rs, src/text.rs, src/env.rs, src/error.rs}`; Modify `.gitignore`.

**Interfaces — Produces:**
- `struct Id([u8; 16])`: serde como 32 hex minúsculos; `Id::parse(&str) -> Option<Id>`, `Id::random(&mut dyn Entropy) -> Id`; `Ord`, `Copy`.
- `struct PlayerId([u8; 32])`: serde como base64 padrão; `PlayerId::parse(&str) -> Option<PlayerId>`, `from_bytes([u8; 32])`; `Ord`, `Copy`.
- `trait Entropy { fn fill(&mut self, buf: &mut [u8]); }`
- `struct Env<'a> { pub now_ms: u64, pub entropy: &'a mut dyn Entropy }`
- `fn clean_line(s: &str, max_chars: usize) -> String`; `fn clean_text(s: &str, max_chars: usize) -> String`
- `enum ErrorCode { NotMember, Forbidden, NotFound, Invalid, Full, Protocol, Storage }`, serde `snake_case`.

- [ ] **Step 1: Testes que falham**

```rust
// id.rs
#[test] fn id_roundtrip() { let s = "000102030405060708090a0b0c0d0e0f"; assert_eq!(serde_json::to_string(&Id::parse(s).unwrap()).unwrap(), format!("\"{s}\"")); }
#[test] fn id_rejects_bad_input() { for s in ["", "xyz", "00", "000102030405060708090A0B0C0D0E0F", "é00102030405060708090a0b0c0d0e0"] { assert!(Id::parse(s).is_none()); } }
#[test] fn player_id_needs_32_bytes() { let p = PlayerId::from_bytes([7; 32]); let s = serde_json::to_string(&p).unwrap(); assert_eq!(s.len(), 46); assert_eq!(PlayerId::parse(s.trim_matches('"')), Some(p)); assert!(PlayerId::parse("AAAA").is_none()); }
// text.rs
#[test] fn line_strips_controls_bidi_and_collapses() { assert_eq!(clean_line("  a\t\nb\u{202E}c\u{7}  ", 100), "a bc"); }
#[test] fn text_keeps_newlines() { assert_eq!(clean_text("a\n\n\n\nb\u{2066}", 100), "a\n\nb"); }
#[test] fn limits_count_chars_not_bytes() { assert_eq!(clean_line("ééééé", 3), "ééé"); }
```

- [ ] **Step 2:** `cd cantinho; cargo test` — Expected: falha de compilação.
- [ ] **Step 3:** Implementar. Regras de texto como `cleanLine`/`cleanText` do Yoru: controles (< 32, 127) e U+202A–202E, U+2066–2069 saem; em linha, `\t\r\n` viram espaço e espaços se juntam; em texto, `\n` fica e 3 ou mais viram 2; aparar e então cortar.
- [ ] **Step 4:** `cargo test`, `clippy`, `fmt --check` — Expected: PASS.
- [ ] **Step 5:** Commit `feat(cantinho): workspace, identificadores e limpeza de texto`.

### Task 2: Dados

**Files:** Create `cantinho-core/src/dice.rs`.

**Interfaces — Consumes:** `Entropy`, `ErrorCode`. **Produces:**
- `enum RollMode { Sum, Highest, Lowest }` (serde `snake_case`)
- `struct RollSpec { sides: u16, quantity: u8, modifier: i32, mode: RollMode }`
- `struct Outcome { results: Vec<u16>, value: u32, total: i64 }`
- `fn roll(spec: &RollSpec, entropy: &mut dyn Entropy) -> Result<(RollSpec, Outcome), ErrorCode>` (devolve a especificação já ajustada)

- [ ] **Step 1: Testes que falham**

```rust
#[test] fn resolves_every_mode() { assert_eq!(resolve(&[2,8,5], RollMode::Sum), 15); assert_eq!(resolve(&[2,8,5], RollMode::Highest), 8); assert_eq!(resolve(&[2,8,5], RollMode::Lowest), 2); }
#[test] fn rejects_unknown_die() { for s in [0,1,2,7,1000] { assert_eq!(roll(&spec(s,1,0), &mut e()).unwrap_err(), ErrorCode::Invalid); } }
#[test] fn clamps_quantity_and_modifier() { let (s, o) = roll(&spec(6,0,5000), &mut e()).unwrap(); assert_eq!((s.quantity, s.modifier, o.results.len()), (1, 999, 1)); assert_eq!(roll(&spec(6,200,-5000), &mut e()).unwrap().0.quantity, 20); }
#[test] fn stays_inside_die() { /* 1000 rolagens de d20 e d100: todo resultado em 1..=sides e todas as faces do d20 aparecem */ }
#[test] fn rejection_sampling_skips_biased_tail() { /* entropia devolve primeiro 0xFFFF_FFFF, depois 0: d6 resulta 1 e consome 8 bytes */ }
#[test] fn total_adds_modifier() { assert_eq!(o.total, i64::from(o.value) - 3); }
```

- [ ] **Step 2:** Rodar — falha.
- [ ] **Step 3:** Implementar. Sorteio: u32 little-endian; `limit = (2^32 / faces) * faces` em u64; repetir enquanto `v >= limit`; face = `v % faces + 1`. Modificador preso a -999..=999.
- [ ] **Step 4:** Rodar — PASS.
- [ ] **Step 5:** Commit `feat(cantinho): dados`.

### Task 3: Modelo de ficha e valores

**Files:** Create `cantinho-core/src/sheet.rs`. Referência: `lib/sheet-template.ts`, `lib/types.ts`.

**Interfaces — Produces:**
- `enum Category { Attributes, Skills, Abilities, Inventory }`, `enum FieldType { Text, Number, Status, Checkbox, Counter, Richtext }` (serde minúsculas)
- `enum FieldValue { Bool(bool), Number(f64), Text(String), Status { current: f64, max: f64 } }` (serde `untagged`)
- `struct Field { id, category, field_type (serde "type"), label, placeholder: Option<String>, formula: Option<String>, default_value: Option<FieldValue> (serde "defaultValue"), default_max: Option<f64> ("defaultMax"), min: Option<f64>, max: Option<f64> }`
- `struct Template { name: String, version: u32, system_id: String ("systemId"), system_name: String ("systemName"), source_pdf_url: Option<String> ("sourcePdfUrl"), fields: Vec<Field> }`
- `fn normalize_template(raw: &serde_json::Value) -> Result<Template, ErrorCode>`
- `fn default_value(field: &Field) -> FieldValue`
- `fn clean_value(field: &Field, raw: &serde_json::Value) -> Option<FieldValue>`
- `const MAX_SHEET_BYTES: usize = 65_536`

- [ ] **Step 1: Testes que falham**

```rust
#[test] fn sanitizes_and_renames_duplicates() {
  let t = normalize_template(&json!({"name":"  Modelo importado  ","version":-2,"fields":[
    {"id":"power","category":"attributes","label":"Poder","type":"number","defaultValue":3},
    {"id":"power","category":"skills","label":"Poder treinado","type":"checkbox"},
    {"id":"ignored","category":"attributes","label":"","type":"text"}]})).unwrap();
  assert_eq!((t.name.as_str(), t.version), ("Modelo importado", 1));
  assert_eq!(ids(&t), ["power","power-2"]);
  assert_eq!(t.system_id, "custom"); assert_eq!(t.system_name, "Modelo personalizado");
}
#[test] fn rejects_without_valid_fields() { for v in [json!(null), json!({"fields":"x"}), json!({"fields":[]}), json!({"fields":[{"type":"?"}]})] { assert_eq!(normalize_template(&v).unwrap_err(), ErrorCode::Invalid); } }
#[test] fn keeps_at_most_120_fields() { /* 200 válidos -> 120 */ }
#[test] fn number_is_clamped_to_field_and_global_bounds() { assert_eq!(clean_value(&number(Some(0.0), Some(10.0)), &json!(99)), Some(FieldValue::Number(10.0))); assert_eq!(clean_value(&number(None, None), &json!(1e300)), Some(FieldValue::Number(1e9))); }
#[test] fn wrong_types_are_ignored() { assert_eq!(clean_value(&number(None,None), &json!("5")), None); assert_eq!(clean_value(&checkbox(), &json!(1)), None); assert_eq!(clean_value(&status(), &json!({"current":1})), None); assert_eq!(clean_value(&text(), &json!({})), None); }
#[test] fn text_limits() { /* text: uma linha, 500; richtext: 20000, mantém \n */ }
#[test] fn defaults_by_type() { /* checkbox false, number 0, status {0,0}, text "" */ }
```

- [ ] **Step 2:** Rodar — falha.
- [ ] **Step 3:** Implementar com os limites do TS: id 100 (vazio vira `field-N`), label 100, placeholder 240, formula 500, padrão de texto 2000, nome 120 (padrão "Ficha da campanha"), systemName 120 ("Cantinho Universal" quando `systemId` é `rpgcord-universal` sem nome), URL 2000. Diferença deliberada: modelo sem campo válido é recusado, em vez de virar o padrão. `current` e `max` de status presos separadamente aos limites do campo e a ±1e9.
- [ ] **Step 4:** Rodar — PASS.
- [ ] **Step 5:** Commit `feat(cantinho): modelo de ficha e validação de valores`.

### Task 4: Modelos prontos

**Files:** Create `cantinho-core/assets/sheet-presets.json`, `src/presets.rs`. Temporário (não commitar): `tests/zz-export-presets.test.ts`.

**Interfaces — Consumes:** `Template`, `normalize_template`. **Produces:** `struct Preset { id: String, name: String, description: String, template: Template }`; `fn presets() -> &'static [Preset]`; `fn template_from_preset(id: &str, next_version: u32) -> Option<Template>`; `fn default_template() -> Template` (`rpgcord-universal`, versão 1).

- [ ] **Step 1:** Gerar o JSON do código atual, sem digitar à mão: `pnpm install --frozen-lockfile`; criar o teste temporário que grava `SHEET_SYSTEM_PRESETS` com `writeFileSync` no caminho acima, trocando por "Cantinho Universal" o `name` e o `systemName` de `rpgcord-universal` (os `id` ficam); rodar `pnpm exec vitest run tests/zz-export-presets.test.ts`; apagar o teste. `git status` não deve mostrar nada além do JSON.
- [ ] **Step 2: Testes que falham**

```rust
#[test] fn six_presets_in_order() { assert_eq!(ids(), ["rpgcord-universal","dnd-5e","3det","ordem-paranormal","tormenta-20","kult-divinity-lost"]); }
#[test] fn presets_survive_normalization_unchanged_in_size() { for p in presets() { let n = normalize_template(&serde_json::to_value(&p.template).unwrap()).unwrap(); assert_eq!(n.fields.len(), p.template.fields.len()); assert_eq!(n.system_id, p.id); assert_eq!(n.system_name, p.name); } }
#[test] fn field_counts_match_source() { /* contagem de campos de cada modelo, copiada do JSON gerado e conferida com lib/sheet-systems.ts */ }
#[test] fn universal_is_renamed() { assert_eq!(presets()[0].name, "Cantinho Universal"); }
#[test] fn from_preset_sets_version() { assert_eq!(template_from_preset("dnd-5e", 4).unwrap().version, 4); assert!(template_from_preset("x", 1).is_none()); }
```

- [ ] **Step 3:** Implementar com `include_str!` e `OnceLock`.
- [ ] **Step 4:** Rodar — PASS.
- [ ] **Step 5:** Commit `feat(cantinho): modelos prontos de ficha`.

### Task 5: Estado, comandos e permissões

**Files:** Create `cantinho-core/src/state.rs`, `src/command.rs`.

**Interfaces — Consumes:** tudo acima. **Produces:**
- `struct Member { name: String, character: Option<Id> }`
- `struct Character { id: Id, owner: PlayerId, controllers: BTreeSet<PlayerId>, name: String, fields: BTreeMap<String, FieldValue> }`
- `struct Roll { id: Id, player: PlayerId, player_name: String, spec: RollSpec, outcome: Outcome, created_at: u64 }`
- `struct State { id: Id, name: String, description: String, gm: PlayerId, revision: u64, members: BTreeMap<PlayerId, Member>, template: Template, characters: BTreeMap<Id, Character>, rolls: VecDeque<Roll> }`
- `State::new(id: Id, gm: PlayerId, gm_name: &str, name: &str, description: &str) -> Result<State, ErrorCode>`
- `enum Command` (serde `tag = "type"`, `snake_case`): `RenameCampaign{name, description}`, `AddMember{player, name}`, `RemoveMember{player}`, `Leave`, `SetTemplate{template: Value}`, `ApplyPreset{preset: String}`, `CreateCharacter{id, owner: Option<PlayerId>, name, fields: BTreeMap<String, Value>}`, `UpdateCharacter{id, name: Option<String>, fields: BTreeMap<String, Value>}`, `DeleteCharacter{id}`, `LinkCharacter{player, character: Option<Id>}`, `Roll{spec: RollSpec}`, `DeleteRoll{id}`
- `fn apply(state: &State, author: PlayerId, command: &Command, env: &mut Env) -> Result<State, ErrorCode>`: sucesso soma 1 à `revision`; erro não muda nada.

Regras (autor fora de `members`: `NotMember`):

| Comando | Quem | Efeito e recusas |
|---|---|---|
| RenameCampaign, SetTemplate, ApplyPreset, DeleteRoll | mestre | modelo novo recebe `versão atual + 1`; preset desconhecido `NotFound` |
| AddMember | mestre | repetido `Invalid`; 17º `Full` |
| RemoveMember | mestre | o próprio mestre `Invalid`; sai de `controllers`; personagens ficam |
| Leave | jogador | mestre `Forbidden`; mesmo efeito de remover |
| CreateCharacter | membro | jogador: `owner` ausente ou ele mesmo, e no máximo um próprio (`Forbidden`/`Full`); mestre escolhe `owner` membro; ID repetido `Invalid`; 101º `Full`; dono vira controlador e é vinculado se não tiver vínculo |
| UpdateCharacter | controlador ou mestre | só campos do modelo com valor válido, os demais ignorados; ficha acima de `MAX_SHEET_BYTES` em JSON: `Full` |
| DeleteCharacter | dono ou mestre | limpa vínculos |
| LinkCharacter | mestre para qualquer um; jogador só para si, com personagem que é dono ou controla, ou nenhum | remove o autor do vínculo antigo de `controllers` e o inclui no novo |
| Roll | membro | usa `dice::roll`; descarta as mais antigas além de 200 |

Nomes: campanha 80, descrição 1000 (texto), membro 80, personagem 100. Nome de campanha ou membro vazio: `Invalid`. Personagem pode ter nome vazio. Valores de campos que saíram do modelo permanecem guardados.

- [ ] **Step 1: Testes que falham.** Uma tabela de permissões em `command.rs` com três autores (mestre, jogador A dono do personagem, jogador B) mais um estranho, uma linha por comando, cada uma com o resultado esperado; e mais:

```rust
#[test] fn failed_command_leaves_state_untouched() {}
#[test] fn member_limit_is_16() {}
#[test] fn removed_member_loses_control_but_character_stays() {}
#[test] fn player_cannot_link_to_foreign_character() { assert_eq!(err, ErrorCode::Forbidden); }
#[test] fn roll_history_keeps_200() { /* 205 rolagens: len 200, a primeira restante é a 6ª */ }
#[test] fn stale_sheet_edit_applies_surviving_fields() { /* troca o modelo; edição com um campo antigo e um novo: Ok, só o novo muda */ }
#[test] fn updating_one_field_keeps_others() {}
#[test] fn oversize_sheet_is_full() {}
```

- [ ] **Step 2:** Rodar — falha.
- [ ] **Step 3:** Implementar: `apply` clona, valida, altera.
- [ ] **Step 4:** Rodar — PASS.
- [ ] **Step 5:** Commit `feat(cantinho): comandos e permissões da campanha`.

### Task 6: Visão e diferenças

**Files:** Create `cantinho-core/src/view.rs`.

**Interfaces — Produces:**
- `struct View { campaign: Id, name, description, gm: PlayerId, you: PlayerId, revision: u64, members: BTreeMap<PlayerId, Member>, template: Template, characters: BTreeMap<Id, Character>, rolls: Vec<Roll> }`
- `fn view_for(state: &State, who: PlayerId) -> Option<View>` (não membro: `None`; fichas trazem só campos do modelo atual)
- `struct Delta { base: u64, revision: u64, meta: Option<(String, String)>, members: Option<BTreeMap<..>>, template: Option<Template>, characters_set: Vec<Character>, characters_removed: Vec<Id>, rolls_added: Vec<Roll>, rolls_removed: Vec<Id> }`
- `fn diff(old: &View, new: &View) -> Delta`; `fn patch(view: &View, delta: &Delta) -> Option<View>` (`None` quando `delta.base != view.revision`)

- [ ] **Step 1: Testes que falham**

```rust
#[test] fn stranger_gets_no_view() {}
#[test] fn view_hides_fields_outside_template() {}
#[test] fn patch_of_diff_equals_new_for_every_command() { /* para cada comando da Task 5: patch(&a, &diff(&a,&b)) == Some(b) */ }
#[test] fn delta_carries_only_changes() { /* editar um personagem: members, template e meta ausentes; 1 em characters_set; 0 rolagens */ }
#[test] fn patch_refuses_wrong_base() {}
```

- [ ] **Step 2:** Rodar — falha. **Step 3:** Implementar. **Step 4:** PASS.
- [ ] **Step 5:** Commit `feat(cantinho): visão por pessoa e diferenças`.

### Task 7: Protocolo e autoridade

**Files:** Create `cantinho-core/src/protocol.rs`, `src/authority.rs`.

**Interfaces — Produces:**
- `const PROTOCOL_VERSION: u8 = 1; const MAX_MESSAGE_BYTES: usize = 8 * 1024 * 1024;`
- `struct Envelope { v: u8, campaign: Id, body: Body }`
- `enum Body { Hello{revision: u64}, Command{id: Id, command: Command}, View{view: View}, Delta{delta: Delta}, Ack{id: Id, error: Option<ErrorCode>}, Removed{revision: u64} }`
- `fn encode(&Envelope) -> Vec<u8>`; `fn decode(&[u8]) -> Result<Envelope, ErrorCode>`
- `struct Outbound { to: PlayerId, bytes: Vec<u8> }`
- `enum Event { Changed{campaign}, CommandDone{campaign, id, error: Option<ErrorCode>}, Removed{campaign} }`
- `struct Transition<T> { next: T, outbound: Vec<Outbound>, events: Vec<Event> }`
- `Authority`: `new(state: State) -> Authority`; `state(&self) -> &State`; `local(&self, id: Id, command: &Command, env) -> Result<Transition<Authority>, ErrorCode>`; `receive(&self, from: PlayerId, bytes: &[u8], env) -> Result<Transition<Authority>, ErrorCode>`; `to_bytes(&self) -> Vec<u8>`; `from_bytes(&[u8]) -> Result<Authority, ErrorCode>` (envelope `{"format":1,"kind":"authority","data":…}`)
- `const REMEMBERED_COMMANDS: usize = 500` por membro: `(Id, Option<ErrorCode>)`

Comportamento:
- Comando novo aceito: `Ack` ao autor, `Delta` a cada membro não mestre, `Removed` a quem saiu, `View` completa a quem entrou.
- Comando recusado: só `Ack` com o código; é lembrado.
- Comando repetido do mesmo membro: reenvia o mesmo `Ack`, sem aplicar.
- `Hello` de membro: `View` completa. De não membro: `Removed`. Comando de não membro: `Ack` `NotMember`, sem lembrar.
- `local` é o mestre; recusa volta como `Err`.
- Mensagem de campanha errada, de tipo que só a autoridade envia, ilegível ou de outra versão: `Err(Protocol)`.

- [ ] **Step 1: Testes que falham**

```rust
#[test] fn decode_rejects_hostile_bytes() { for b in [&b""[..], b"\xff", b"[]", br#"{"v":2}"#, &"[".repeat(100_000).into_bytes(), &vec![b' '; MAX_MESSAGE_BYTES + 1]] { assert_eq!(decode(b).unwrap_err(), ErrorCode::Protocol); } }
#[test] fn accepted_command_acks_and_sends_delta() {}
#[test] fn duplicate_command_applies_once() { /* mesma rolagem duas vezes: 1 rolagem, 2 acks iguais */ }
#[test] fn same_id_from_two_members_both_apply() { /* 2 rolagens */ }
#[test] fn rejected_command_is_remembered() {}
#[test] fn removed_member_gets_removed_and_further_commands_refused() {}
#[test] fn stranger_learns_nothing() { /* Hello de estranho: única saída é Removed */ }
#[test] fn bytes_roundtrip_keeps_dedup_memory() {}
#[test] fn from_bytes_rejects_unknown_format() {}
```

- [ ] **Step 2:** Rodar — falha. **Step 3:** Implementar; `serde_json` já limita o aninhamento, manter o limite padrão. **Step 4:** PASS.
- [ ] **Step 5:** Commit `feat(cantinho): protocolo e autoridade do mestre`.

### Task 8: Réplica do jogador e convergência

**Files:** Create `cantinho-core/src/replica.rs`, `tests/convergence.rs`.

**Interfaces — Produces:**
- `struct Pending { id: Id, command: Command }`; `const MAX_PENDING: usize = 200`
- `Replica`: `new(campaign: Id, me: PlayerId, gm: PlayerId) -> Replica`; `view(&self) -> Option<&View>`; `pending(&self) -> &[Pending]`; `local(&self, id, command) -> Result<Transition<Replica>, ErrorCode>`; `connected(&self, peer: PlayerId) -> Transition<Replica>`; `receive(&self, from, bytes) -> Result<Transition<Replica>, ErrorCode>`; `to_bytes`/`from_bytes` (`kind: "replica"`)

Comportamento:
- `local`: acrescenta à fila e envia ao mestre; 201º `Full`.
- `connected(gm)`: `Hello` e depois a fila em ordem; outro par: nada.
- Mensagem de quem não é o mestre: `Err(Forbidden)`.
- `View`: adotada se `revision >= atual`. `Delta`: `revision <= atual` é ignorado; base diferente gera `Hello`.
- `Ack`: tira da fila e avisa `CommandDone`.
- `Removed` com `revision >= atual`: apaga visão e fila.

- [ ] **Step 1: Testes que falham:** um por linha de comportamento acima, mais `pending_survives_roundtrip`.
- [ ] **Step 2: Teste de convergência que falha.** Em `convergence.rs`: 1 mestre e 2 jogadores; rede simulada com gerador próprio (xorshift com semente) que descarta, duplica e reordena mensagens; 200 sementes, 100 comandos aleatórios cada, entre edições, rolagens e vínculos. Ao fim, rede perfeita e `connected` até esvaziar. Asserções por semente: `replica.view() == view_for(estado, jogador)`, fila vazia, e cada rolagem enviada aparece no máximo uma vez. A mensagem de falha imprime a semente.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** `cargo test` — PASS.
- [ ] **Step 5:** Commit `feat(cantinho): réplica do jogador e convergência`.

### Task 9: Armazenamento

**Files:** Create `cantinho-store/{Cargo.toml, src/lib.rs}`.

**Interfaces — Produces:**
- `trait Storage: Send { fn load(&self, key: &str) -> Result<Option<Vec<u8>>, StoreError>; fn save(&mut self, key: &str, bytes: &[u8]) -> Result<(), StoreError>; fn remove(&mut self, key: &str) -> Result<(), StoreError>; fn keys(&self) -> Result<Vec<String>, StoreError>; }`
- `enum StoreError { BadKey, Io }`
- `FileStore::open(dir: impl Into<PathBuf>) -> Result<FileStore, StoreError>`; `MemoryStore::default()`

Chave: `[a-z0-9-]{1,80}`. Arquivo `<chave>.json`. Gravar em `<chave>.json.tmp`, `sync_all`, `rename` por cima. `keys` ignora `.tmp` e nomes estranhos.

- [ ] **Step 1: Testes que falham:** `save_load_roundtrip`, `overwrite_replaces`, `missing_is_none`, `bad_keys_rejected` (`""`, `"../x"`, `"A"`, 81 caracteres), `leftover_tmp_does_not_change_value`, `failed_save_keeps_previous` (criar um diretório no lugar do `.tmp` para forçar o erro). Os testes usam pasta própria em `std::env::temp_dir()` e a apagam.
- [ ] **Step 2:** Rodar — falha. **Step 3:** Implementar. **Step 4:** PASS.
- [ ] **Step 5:** Commit `feat(cantinho): armazenamento atômico`.

### Task 10: Host e sessão completa

**Files:** Create `cantinho-host/{Cargo.toml, src/lib.rs, tests/session.rs}`, `cantinho/README.md`.

**Interfaces — Consumes:** `Authority`, `Replica`, `Storage`. **Produces** (contrato das telas; tudo serializável):
- `trait Clock { fn now_ms(&self) -> u64; }`; `SystemClock`; `OsEntropy` (`getrandom`)
- `Host<S: Storage, C: Clock, E: Entropy>`: `open(me: PlayerId, store, clock, entropy) -> Result<Self, ErrorCode>`
- `create_campaign(&mut self, my_name, name, description) -> Result<Id, ErrorCode>`
- `join_campaign(&mut self, campaign: Id, gm: PlayerId) -> Result<(), ErrorCode>` (já existente ou `gm == me`: `Invalid`)
- `forget_campaign(&mut self, campaign) -> Result<(), ErrorCode>`
- `campaigns(&self) -> Vec<Summary { campaign, name: Option<String>, gm: Option<PlayerId>, is_gm: bool, damaged: bool }>`
- `execute(&mut self, campaign, command) -> Result<Id, ErrorCode>`
- `receive(&mut self, from: PlayerId, bytes: &[u8]) -> Result<(), ErrorCode>` (campanha desconhecida: `NotFound`)
- `peer_connected(&mut self, peer: PlayerId) -> Result<(), ErrorCode>`
- `snapshot(&self, campaign) -> Option<Snapshot { view: Option<View>, pending: Vec<Pending> }>`
- `take_outbox(&mut self) -> Vec<Outbound>`; `take_events(&mut self) -> Vec<Event>`
- `new_id(&mut self) -> Id`

Chave de armazenamento: o ID da campanha em hex. Ordem fixa: transição, gravar, adotar, liberar saída. Falha ao gravar: `Storage`, nada muda. Arquivo ilegível na abertura: aparece em `campaigns()` com `damaged: true`, nunca é regravado, e comandos nele dão `Storage`.

- [ ] **Step 1: Testes que falham** em `session.rs`, com um ajudante que leva `take_outbox` ao `receive` do destino:

```rust
#[test] fn full_session_gm_and_two_players() { /* criar; adicionar A e B; join; aplicar dnd-5e; A cria ficha e rola; B fica fora do ar, edita e rola (pendentes); mestre edita outro campo; B reconecta. No fim: as três visões iguais em personagens e rolagens, filas vazias, edição de B e do mestre presentes */ }
#[test] fn reopen_restores_authority_and_replica() {}
#[test] fn storage_failure_changes_nothing_and_sends_nothing() {}
#[test] fn damaged_file_is_reported_and_preserved() { /* bytes truncados: damaged, execute => Storage, bytes iguais, outra campanha abre */ }
#[test] fn removed_player_loses_shared_view() {}
```

- [ ] **Step 2:** Rodar — falha. **Step 3:** Implementar.
- [ ] **Step 4:** Escrever `cantinho/README.md`: o que cada crate faz, como rodar os três comandos de verificação, o contrato do host, e que Android e rede ainda não foram validados.
- [ ] **Step 5:** `cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test` — PASS. Conferir `git grep -nE "std::(fs|net|time)" cantinho/crates/cantinho-core/src` sem resultado, e `git diff main --stat` só com `cantinho/`, `docs/superpowers/` e `.gitignore`.
- [ ] **Step 6:** Commit `feat(cantinho): host do núcleo e sessão completa`.
