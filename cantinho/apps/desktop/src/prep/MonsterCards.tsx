import { Heart, Skull } from "lucide-react";
import type { View } from "../core/types";
import { Bar } from "../game/Bar";
import { isGm } from "../map/pieces";
import { LISTS } from "./monsters";

/** Fichas na ordem da iniciativa. A visão do jogador só traz os detalhes revelados. */
export function MonsterCards({ view }: { view: View }) {
  const gm = isGm(view);
  const cards = view.initiative.entries.flatMap((entry) => {
    const token = entry.token ? view.tokens[entry.token] : undefined;
    if (!token || !("monster" in token.kind)) return [];
    const { name, sheet, revealed = [] } = token.kind.monster;
    if (!sheet || (!gm && !revealed.length)) return [];
    const sees = (key: string) => gm || revealed.includes(key);
    return [{ id: entry.id, name, sheet, sees, color: token.color }];
  });
  if (!cards.length) return null;
  return (
    <section className="flex flex-col gap-2">
      <h3 className="section-title"><Skull size={17} /> Inimigos</h3>
      {cards.map(({ id, name, sheet, sees, color }) => (
        <article key={id} className="panel-block flex flex-col gap-3">
          <header className="flex items-center gap-2">
            <span aria-hidden className="size-2.5 shrink-0 rounded-full ring-1 ring-ink/25" style={{ backgroundColor: color }} />
            <strong className="min-w-0 flex-1 truncate font-display text-base" title={name}>{name}</strong>
            {sees("level") && <span className="rounded bg-accent-soft px-2 py-0.5 text-xs text-accent">Nível {sheet.level}</span>}
          </header>
          {sees("health") && (
            <div className="flex flex-col gap-1">
              <p className="flex flex-wrap items-center gap-1.5 text-body-sm text-ink-dim">
                <Heart size={14} className="text-danger" /> Vida
                <span className="ml-auto font-mono text-ink">{sheet.hp} / {sheet.maxHp}</span>
              </p>
              <Bar value={{ current: sheet.hp, max: sheet.maxHp }} />
            </div>
          )}
          {LISTS.filter(({ key }) => sheet[key].length).map(({ key, title }) => (
            <div key={key} className="border-t border-line pt-2">
              <h4 className="eyebrow mb-1 text-accent">{title}</h4>
              <dl className="flex flex-col gap-2 [overflow-wrap:anywhere]">
                {sheet[key].map((detail) => (
                  <div key={detail.id}>
                    <dt className="font-medium">{detail.label}</dt>
                    <dd className="whitespace-pre-wrap text-body-sm text-ink-dim">{detail.value}</dd>
                  </div>
                ))}
              </dl>
            </div>
          ))}
        </article>
      ))}
    </section>
  );
}
