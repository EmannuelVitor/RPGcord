# Cantinho Android: preparação do mestre

Leva para o Android o que falta de `apps/desktop/src` (`map/`, `prep/`, `game/TemplateEditor.tsx`, `table/`, `home/`). Sete entregas, da mais útil na mesa à menos, cada uma usável sozinha.

**Núcleo e ponte não mudam.** `execute`, `catalog`, `setName`, `addImage` e `templateFile` já existem, e `snapshot.secrets` (criaturas e NPCs, só do mestre) já vem no estado. Sem dependência nova.

Caminhos relativos a `cantinho/apps/android/app/src/`; os `.kt` ficam em `main/kotlin/app/cantinho/`.

## Para todas

- Mesmo padrão do plano de jogo: leitura do JSON num arquivo sem Compose, uma tela por painel, `CommitField` para texto.
- Escrita: `change` quando o comando depende do que está gravado, `execute` quando não. A fila `writes` já serializa tudo, inclusive exclusões. Na entrega 1, `change` passa a entregar o `snapshot` (precisa de `secrets`), não só a `view`.
- Cena sempre via um único `setScene(view, mudança)` (o de `core/api.ts`), que `setMapImage` passa a usar.
- Cor: uma fileira de cores prontas (um composable só); sem seletor livre.

## Entrega 1: pinos

- Criar `Pins.kt` (cartão, comandos) e `PinScreen.kt` (cartão, "Pino de criatura"), `MonsterSheet.kt` (editor com olho de revelar; usado de novo na entrega 4).
- Alterar `Board.kt`, `Geometry.kt` (toque acha o pino mesmo fixo; hoje `grab` só acha os móveis), `MapScreen.kt`, `CantinhoViewModel.kt`.
- Toque sem arraste abre o cartão (folha embaixo no celular, painel no tablet). Pino de criatura continua inerte para jogador.
- Comandos: `save_token` (criar, com `addImage` opcional; ocultar; ficha e `revealed`), `lock_token`, `delete_token` (com confirmação). Jogador sem pino: "Colocar meu pino" (`create_character` se faltar, depois `save_token`).
- **Emulador (`semear`):** abrir o Lobo, baixar a vida, revelar um atributo, ocultar, fixar, tirar; criar pino com imagem. Como jogador (`mesa -- mestre`): tirar e recolocar o próprio pino; tocar no Lobo não abre nada.

## Entrega 2: névoa e quem está na cena

- Criar `Tools.kt` (ferramenta atual, traço, barra flutuante). Alterar `SceneScreen.kt`, `MapScreen.kt`, `Geometry.kt` (`stroke`, `farEnough`).
- Escolher Revelar ou Encobrir fecha o painel no celular; barra no mapa com Mover, Revelar, Encobrir e tamanho. Um dedo pinta, dois dão zoom e cancelam o traço. Grava uma vez, ao soltar.
- Comandos: `set_scene` (`fog`, `revealed`, "Cobrir tudo" com confirmação, `vision`, `vision_radius`, `excluded`), `save_token` (`vision` por herói, ou "Geral").
- **Emulador:** pintar, encobrir, cobrir tudo; tirar o jogador da cena e ver, no outro lado, "fora da cena".

## Entrega 3: ajustes da cena e luzes

- Criar `Lights.kt`. Alterar `SceneScreen.kt`, `Tools.kt`, `Board.kt` (hoje só lê luzes acesas e sem `id`/`name`; falta `bounds`), `MapScreen.kt` (marcador de luz e tracejado dos limites, só mestre).
- Cena: `name`, `fit`, `grid`, `grid_size`, `bounds` (quatro números). Luzes: colocar com um toque, editar com prévia, acender, apagar. Arrastar o marcador move, como no PC.
- Cenários existentes: só listar, ocultar e travar (`save_asset`).
- **Emulador:** renomear a cena, trocar o ajuste, ligar limites e ver o jogador preso neles; mover e apagar a Fogueira; ocultar o Baú. Girar com o editor de luz aberto mantém o rascunho.

## Entrega 4: bestiário

