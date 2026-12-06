// A ficha de uma criatura, no bestiário ou num pino. Os limites são do Rust.
import { Eye, EyeOff, Plus, Trash2 } from "lucide-react";
import { newId } from "../core/api";
import type { Detail, DetailList, MonsterSheet } from "../core/types";
import { Button } from "../ui/Button";
import { Commit, CommitArea } from "../ui/Commit";
import { LISTS } from "./monsters";

type Props = {
  sheet: MonsterSheet;
  /** A mudança se calcula sobre a ficha que estiver gravada na hora. */
  onChange: (change: (now: MonsterSheet) => MonsterSheet) => Promise<unknown>;
  /** Só nos pinos: o que os jogadores veem. */
  reveal?: { keys: string[]; toggle: (key: string) => void };
};

export function MonsterSheetEditor({ sheet, onChange, reveal }: Props) {
  const eye = (key: string, what: string) => {
    if (!reveal) return null;
    const shown = reveal.keys.includes(key);
    return (
      <Button tone={shown ? "primary" : "quiet"} aria-label={`${shown ? "Ocultar" : "Revelar"} ${what}`} aria-pressed={shown} title={shown ? "Os jogadores veem" : "Oculto dos jogadores"} onClick={() => reveal.toggle(key)}>
        {shown ? <Eye size={14} /> : <EyeOff size={14} />}
      </Button>
    );
  };
  const number = (key: "level" | "hp" | "maxHp", label: string) => (
    <Commit label={label} type="number" value={sheet[key]} onCommit={(v) => onChange((now) => ({ ...now, [key]: Math.trunc(+v) || 0 }))} />
  );
  const list = (key: DetailList, change: (now: Detail[]) => Detail[]) => onChange((now) => ({ ...now, [key]: change(now[key]) }));

  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-end gap-2">
        {number("level", "Nível")}
        {eye("level", "o nível")}
      </div>
      <div className="flex items-end gap-2">
        {number("hp", "Vida atual")}
        {number("maxHp", "Vida máxima")}
        {eye("health", "a vida")}
      </div>
      {LISTS.map(({ key, prefix, title, one }) => (
        <section key={key} className="flex flex-col gap-2">
          <header className="flex items-center justify-between">
            <h4 className="text-heading">{title}</h4>
            <Button aria-label={`Adicionar em ${title}`} onClick={() => void list(key, (now) => [...now, { id: newId(), label: one, value: "" }])}>
              <Plus size={14} /> Adicionar
            </Button>
          </header>
          {sheet[key].map((detail) => {
            const set = (patch: Partial<Detail>) => list(key, (now) => now.map((d) => (d.id === detail.id ? { ...d, ...patch } : d)));
            return (
              <article key={detail.id} className="flex flex-col gap-1 rounded-card border border-line p-2">
                <div className="flex items-end gap-1">
                  <div className="min-w-0 flex-1">
                    <Commit label="" aria-label={`Nome em ${title}`} className="w-full" value={detail.label} maxLength={80} onCommit={(label) => set({ label })} />
                  </div>
                  {eye(`${prefix}:${detail.id}`, detail.label)}
                  <Button aria-label={`Tirar ${detail.label}`} onClick={() => void list(key, (now) => now.filter((d) => d.id !== detail.id))}>
                    <Trash2 size={14} />
                  </Button>
                </div>
                <CommitArea label="" aria-label={`Descrição de ${detail.label}`} rows={2} value={detail.value} maxLength={2000} onCommit={(value) => set({ value })} />
              </article>
            );
          })}
        </section>
      ))}
    </div>
  );
}
