import { Dices, History, Minus, Plus, Trash2, UserRound } from "lucide-react";
import { useState } from "react";
import { core, type Run } from "../core/api";
import type { RollMode, Snapshot, View } from "../core/types";
import { isGm } from "../map/pieces";
import { Button, IconButton } from "../ui/Button";
import { DiceGlyph } from "./DiceGlyph";
import { asStatus, Bar } from "./Bar";
import { formula, MODES, rollerName } from "./rolls";
import { useCatalog } from "./useCatalog";
import { Empty } from "../ui/Empty";

type Props = { view: View; pending: Snapshot["pending"]; run: Run };

const WHEN = new Intl.DateTimeFormat("pt-BR", { dateStyle: "short", timeStyle: "short" });

function Amount({ label, value, onChange, min, max }: { label: string; value: string; onChange: (next: string) => void; min: number; max: number }) {
  const step = (by: number) => onChange(String(Math.max(min, Math.min(max, Math.trunc(+value) + by))));
  return (
    <div className="min-w-0">
      <p className="mb-1.5 text-body-sm font-medium text-ink-dim">{label}</p>
      <div className="flex items-center rounded-control border border-line bg-surface-elevated focus-within:border-accent">
        <IconButton label={`Diminuir ${label.toLowerCase()}`} disabled={+value <= min} onClick={() => step(-1)}><Minus size={15} /></IconButton>
        <input aria-label={label} type="number" className="h-10 min-w-0 flex-1 text-center font-mono font-semibold text-ink outline-none [&::-webkit-inner-spin-button]:appearance-none"
          min={min} max={max} value={value} onChange={(e) => onChange(e.target.value)} />
        <IconButton label={`Aumentar ${label.toLowerCase()}`} disabled={+value >= max} onClick={() => step(1)}><Plus size={15} /></IconButton>
      </div>
    </div>
  );
}

export function DicePanel({ view, pending, run }: Props) {
  const catalog = useCatalog(run);
  const [sides, setSides] = useState(20);
  const [quantity, setQuantity] = useState("1");
  const [modifier, setModifier] = useState("0");
  const [mode, setMode] = useState<RollMode>("sum");
  const [rolling, setRolling] = useState(false);
  const spec = { sides, quantity: Math.trunc(+quantity) || 1, modifier: Math.trunc(+modifier) || 0, mode };
  const valid = +quantity >= 1 && +quantity <= 20 && Math.abs(+modifier) <= 999 && Number.isInteger(+quantity) && Number.isInteger(+modifier);
  const waiting = pending.filter((p) => p.command.type === "roll").length;
  const id = view.members[view.you]?.character;
  const character = id ? view.characters[id] : undefined;

  const roll = async () => {
    setRolling(true);
    await run(() => core.execute(view.campaign, { type: "roll", spec }));
    setRolling(false);
  };

  return (
    <div className="flex flex-col gap-5">
      <section className="flex flex-col gap-3.5">
        <fieldset className="flex flex-col gap-2">
          <legend className="eyebrow mb-2">Dado</legend>
          <div className="grid grid-cols-7 gap-1">
            {(catalog?.dice ?? [sides]).map((die) => (
              <button key={die} type="button" aria-pressed={die === sides} onClick={() => setSides(die)}
                className={`flex min-w-0 cursor-pointer flex-col items-center gap-1.5 rounded-control border py-2.5 font-mono text-meta font-medium ${die === sides ? "border-accent-deep bg-selected text-accent shadow-sm" : "border-transparent text-ink-dim hover:bg-surface-hover hover:text-ink"}`}>
                <DiceGlyph sides={die} size={25} />
                d{die}
              </button>
            ))}
          </div>
        </fieldset>
        <div className="grid grid-cols-2 gap-2">
          <Amount label="Quantidade" min={1} max={20} value={quantity} onChange={setQuantity} />
          <Amount label="Modificador" min={-999} max={999} value={modifier} onChange={setModifier} />
        </div>
        <fieldset>
          <legend className="mb-1.5 text-body-sm font-medium text-ink-dim">Como contar</legend>
          <div className="grid grid-cols-3 rounded-control border border-line bg-bg-deep p-1">
            {(Object.keys(MODES) as RollMode[]).map((item) => (
              <button key={item} type="button" aria-pressed={mode === item} onClick={() => setMode(item)}
                className={`min-h-8 cursor-pointer rounded-lg px-1 text-xs font-medium ${mode === item ? "bg-selected text-accent" : "text-ink-dim hover:text-ink"}`}>
                {MODES[item]}
              </button>
            ))}
          </div>
        </fieldset>
        {!valid && <p className="text-body-sm text-warn">Use números inteiros de 1 a 20 para a quantidade e de −999 a 999 para o modificador.</p>}
        <Button tone="primary" className="min-h-11" disabled={rolling || !valid} onClick={() => void roll()}>
          <Dices size={18} /> {rolling ? "Rolando…" : valid ? `Rolar ${formula(spec)}` : "Rolar"}
        </Button>
        {waiting > 0 && <p role="status" className="text-body-sm text-warn">Rolagens aguardando o mestre: {waiting}</p>}
      </section>
      {character && view.template.fields.some((field) => field.type === "status") && (
        <section className="panel-block flex flex-col gap-2">
          <h3 className="section-title"><UserRound size={16} />{character.name || "Sem nome"}</h3>
          {view.template.fields
            .filter((field) => field.type === "status")
            .map((field) => {
              const status = asStatus(character.fields[field.id]);
              return (
                <div key={field.id}>
                  <p className="mb-1 flex justify-between gap-2 text-body-sm text-ink-dim">
                    <span>{field.label}</span>
                    <span className="shrink-0 font-mono text-ink">
                      {status.current}/{status.max}
                    </span>
                  </p>
                  <Bar value={status} />
                </div>
              );
            })}
        </section>
      )}

      <section className="flex flex-col gap-2" aria-live="polite">
        <h3 className="section-title"><History size={17} /> Histórico <span className="ml-auto font-mono text-xs text-ink-faint">{view.rolls.length}</span></h3>
        {!view.rolls.length && <Empty>Nenhuma rolagem ainda.</Empty>}
        {[...view.rolls].reverse().map((r, i) => (
          <article key={r.id} className={`flex items-center gap-2.5 rounded-card border p-2.5 ${i === 0 ? "border-accent/30 bg-accent-soft" : "border-line/60 bg-surface-elevated/40"}`}>
            <strong className={`flex min-w-12 flex-col items-center gap-1 font-mono text-xl ${i === 0 ? "text-primary" : "text-accent"}`}>
              <DiceGlyph sides={r.spec.sides} size={20} />
              {r.outcome.total}
            </strong>
            <div className="min-w-0 flex-1">
              <p className="truncate font-medium">{rollerName(view, r.player, r.player_name)}</p>
              <p className="text-body-sm text-ink-dim">
                {formula(r.spec)} · {MODES[r.spec.mode]}
                {r.outcome.results.length > 1 && ` [${r.outcome.results.join(", ")}]`}
              </p>
              <time className="text-meta text-ink-faint">{WHEN.format(r.created_at)}</time>
            </div>
            {isGm(view) && (
              <IconButton label="Apagar rolagem" onClick={() => void run(() => core.execute(view.campaign, { type: "delete_roll", id: r.id }))}>
                <Trash2 size={14} />
              </IconButton>
            )}
          </article>
        ))}
      </section>
    </div>
  );
}
