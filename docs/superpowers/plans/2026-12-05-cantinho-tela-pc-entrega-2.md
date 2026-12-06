# Tela do PC, entrega 2 (Mapa) — Plano

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** O mapa no centro da mesa: imagem, cenários, pinos, névoa, luzes, limites e quem está fora da cena.

**Architecture:** O núcleo já tem a cena, os pinos, os cenários e a troca de imagens; nada muda nele. O `cantinho-app` ganha guardar e ler imagens, a janela passa os bytes crus, e a tela ganha a pasta `src/map/` com o tabuleiro, seguindo o `components/Battlemap.tsx` original.

**Tech Stack:** o da entrega 1 (Tauri 2, React 19, TypeScript, Tailwind 4, Vitest). Nenhuma dependência nova.

**Spec:** `docs/superpowers/specs/2026-12-05-cantinho-tela-pc-design.md` (§5, entrega 2)

## Global Constraints

- Nenhuma regra do jogo em TypeScript: limites, tetos, permissões e o que cada um vê vêm do Rust. A tela só esconde botões.
- A tela não mostra a um jogador nada que a visão dele não traz.
- Posições são porcentagens do mapa (0 a 100); raios são porcentagens da **largura**.
- Imagens: WebP, lado até 4096 px, até 3 MB (quem recusa é o `Host`).
- Só português; cores e fontes do `theme.css`.
- Código simples, sem redundância; commits divididos.
- Caminhos abaixo relativos a `cantinho/`.

## Escolhas desta entrega (confirmar na revisão do plano)

- Fichas só chegam na entrega 3: **Colocar meu pino** cria um personagem só com o nome, se o jogador ainda não tiver um.
- Pino de criatura tem só nome, cor e imagem. Vida, nível e revelar ficam para a entrega 4.
- Ficam de fora: modos de exibição de nomes, "imagem revelada" e créditos no rodapé do original.

## Review Focus

- Arquivo que não é imagem, ou grande demais depois de reduzido → aviso claro e a cena fica como estava.
- Jogador recebe a cena antes dos bytes da imagem → o mapa aparece sem ela e se completa sozinho.
- Chega uma mudança da rede no meio de um arraste ou de um traço do pincel → o gesto não é perdido nem pula.
- Jogador posto fora da cena → some o mapa inteiro, sem resto de imagem ou pino.
- Mapa não quadrado, com zoom → névoa e luzes continuam redondas e o clique cai no ponto certo.

---

### Task 1: Imagens pelo aplicativo

**Files:**
- Modify: `crates/cantinho-app/src/lib.rs`, `apps/desktop/src-tauri/src/main.rs`, `apps/desktop/src-tauri/tauri.conf.json` (CSP: `img-src 'self' data: blob:`), `apps/desktop/src/core/api.ts`, `apps/desktop/src/core/types.ts`
- Create: `apps/desktop/src/core/image.ts`
- Test: `crates/cantinho-app/tests/offline.rs`, `crates/cantinho-app/tests/network.rs`

**Interfaces:**
- Produces (Rust): `App::add_image(&mut self, bytes: &[u8], width: u16, height: u16) -> Result<ImageRef, Error>`; `App::image(&self, hash: &str) -> Option<Vec<u8>>`.
- Produces (janela): comando `add_image` com corpo cru (`tauri::ipc::Request`) e cabeçalhos `width`/`height`; comando `image { hash }` devolvendo `tauri::ipc::Response` (vazio se ainda não chegou).
- Produces (tela): tipos `ImageRef`, `Scene`, `Area`, `Light`, `Token`, `Asset`, `Character` em `types.ts`, e `View.scene: "away" | { here: Scene }`, `tokens`, `assets`, `characters`; `core.execute(campaign, command)` com o tipo `Command` (substitui `renameCampaign`/`removeMember` só se ficar mais curto); `shrink(file: File): Promise<{ bytes: Uint8Array; width: number; height: number }>` e `useImage(hash: string | undefined): string | undefined` (URL `blob:` em cache por hash; tenta de novo a cada estado novo enquanto faltar) em `image.ts`.

