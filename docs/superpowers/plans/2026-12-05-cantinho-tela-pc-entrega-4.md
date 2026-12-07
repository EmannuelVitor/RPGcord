# Tela do PC, entrega 4 (Preparação): plano

**Spec:** `docs/superpowers/specs/2026-12-05-cantinho-tela-pc-design.md` (§5.4, entrega 4)

Diário, notas, NPCs e preparar mesa (modelo de ficha e bestiário), e a ficha dos pinos de criatura.
Nenhuma regra em TypeScript; nenhuma dependência nova. Caminhos relativos a `cantinho/`.

## Tarefas (um commit cada, teste antes)

1. **Núcleo e aplicativo.** `Creature.image`; `App::save_note(campanha, nota)` e comando `save_note`.
2. **Gravações.** `core/api.ts`: a fila única passa a servir `editNote`, `editCreature`, `editNpc`,
   `editToken` e as exclusões (para uma edição atrasada não recriar o que foi apagado).
3. **Diário e notas.** `prep/JournalPanel`, `prep/NotesPanel`.
4. **NPCs** (mestre). `prep/NpcPanel`: busca, lista e edição campo a campo.
5. **Preparar mesa** (mestre). `prep/PreparePanel`: modelo de ficha (sai da aba Ficha) e bestiário,
   com `prep/MonsterSheetEditor` e "Pôr no mapa".
6. **Pinos de criatura.** Mestre edita a ficha e o que é revelado no cartão do pino;
   `prep/MonsterCards` na iniciativa mostra a cada um o que a visão dele traz.

## Escolhas

- "Criaturas" fica dentro de Preparar mesa, como no original; "Preparar cena" já é a aba Cena.
- O jogador vê o revelado pela iniciativa. No mapa o pino continua inerte, para não denunciar a névoa.
- Cada campo grava ao sair dele. Sem botão de salvar.
- NPC sem imagem (o núcleo não tem). A imagem da criatura fica só no PC do mestre até virar pino,
  e não vai na cópia de segurança.

## Conferência

`fmt`, `clippy`, `cargo test`, `npm run build`, `npm test` e duas janelas reais.
