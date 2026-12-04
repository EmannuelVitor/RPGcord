# Cantinho do RPG da Yoru: núcleo, fase 3 (mapa). Plano

**Spec:** `docs/superpowers/specs/2026-11-30-cantinho-nucleo-design.md`, seções 5.3 e 5.5.
**Pedido do responsável:** o caminho mais fácil de manter, sem redundância nem excesso de engenharia,
com commits bem divididos.

## Decisões

- Dois módulos: `map.rs` (cena e referência de imagem) e `pieces.rs` (pinos e cenários). Referência: `lib/types.ts`, `hooks/useGameSession.ts`,
  `lib/monster-sheet.ts`, `lib/scene-presence.ts`.
- A cena é gravada inteira (`set_scene`): névoa, luzes, limites e presença não ganham comandos próprios.
- Pino de herói só aponta para o personagem. Nome e quem controla vêm dele, sem cópia.
- Pino de criatura guarda a própria ficha e o que foi revelado. O jogador recebe o mesmo tipo, com o
  que está oculto zerado.
- Quem está fora da cena não recebe cena, pinos nem cenários. Pino ou cenário oculto não é enviado, e a
  entrada de iniciativa ligada a um pino oculto também não.
- Jogador: coloca o pino de um personagem que controla (um por personagem), move dentro dos limites,
  trava e remove. Pino travado só o mestre move; só ele ou quem travou destrava.
- Limites: 100 pinos, 100 cenários, 40 luzes, 240 áreas reveladas, ficha de pino até 16 KB.
- As diferenças de visão passam a usar um tipo só (`Changes`) para personagens, pinos e cenários.

## Entregas (um commit cada)

1. Diferenças de visão com um tipo só.
2. Cena.
3. Pinos e cenários.
4. Restauração, tamanho máximo e documentação.

**Fora desta leva:** os bytes das imagens (gravar por hash e transferir), que vêm a seguir; a cena já
guarda a referência.
