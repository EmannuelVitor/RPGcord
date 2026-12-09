import { Dices, Trash2 } from "lucide-react";
import { useState } from "react";
import { core, type Run } from "../core/api";
import type { RollMode, Snapshot, View } from "../core/types";
import { isGm } from "../map/pieces";
import { Button, IconButton } from "../ui/Button";
import { Field } from "../ui/Field";
import { Select } from "../ui/Select";
import { asStatus, Bar } from "./Bar";
import { formula, MODES, rollerName } from "./rolls";
import { useCatalog } from "./useCatalog";
import { Empty } from "../ui/Empty";

type Props = { view: View; pending: Snapshot["pending"]; run: Run };

const WHEN = new Intl.DateTimeFormat("pt-BR", { dateStyle: "short", timeStyle: "short" });

export function DicePanel({ view, pending, run }: Props) {
  const catalog = useCatalog(run);
  const [sides, setSides] = useState(20);
  const [quantity, setQuantity] = useState("1");
  const [modifier, setModifier] = useState("0");
  const [mode, setMode] = useState<RollMode>("sum");
  const [rolling, setRolling] = useState(false);
  const spec = { sides, quantity: Math.trunc(+quantity) || 1, modifier: Math.trunc(+modifier) || 0, mode };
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
      {character && (
        <section className="flex flex-col gap-2">
          <h3 className="text-heading">{character.name || "Sem nome"}</h3>
          {view.template.fields
            .filter((field) => field.type === "status")
            .map((field) => {
              const status = asStatus(character.fields[field.id]);
              return (
                <div key={field.id}>
                  <p className="flex justify-between text-ink-dim">
                    <span>{field.label}</span>
                    <span>
                      {status.current}/{status.max}
                    </span>
                  </p>
                  <Bar value={status} />
                </div>
              );
            })}
        </section>
      )}

      <section className="flex flex-col gap-2">
        {/* na ordem em que se lê a rolagem: 2 d20 + 3 */}
        <div className="flex items-end gap-2">
          <Field label="Quantidade" type="number" min={1} value={quantity} onChange={(e) => setQuantity(e.target.value)} />
          <div className="min-w-0 flex-1">
            <Select
              label="Dado"
              value={String(sides)}
              options={Object.fromEntries((catalog?.dice ?? [sides]).map((die) => [String(die), `d${die}`]))}
              onChange={(die) => setSides(+die)}
            />
          </div>
          <Field label="Modificador" type="number" value={modifier} onChange={(e) => setModifier(e.target.value)} />
        </div>
        <Select label="Como contar" value={mode} options={MODES} onChange={setMode} />
        <Button tone="primary" className="justify-center" disabled={rolling} onClick={() => void roll()}>
          <Dices size={16} /> Rolar {formula(spec)}
        </Button>
        {waiting > 0 && <p className="text-warn">Rolagens aguardando o mestre: {waiting}</p>}
      </section>

      <section className="flex flex-col gap-2" aria-live="polite">
        <h3 className="text-heading">Histórico</h3>
        {!view.rolls.length && <Empty>Nenhuma rolagem ainda.</Empty>}
        {[...view.rolls].reverse().map((r) => (
          <article key={r.id} className="flex items-center gap-3 rounded-card bg-surface-elevated px-3 py-2">
            <div className="min-w-0 flex-1">
              <p className="truncate font-medium">{rollerName(view, r.player, r.player_name)}</p>
              <p className="text-ink-dim">
                {formula(r.spec)} · {MODES[r.spec.mode]}
                {r.outcome.results.length > 1 && ` [${r.outcome.results.join(", ")}]`}
              </p>
              <time className="text-meta text-ink-faint">{WHEN.format(r.created_at)}</time>
            </div>
            <strong className="min-w-12 rounded-control bg-accent-soft px-2 py-1 text-center font-mono text-2xl text-accent">{r.outcome.total}</strong>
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
