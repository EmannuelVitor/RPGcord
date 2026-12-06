# Tela do PC, entrega 3 (Jogo): plano

**Spec:** `docs/superpowers/specs/2026-12-05-cantinho-tela-pc-design.md` (§5.4, entrega 3)

Fichas e modelos de ficha, dados com histórico e iniciativa, nas abas já reservadas da mesa.
Nenhuma regra em TypeScript; nenhuma dependência nova. Caminhos relativos a `cantinho/`.

## Tarefas (um commit cada, teste antes)

1. **Núcleo.** `Command::RollInitiative` (mestre: 1d20 para cada pino, já começa o combate); tirar da
   ordem quem está com o turno passa a vez ao seguinte (`Initiative::replaced_by`);
   `view::expect(view, pendentes)` aplica à visão o que ainda aguarda o mestre (criar e editar ficha)
   e preenche os valores iniciais dos campos; `dice::DICE` público.
2. **Aplicativo.** `App::state` passa a visão por `expect`; `catalog()` com dados e modelos prontos;
   janela: comandos `catalog` e `export_template` (diálogo de salvar).
3. **Fichas.** `core/api.ts`: fila única de gravações, `editSheet(campanha, personagem, campo, mudança)`.
   `ui/Commit`: não apaga o que se digita; versão em área de texto. `game/SheetPanel`, `game/SheetField`.
4. **Modelo de ficha** (mestre). `game/TemplateEditor`: modelos prontos, campos, importar e exportar JSON.
5. **Dados.** `game/DicePanel`: rolar, barras de status do meu personagem, histórico; mestre apaga.
6. **Iniciativa.** `game/InitiativePanel`; `setInitiative(campanha, mudança)` na fila.

## Escolhas

- O jogador vê na ficha o que enviou e ainda não foi confirmado (conta feita no Rust), para que
  cliques seguidos e edições sem conexão não se atropelem.
- Mestre escolhe quem joga cada ficha; o jogador só cria a própria.
- Texto rico é texto simples, sem a barra de formatação do original. Fichas sem imagem (o núcleo não tem).
- O rascunho do modelo só vale com o editor aberto.
- Fichas de monstro na iniciativa ficam para a entrega 4.

## Conferência

`fmt`, `clippy`, `cargo test`, `npm run build`, `npm test` e duas janelas reais.
