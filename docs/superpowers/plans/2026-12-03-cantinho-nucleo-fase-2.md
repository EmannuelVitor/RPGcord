# Cantinho do RPG da Yoru: núcleo, fase 2. Plano

**Spec:** `docs/superpowers/specs/2026-11-30-cantinho-nucleo-design.md` (aprovado). Branch `cantinho/fase-2`,
sobre a `cantinho/nucleo-rust` (PR 10). Execução na própria sessão, com teste antes do código.

**Entrega:** iniciativa, diário, bestiário, NPCs, notas e cópia de segurança no núcleo e no host.

## Decisões deste plano

- Arquivos gravados na fase 1 continuam abrindo (campos novos têm padrão).
- `MAX_MESSAGE_BYTES` sobe de 8 para 16 MiB, porque diário e notas compartilhadas entram na visão.
- **Iniciativa** (só o mestre muda, todos veem): até 100 entradas, nome 80, valor preso a ±9999; o núcleo
  ordena por valor decrescente e depois por nome sem diferenciar maiúsculas; o turno ativo é o ID da
  entrada; avançar e voltar como em `lib/initiative.ts`.
- **Diário** (só o mestre muda, todos veem): texto até 20000.
- **Bestiário e NPCs** são só do mestre e **não fazem parte da visão** enviada pela rede: o host os entrega
  em `Snapshot::secrets`. Limites de `lib/creature.ts`, `lib/monster-sheet.ts` e `saveNpc`; até 200 de
  cada; etiqueta 40. Pino de criatura, revelação e imagens ficam na fase 3.
- **Notas:** uma por pessoa, até 20000. Sem compartilhar, não sai do aparelho. Compartilhada, vai ao mestre
  num comando `publish_note` com número de sequência; sequência igual ou menor que a última é ignorada,
  para uma publicação atrasada não desfazer o recolhimento. O recolhimento vai sem o texto. Publicações
  ainda na fila são descartadas quando a nota muda. Quem recebe vê só o texto, não a lista de
  destinatários. O mestre vê a nota de outro apenas se ela foi compartilhada com ele. `execute` recusa
  `publish_note`: o caminho é `save_note`.
- **Cópia de segurança:** só o mestre exporta e restaura, com a mesma identidade. Substituir uma campanha
  existente exige pedido explícito. A revisão restaurada fica acima da copiada, da atual e do horário em
  milissegundos, para os jogadores a aceitarem; todos recebem a visão inteira. O arquivo **não é cifrado**
  e contém os segredos do mestre.

## Tarefas

1. Iniciativa e diário: comandos, permissões, visão e diferenças.
2. Bestiário e NPCs: tipos, limpeza, comandos, `Snapshot::secrets`; teste de vazamento.
3. Notas: tipos, comando, visão, estado local na réplica e na autoridade, `Host::save_note`;
   testes de que o texto não compartilhado não aparece em mensagem alguma e de ordem trocada.
4. Cópia de segurança: `export_backup`, `restore_backup`; arquivo adulterado ou de outra identidade é
   recusado; jogadores convergem depois da restauração.
5. Revisão, README, `cargo fmt --check`, `clippy -D warnings`, `cargo test`.