- Criar `Bestiary.kt`, `BestiaryScreen.kt`, `Roster.kt` (busca e lista; usado nos NPCs). Alterar `Board.kt`, `MapScreen.kt` (botão "Preparar", só com `secrets`).
- Comandos: `save_creature`, `delete_creature`, "Pôr no mapa" (`save_token` a partir da criatura gravada agora).
- **Emulador:** criar criatura com ficha e imagem, buscar, pôr no mapa, apagar a criatura e ver que o pino fica.

## Entrega 5: diário e NPCs

- Criar `Journal.kt`, `JournalScreen.kt`, `Npcs.kt`, `NpcScreen.kt`. Alterar `Board.kt`, `MapScreen.kt`.
- Comandos: `set_journal` (mestre; jogador só lê), `save_npc`, `delete_npc`.
- **Emulador:** mestre escreve o diário e cria um NPC com tags; jogador lê o diário e não vê "NPCs".

## Entrega 6: nomes e descrição

- Alterar `HomeScreen.kt` (trocar meu nome; descrição ao criar), `CantinhoViewModel.kt` (`createCampaign` com descrição), `TableScreen.kt` (renomear e descrever), `MapScreen.kt` (mostrar a descrição).
- Comandos: `setName`, `createCampaign`, `rename_campaign`.
- **Emulador:** trocar o nome, criar com descrição, renomear e ver no outro lado.

## Entrega 7: modelos prontos e importação

- Criar `TemplateScreen.kt` (dentro de "Preparar"); mover para lá o "Exportar" de `TableScreen.kt`.
- Presets de `Core.catalog()`; importar lê o arquivo (`Files.read`) e manda o JSON sem interpretar. Ambos confirmam antes de substituir.
- Comandos: `apply_preset`, `set_template`.
- **Emulador:** aplicar um preset, exportar, aplicar outro, importar o exportado; arquivo que não é JSON mostra erro e nada muda.

## Só no PC (recomendação)

- **Editor de campos do modelo de ficha:** formulário longo, com reordenação, fórmulas e limites. No celular, preset e importação bastam.
- **Criar, editar (tamanho, rotação, camada, imagem) e arrastar cenários:** é montagem de mapa e pede precisão. No celular ficam ocultar, travar e ver.
- **Cor livre** (as cores prontas cobrem) e alargar o painel.
- `ambient_light` e `initials` existem no núcleo, mas o PC não os mostra: não fazer.

## Repetições em Kotlin

Só para esconder ou travar botões, como no PC (quem decide é o núcleo):

| Condição | Serve para | PC |
|---|---|---|
| `you == gm` | Cena, Preparar, ocultar pino, ficha do pino, editar diário e nomes | `isGm`, `item.is_gm` |
| `secrets` presente | bestiário e NPCs | `Table.tsx` |
| mestre ou pino meu | fixar e tirar | `TokenCard` |
| não tenho pino | "Colocar meu pino" | `AddToken` |

Duplicações que não são permissão, a manter iguais ao PC (e cobertas por teste):

- Contas do pincel (`geometry.ts`: `stroke`, `farEnough`).
- Valores iniciais de pino e luz (`pieces.ts`, `lights.ts`).
- Prefixos `attribute:`, `weakness:`, `ability:` (`prep/monsters.ts`, que já repete `bestiary.rs`).
- Faixas dos controles deslizantes (3 a 45 etc.), que repetem os cortes de `map.rs`.
- Conversão para inteiro em grade, nível e vida: o núcleo recusa decimal.

Nenhuma validação de texto, limite de quantidade ou permissão nova.

## Testes

- Unitários em `test/kotlin/app/cantinho/`, um por arquivo de leitura (`PinsTest`, `ToolsTest`, `LightsTest`, `BestiaryTest`, `NpcsTest`): JSON lido, JSON dos comandos (a mudança preserva o resto da cena, pino ou criatura), condições da tabela, pincel com os casos de `geometry.test.ts`.
- `FlowTest.kt`: uma asserção por entrega, em celular e tablet.
- Por entrega: `./gradlew testDebugUnitTest connectedDebugAndroidTest` e o roteiro "Emulador". Sem `cargo test`: o Rust não muda (dado novo de teste, se faltar, só em `examples/comum/mod.rs`).

## Decisões do dono

1. Confirmar o que fica só no PC, em especial o editor de campos e a criação de cenários.
2. Cores prontas em vez de seletor livre.
3. A ordem: pinos e névoa primeiro (uso durante a sessão), preparação depois.