- [ ] **Step 1: Testes que falham** — `offline.rs::an_image_is_kept_and_read_back` (bytes `RIFF....WEBP`; `image(&hash) == Some(bytes)`; `add_image(b"nada", 1, 1) == Err(Error::Engine(ErrorCode::Invalid))`); `network.rs::a_player_receives_the_map_image` (mestre `add_image` + `set_scene` com a imagem; `until` o jogador ter `image(&hash) == Some(bytes)`).
- [ ] **Step 2:** `cargo test -p cantinho-app` → falha de compilação (`add_image` não existe).
- [ ] **Step 3:** Implementar no `App` repassando ao `Host` (e `flush`), os dois comandos e a parte da tela. `shrink`: canvas, lado máximo 4096, `image/webp` 0.85.
- [ ] **Step 4:** `cargo test -p cantinho-app` e `npm run build` em `apps/desktop` → passam.
- [ ] **Step 5:** Commit `feat(cantinho): imagens do mapa pelo aplicativo`.

### Task 2: Contas do tabuleiro

**Files:**
- Create: `apps/desktop/src/map/geometry.ts`, `apps/desktop/src/map/geometry.test.ts`

**Interfaces:**
- Produces:
  - `type Point = { x: number; y: number }; type Size = { width: number; height: number }`
  - `fitSize(view: Size, image: Size | null, fit: "contain" | "cover" | "stretch"): Size`
  - `toPercent(client: Point, box: { left; top; width; height }): Point` (preso a 0–100)
  - `clampZoom(z: number): number` (0.5 a 3)
  - `distance(a: Point, b: Point, aspect: number): number` (aspect = altura/largura)
  - `stroke(areas: Area[], at: Point, mode: "reveal" | "hide", radius: number, aspect: number): Area[]`
  - `farEnough(last: Point | undefined, at: Point, radius: number, aspect: number): boolean` (≥ metade do pincel)

- [ ] **Step 1: Testes que falham**
  - `fitSize({800,600}, {1600,800}, "contain")` = `{800,400}`; `"cover"` = `{1200,600}`; `"stretch"` e imagem `null` = `{800,600}`.
  - `toPercent({x:-10,y:300}, {left:0,top:0,width:200,height:600})` = `{x:0,y:50}`.
  - `clampZoom(9)` = 3; `clampZoom(0)` = 0.5.
  - `distance({0,0},{0,10},0.5)` = 5.
  - `stroke([], {10,10}, "reveal", 8, 1)` = `[{x:10,y:10,radius:8}]`; `"hide"` remove áreas com centro a até 8 e mantém as demais.
  - `farEnough(undefined, p, 10, 1)` true; a 4 de distância false; a 6 true.
- [ ] **Step 2:** `npm test` → falha. **Step 3:** implementar. **Step 4:** `npm test` → passa.
- [ ] **Step 5:** Commit `feat(cantinho): contas do tabuleiro`.

### Task 3: Tabuleiro (ver)

**Files:**
- Create: `apps/desktop/src/map/Board.tsx` (zoom, arrastar o fundo, camadas), `apps/desktop/src/map/Overlays.tsx` (névoa e brilhos em SVG com `viewBox="0 0 100 100*aspect"`)
- Modify: `apps/desktop/src/table/Table.tsx` (centro: `Board` quando há visão)

**Interfaces:**
- Consumes: Tasks 1 e 2.
- Produces: `Board({ state, view, run, tool }: { …; tool: Tool })`, com `type Tool = { kind: "move" } | { kind: "reveal" | "hide"; radius: number } | { kind: "light" }` exportado de `Board.tsx`.

Ordem das camadas, de baixo para cima: imagem e grade; cenários com `fog_affected`; pinos de criatura; névoa; cenários sem `fog_affected`; brilhos; marcadores de luz (mestre); pinos de herói; limite de movimento (mestre). Névoa do mestre a 50%, do jogador opaca; abre em `revealed`, nas luzes acesas e ao redor dos heróis (`token.vision ?? vision_radius`); com `vision: "individual"`, o jogador só usa os heróis que controla. Roda do mouse amplia mantendo o ponto sob o cursor; botões −, +, reenquadrar. `scene === "away"` → "Você está fora da cena atual".

- [ ] **Step 1:** Implementar. `npm run build` → passa.
- [ ] **Step 2:** Conferir em duas janelas reais, com a cena montada por comando: imagem chega ao jogador, círculos redondos em mapa 2:1, fora da cena não sobra nada.
- [ ] **Step 3:** Commit `feat(cantinho): mapa com névoa, luzes e zoom`.

