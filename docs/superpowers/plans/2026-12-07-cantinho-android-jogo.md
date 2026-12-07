# Cantinho Android: jogo (fichas, dados, iniciativa)

Leva para o Android o que `apps/desktop/src/game/` faz na mesa. Três entregas, cada uma usável.

**Núcleo e ponte não mudam.** `Core.execute`, `Core.catalog` e `Core.state` já existem. O Kotlin lê a visão e manda o mesmo JSON do PC. Sem dependência nova.

Fora do escopo: editor e escolha de modelo de ficha (`TemplateEditor`, presets), diário, NPCs, criaturas, preparar.

Caminhos abaixo relativos a `cantinho/apps/android/app/src/`; os `.kt` ficam em `main/kotlin/app/cantinho/`.

## Para as três

- **Celular e tablet:** o mesmo esquema de `MapScreen.kt`: no celular o painel toma a tela e "Voltar" volta ao mapa; no tablet fica nos 340 dp ao lado. Um arquivo de tela por painel. Os botões Mesa, Cena, Notas, Ficha, Dados e Iniciativa não cabem ao lado do título no celular: passam para uma segunda linha com rolagem horizontal.
- **Dados da tela:** cada área tem um arquivo de leitura do JSON, sem Compose (como `Notes.kt`), e entra em `Board` no `parseBoard`. Os três painéis só aparecem com `board != null`; valem mesmo para quem está fora da cena.
- **Escrita:** a fila `writes` do `CantinhoViewModel` já grava uma coisa por vez. Um único método novo, `change(campaign) { view -> comando }`, relê o estado e monta o comando sobre o que está gravado agora (o `rewrite` de `core/api.ts`). Comandos que não dependem da visão vão por `model.ask`.

## Entrega 1: dados

Vai primeiro por ser a menor e criar a barra de painéis.

- Criar `Dice.kt` (leitura de `rolls`, fórmula, nome de quem rolou, como `rolls.ts`; barras de status do meu personagem) e `DiceScreen.kt`.
- Alterar `Board.kt`, `MapScreen.kt` (segunda linha de botões, painel "dados"), `MainActivity.kt`.
- Comandos: `roll {spec:{sides,quantity,modifier,mode}}` e `delete_roll {id}`. Faces vêm de `Core.catalog()`, não de lista em Kotlin. Limites quem ajusta é o núcleo.
- Botão "Rolar" desligado até a resposta. Histórico do mais novo ao mais antigo, em `LazyColumn` (até 200).
- **Offline:** a rolagem não aparece no histórico (quem sorteia é o mestre); mostrar "Rolagens aguardando o mestre: N", contando `pending` com `type == "roll"`.

**No emulador:** mestre no emulador rola e apaga; como jogador (`--example mesa -- mestre`), "Desconectar", rolar duas vezes, ver o aviso, "Reconectar" e ver as duas no histórico.

## Entrega 2: fichas

- Criar `Sheets.kt` (modelo, personagens, membros, qual ficha mostrar como em `sheets.ts`), `SheetScreen.kt` e `Commit.kt`: o rascunho que hoje está em `MyNote` (`NotesScreen.kt`), que passa a usá-lo.
- Alterar `Board.kt`, `MapScreen.kt`, `CantinhoViewModel.kt` (`change`; `setMapImage` passa a usá-lo), `NotesScreen.kt`.
- Campos: `text`, `richtext`, `number`, `counter` (com − e +), `status` (atual, máximo, barra), `checkbox`, agrupados nas quatro categorias; fórmula só como texto.
- Comandos: `create_character` (id de 32 hex, `owner: null`), `update_character` (só o campo mudado, ou só o nome), `delete_character` (com confirmação), `link_character` (mestre, "Quem joga").
- Cuidados: o rascunho é guardado por personagem e campo; a lista é `Column` rolável (numa `LazyColumn` o campo seria descartado ao rolar); grava ao sair do campo, do painel e do app.
- **Offline:** o núcleo já devolve a visão com as criações e edições pendentes aplicadas. A tela só mostra "Há mudanças na ficha aguardando o mestre" quando `pending` tem `create_character` ou `update_character`. Apagar não é antecipado: a ficha fica até o mestre confirmar (como no PC).

**No emulador:** jogador cria a ficha, edita um campo de cada tipo, vê a ficha alheia travada; desconectado, edita e toca + duas vezes (valor soma 2), reconecta e o aviso some. Girar a tela no meio da digitação mantém o texto.

## Entrega 3: iniciativa

- Criar `Initiative.kt` (ordem, vez, rodada, cartões de inimigo) e `InitiativeScreen.kt`.
- Alterar `Board.kt`, `MapScreen.kt`.
- Comandos, só do mestre: `set_initiative` (valor, tirar, adicionar pino ou avulso, limpar; sempre via `change`), `advance_initiative {forward}`, `roll_initiative`. Confirmar antes de limpar e de rolar sobre uma ordem existente. Quem ordena e passa a vez é o núcleo.
- Inclui os cartões "Inimigos" de `prep/MonsterCards.tsx`, que fazem parte do painel no PC.
- **Offline:** nada a mostrar; o jogador só lê, e o mestre nunca tem pendência. A ordem é a última recebida.

**No emulador:** como mestre (dados do `semear`), rolar todos, avançar, voltar, editar um valor, limpar. Como jogador, o pino oculto não aparece na ordem.

## Regras repetidas em Kotlin (só para esconder ou travar botões, iguais às do PC)

| Condição | Serve para | PC | Quem decide |
|---|---|---|---|
| `you == gm` | apagar rolagem, controles de iniciativa, "Quem joga" | `isGm` | `command.rs` |
| mestre ou `you in controllers` | editar a ficha | `SheetPanel` | idem |
| mestre ou `owner == you` | apagar a ficha | `SheetPanel` | idem |
| mestre ou não sou dono de nenhuma | botão de criar ficha | `SheetPanel` | idem |
| mestre ou `level`/`health` em `revealed` | mostrar nível e vida do inimigo | `MonsterCards` | o núcleo já apaga o resto da ficha |

Nenhuma outra. Sem validação de limites, sorteio, ordenação ou cálculo de fórmula em Kotlin. `Token.mine` (mapa) já existe e não serve para a ficha: edição olha só `controllers`.

## Testes

- Unitários em `test/kotlin/app/cantinho/`: `DiceTest`, `SheetsTest`, `InitiativeTest`, só para a leitura do JSON, a fórmula, a ficha escolhida, as condições da tabela e o JSON dos comandos montados.
- `androidTest/.../FlowTest.kt`: estender o caminho do mestre com uma asserção por entrega (rolar; criar ficha; adicionar à ordem), em celular e tablet.
- Por entrega: `./gradlew testDebugUnitTest connectedDebugAndroidTest` e o roteiro "No emulador". `cargo test` não é preciso, o Rust não muda.
- Se o `semear` não trouxer um campo ou inimigo com ficha para o roteiro, ajustar só `crates/cantinho-android/examples/comum/mod.rs` (dado de teste).

## Decisão do dono

1. **Recusa silenciosa:** se o mestre recusar uma mudança feita offline (ficha cheia, apagada ou sem permissão), ela some sem aviso, no PC e no Android: `App::state` descarta o evento `CommandDone` com o erro. Este plano mantém como está. Avisar exigiria mudar `cantinho-app` para entregar essas recusas no estado, para as duas telas.
2. **Modelo de ficha no celular** (escolher preset ou editar): fica fora; entraria numa entrega 4 ou junto com "preparar".
