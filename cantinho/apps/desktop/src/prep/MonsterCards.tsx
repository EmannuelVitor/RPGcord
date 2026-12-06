// Os inimigos na ordem de iniciativa, com o que a visão de cada um traz. No mapa o pino do jogador
// continua inerte, para não denunciar o que a névoa cobre.
import type { View } from "../core/types";
import { Bar } from "../game/Bar";
import { isGm } from "../map/pieces";
import { LISTS } from "./monsters";

export function MonsterCards({ view }: { view: View }) {
  const gm = isGm(view);
  const cards = view.initiative.entries.flatMap((entry) => {
    const token = entry.token ? view.tokens[entry.token] : undefined;
    if (!token || !("monster" in token.kind)) return [];
    const { name, sheet, revealed = [] } = token.kind.monster;
    if (!sheet || (!gm && !revealed.length)) return [];
    const sees = (key: string) => gm || revealed.includes(key);
    return [{ id: token.id, name, sheet, sees }];
  });
  if (!cards.length) return null;
  return (
    <section className="flex flex-col gap-2">
      <h3 className="text-heading">Inimigos</h3>
      {cards.map(({ id, name, sheet, sees }) => (
        <article key={id} className="flex flex-col gap-2 rounded-card border border-line bg-surface-elevated p-3">
          <header className="flex justify-between gap-2">
            <strong className="min-w-0 truncate">{name}</strong>
            {sees("level") && <span className="text-ink-dim">Nível {sheet.level}</span>}
          </header>
          {sees("health") && (
            <div>
              <p className="text-ink-dim">
                Vida {sheet.hp}/{sheet.maxHp}
              </p>
              <Bar value={{ current: sheet.hp, max: sheet.maxHp }} />
            </div>
          )}
          {LISTS.filter(({ key }) => sheet[key].length).map(({ key, title }) => (
            <div key={key}>
              <h4 className="text-ink-faint">{title}</h4>
              {sheet[key].map((detail) => (
                <p key={detail.id} className="whitespace-pre-wrap break-words">
                  <span className="text-ink-dim">{detail.label}:</span> {detail.value}
                </p>
              ))}
            </div>
          ))}
        </article>
      ))}
    </section>
  );
}