### Task 4: Pinos

**Files:**
- Create: `apps/desktop/src/map/useDrag.ts`, `apps/desktop/src/map/Tokens.tsx` (pino, cartão do pino, "Colocar meu pino", novo pino de criatura)
- Modify: `apps/desktop/src/map/Board.tsx`

**Interfaces:**
- Produces: `useDrag(point: (e) => Point, drop: (id: string, at: Point) => Promise<unknown>)` → `{ moving?: { id; x; y }, bind(id) }`; usado também por cenários e luzes. A posição solta fica na tela até o `drop` terminar.

Arrastar → `move_token` (sem prender aos limites na tela). Clique sem arrastar abre o cartão: nome, quem controla, Fixar/Liberar (`lock_token`), Ocultar/Mostrar (mestre, `save_token`), Tirar (`delete_token`, com confirmação). Mestre: "Pino de criatura" (nome, cor, imagem opcional). Jogador sem pino: "Colocar meu pino" → se não controla personagem, `create_character { id, owner: null, name: <meu nome>, fields: {} }`; depois `save_token` herói.

- [ ] **Step 1:** Implementar; `npm run build` → passa.
- [ ] **Step 2:** Duas janelas: jogador coloca o pino e move; mestre vê; mestre fixa e o jogador não move; limite ligado segura o pino; sem conexão o pino volta e o aviso de fila aparece.
- [ ] **Step 3:** Commit `feat(cantinho): pinos no mapa`.

### Task 5: Cena, névoa e luzes

**Files:**
- Create: `apps/desktop/src/map/ScenePanel.tsx`, `apps/desktop/src/map/LightEditor.tsx`
- Modify: `apps/desktop/src/map/Board.tsx` (pincel, criar e arrastar luz), `apps/desktop/src/table/Table.tsx` (aba **Cena**, só para o mestre; painéis trocam pela barra; `tool` vive aqui)

**Interfaces:**
- Produces: `setScene(campaign: CampaignId, scene: Scene, change: Partial<Scene>)` em `core/api.ts` (comando `set_scene` com a cena inteira).

Painel: nome; imagem do mapa (enviar/tirar); ajuste (inteiro, preencher, esticar); grade e tamanho; névoa, visão (compartilhada/individual), alcance geral e por herói; ferramentas (mover, revelar, encobrir, tamanho do pincel) e "Cobrir tudo" com confirmação; limite de movimento (ligar e os quatro lados); quem está fora da cena; lista de luzes (ligar, editar, apagar) e "Colocar luz". O traço fica local e grava uma vez ao soltar. Controles deslizantes gravam ao soltar. Esc volta para "mover".

- [ ] **Step 1:** Implementar; `npm run build` e `npm test` → passam.
- [ ] **Step 2:** Duas janelas: enviar imagem; arquivo que não é imagem avisa e nada muda; pintar enquanto o jogador move um pino; criar, arrastar e apagar luz; tirar o jogador da cena e devolver.
- [ ] **Step 3:** Commit `feat(cantinho): o mestre prepara a cena`.

### Task 6: Cenários

**Files:**
- Create: `apps/desktop/src/map/AssetsSection.tsx`
- Modify: `apps/desktop/src/map/ScenePanel.tsx`, `apps/desktop/src/map/Board.tsx` (mestre arrasta cenário não travado), `README.md`, `apps/desktop/README.md`

Criar (nome, tipo, imagem, largura 2–60, rotação, camada 0–20, "ocultar sob a névoa"); cada linha: ocultar, travar, editar, apagar com confirmação. Gravação por `save_asset` / `delete_asset`. Ordem no mapa por `layer`.

- [ ] **Step 1:** Implementar; `npm run build` → passa.
- [ ] **Step 2:** Duas janelas, sem erros no console: cenário aparece no jogador, oculto não, some sob a névoa, arraste do mestre chega.
- [ ] **Step 3:** Verificação final: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; `npm test` e `npm run build`; a web (`npm test` na raiz) intocada.
- [ ] **Step 4:** Commit `feat(cantinho): cenários sobre o mapa`.
