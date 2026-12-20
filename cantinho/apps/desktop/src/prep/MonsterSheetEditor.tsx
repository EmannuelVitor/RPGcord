// A ficha da criatura aparece tanto no bestiário quanto no cartão do mapa.
import { Eye, EyeOff, HeartPulse, Plus, Shield, Sparkles, Trash2, Zap } from "lucide-react";
import { newId } from "../core/api";
import type { Detail, DetailList, MonsterSheet } from "../core/types";
import { Bar } from "../game/Bar";
import { IconButton } from "../ui/Button";
import { Commit, CommitArea } from "../ui/Commit";
import { LISTS } from "./monsters";

type Props = {
  sheet: MonsterSheet;
  onChange: (change: (now: MonsterSheet) => MonsterSheet) => Promise<unknown>;
  /** Só nos pinos. */
  reveal?: { keys: string[]; toggle: (key: string) => void };
};

const ICONS = { attributes: Shield, weaknesses: Zap, abilities: Sparkles };

export function MonsterSheetEditor({ sheet, onChange, reveal }: Props) {
  const eye = (key: string, what: string) => {
    if (!reveal) return null;
    const shown = reveal.keys.includes(key);
    return (
      <IconButton
        label={`${shown ? "Ocultar" : "Revelar"} ${what}`}
        className={`mb-1 ${shown ? "bg-selected text-accent" : "bg-bg/60"}`}
        aria-pressed={shown} title={shown ? "Os jogadores veem" : "Oculto dos jogadores"} onClick={() => reveal.toggle(key)}
      >
        {shown ? <Eye size={16} /> : <EyeOff size={16} />}
      </IconButton>
    );
  };
  const number = (key: "level" | "hp" | "maxHp", label: string) => (
    <Commit label={label} aria-label={key === "maxHp" ? "Vida máxima" : label} type="number" className="w-full px-1 font-mono" value={sheet[key]}
      onCommit={(v) => onChange((now) => ({ ...now, [key]: Math.trunc(+v) || 0 }))} />
  );
  const list = (key: DetailList, change: (now: Detail[]) => Detail[]) => onChange((now) => ({ ...now, [key]: change(now[key]) }));

  return (
    <div className="flex min-w-0 flex-col gap-3">
      <div className="flex flex-col gap-2.5">
        <h3 className="section-title"><HeartPulse size={17} /> Nível e vida</h3>
        {reveal && <p className="text-body-sm text-ink-dim">O olho aberto indica o que os jogadores veem na iniciativa.</p>}
        <div className={`grid items-end gap-2 ${reveal ? "grid-cols-[1fr_1fr_auto]" : "grid-cols-3"}`}>
          <div className={reveal ? "col-span-2 min-w-0" : "min-w-0"}>{number("level", "Nível")}</div>
          {eye("level", "o nível")}
          {number("hp", "Vida atual")}
          {number("maxHp", "Máxima")}
          {eye("health", "a vida")}
        </div>
        <Bar value={{ current: sheet.hp, max: sheet.maxHp }} />
      </div>
      {LISTS.map(({ key, prefix, title, one }) => {
        const Icon = ICONS[key];
        return (
          <section key={key} className="flex flex-col gap-2 border-t border-line pt-2.5">
            <header className="flex items-center justify-between gap-2">
              <h4 className="section-title"><Icon size={16} /> {title} <span className="text-body-sm text-ink-faint">{sheet[key].length}</span></h4>
              <IconButton label={`Adicionar em ${title}`} className="bg-selected text-accent"
                onClick={() => void list(key, (now) => [...now, { id: newId(), label: one, value: "" }])}>
                <Plus size={17} />
              </IconButton>
            </header>
            {sheet[key].map((detail) => {
              const set = (patch: Partial<Detail>) => list(key, (now) => now.map((d) => (d.id === detail.id ? { ...d, ...patch } : d)));
              return (
                <article key={detail.id} className="flex flex-col gap-1.5 rounded-card border border-line bg-bg/50 p-2">
                  <div className="flex items-end gap-1">
                    <div className="min-w-0 flex-1">
                      <Commit label="" aria-label={`Nome em ${title}`} className="w-full" value={detail.label} maxLength={80} onCommit={(label) => set({ label })} />
                    </div>
                    {eye(`${prefix}:${detail.id}`, detail.label)}
                    <IconButton label={`Tirar ${detail.label}`} className="mb-1" danger onClick={() => void list(key, (now) => now.filter((d) => d.id !== detail.id))}>
                      <Trash2 size={15} />
                    </IconButton>
                  </div>
                  <CommitArea label="" aria-label={`Descrição de ${detail.label}`} placeholder="Descrição" rows={2} value={detail.value} maxLength={2000} onCommit={(value) => set({ value })} />
                </article>
              );
            })}
          </section>
        );
      })}
    </div>
  );
}
