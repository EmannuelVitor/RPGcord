// A ordem de turnos. Quem ordena e passa a vez é o Rust; só o mestre mexe.
import { ChevronLeft, ChevronRight, Dices, ListOrdered, Plus, RotateCcw, Swords, Trash2, UserPlus } from "lucide-react";
import { type FormEvent, useState } from "react";
import { enqueue, newId, type Run, setInitiative } from "../core/api";
import type { Command, Initiative, View } from "../core/types";
import { isGm, tokenName } from "../map/pieces";
import { MonsterCards } from "../prep/MonsterCards";
import { Button, IconButton } from "../ui/Button";
import { Commit } from "../ui/Commit";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { Select } from "../ui/Select";
import { Empty } from "../ui/Empty";

type Change = (next: (now: Initiative) => Initiative) => Promise<boolean>;
type Asking = { title: string; confirm: string; act: () => Promise<unknown> };

export function InitiativePanel({ view, run }: { view: View; run: Run }) {
  const [asking, setAsking] = useState<Asking>();
  const { entries, active, round, running } = view.initiative;
  const gm = isGm(view);
  const send = (command: Command) => run(() => enqueue(view.campaign, command));
  const change: Change = (next) => run(() => setInitiative(view.campaign, next));
  const current = running ? entries.find((e) => e.id === active) : undefined;

  const rollAll = () => {
    const act = () => send({ type: "roll_initiative" });
    if (entries.length) setAsking({ title: "Rolar todos os pinos?", confirm: "Rolar", act });
    else void act();
  };
  const clear = () => setAsking({ title: "Limpar o combate?", confirm: "Limpar", act: () => change(() => ({ entries: [], active: null, round: 0, running: false })) });

  return (
    <div className="flex flex-col gap-5">
      <section className="flex flex-col gap-4 rounded-card border border-accent/20 bg-linear-to-br from-selected to-surface p-3">
        <div className="flex items-center gap-3" aria-live="polite">
          <div className="grid size-12 shrink-0 place-items-center rounded-full border border-accent/40 bg-accent-soft text-accent ring-1 ring-accent/25 ring-offset-2 ring-offset-surface">
            <Swords size={22} />
          </div>
          <div className="min-w-0">
            <p className="eyebrow text-accent">{running ? `Rodada ${round}` : "Preparação"}</p>
            <h3 className="text-lg">{current ? `Turno de ${current.name}` : running ? "Em combate" : "Combate ainda não iniciado"}</h3>
          </div>
        </div>
        {gm && (running ? (
          <div className="grid grid-cols-2 gap-1.5">
            <Button onClick={() => void send({ type: "advance_initiative", forward: false })}>
              <ChevronLeft size={15} /> Anterior
            </Button>
            <Button tone="primary" onClick={() => void send({ type: "advance_initiative", forward: true })}>
              Próximo <ChevronRight size={15} />
            </Button>
          </div>
        ) : (
          <Button tone="primary" disabled={!entries.length} onClick={() => void send({ type: "advance_initiative", forward: true })}>
            <Swords size={15} /> Iniciar combate
          </Button>
        ))}
      </section>

      <div className="flex flex-col gap-2.5">
        <h3 className="section-title"><ListOrdered size={17} /> Ordem de iniciativa</h3>
        {!entries.length && <Empty>Ninguém na ordem de iniciativa.</Empty>}
        <ol className="flex flex-col gap-1.5">
          {entries.map((entry, index) => (
            <li
              key={entry.id}
              aria-current={entry === current || undefined}
              className={`flex min-h-12 items-center gap-2 rounded-control border px-2 py-1.5 ${entry === current ? "border-accent-deep/70 bg-selected" : "border-transparent bg-surface-elevated/60"}`}
            >
              <span aria-hidden className={`grid size-6 shrink-0 place-items-center font-mono text-xs ${entry === current ? "rounded-full bg-accent text-bg-deep" : "text-ink-faint"}`}>
                {entry === current ? <ChevronRight size={16} /> : String(index + 1).padStart(2, "0")}
              </span>
              <span aria-hidden className="size-2.5 shrink-0 rounded-full bg-ink-faint ring-1 ring-ink/20" style={{ background: (entry.token && view.tokens[entry.token]?.color) || undefined }} />
              <span title={entry.name} className={`min-w-0 flex-1 truncate font-medium ${entry === current ? "text-accent" : ""}`}>{entry.name}</span>
              {gm ? (
                <>
                  <Commit
                    label=""
                    aria-label={`Iniciativa de ${entry.name}`}
                    type="number"
                    className="h-9! w-16! px-1! font-mono"
                    value={entry.value}
                    onCommit={(v) => change((now) => ({ ...now, entries: now.entries.map((e) => (e.id === entry.id ? { ...e, value: Math.trunc(+v) || 0 } : e)) }))}
                  />
                  <IconButton
                    label={`Tirar ${entry.name}`}
                    danger
                    onClick={() => void change((now) => ({ ...now, entries: now.entries.filter((e) => e.id !== entry.id) }))}
                  >
                    <Trash2 size={14} />
                  </IconButton>
                </>
              ) : (
                <strong className="px-2 font-mono text-base">{entry.value}</strong>
              )}
            </li>
          ))}
        </ol>
        {gm && (
          <Button tone="soft" disabled={!Object.keys(view.tokens).length} onClick={rollAll}>
            <Dices size={16} /> Rolar todos os pinos
          </Button>
        )}
      </div>

      <MonsterCards view={view} />

      {gm && (
        <>
          <AddEntry view={view} change={change} />
          <Button tone="ghost" className="self-start text-danger" disabled={!entries.length} onClick={clear}>
            <RotateCcw size={14} /> Limpar combate
          </Button>
        </>
      )}

      {asking && (
        <Dialog
          title={asking.title}
          confirm={asking.confirm}
          tone="danger"
          onCancel={() => setAsking(undefined)}
          onConfirm={() => {
            setAsking(undefined);
            void asking.act();
          }}
        >
          <p>A ordem atual se perde.</p>
        </Dialog>
      )}
    </div>
  );
}

function AddEntry({ view, change }: { view: View; change: Change }) {
  const [token, setToken] = useState("");
  const [name, setName] = useState("");
  const [value, setValue] = useState("10");
  const free = Object.values(view.tokens).filter((t) => !view.initiative.entries.some((e) => e.token === t.id));
  const chosen = free.find((t) => t.id === token);

  const add = async (event: FormEvent) => {
    event.preventDefault();
    const entry = { id: newId(), token: chosen?.id ?? null, name: chosen ? tokenName(view, chosen) : name, value: Math.trunc(+value) || 0 };
    if (await change((now) => ({ ...now, entries: [...now.entries, entry] }))) {
      setToken("");
      setName("");
    }
  };

  return (
    <form className="panel-block flex flex-col gap-3" onSubmit={(e) => void add(e)}>
      <h3 className="section-title"><UserPlus size={17} /> Adicionar à ordem</h3>
      <Select label="Pino" value={chosen?.id ?? ""} options={{ "": "Participante avulso", ...Object.fromEntries(free.map((t) => [t.id, tokenName(view, t)])) }} onChange={setToken} />
      {!chosen && <Field label="Nome" value={name} maxLength={80} required onChange={(e) => setName(e.target.value)} />}
      <Field
        label="Valor"
        type="number"
        className="min-w-0 flex-1 font-mono"
        value={value}
        onChange={(e) => setValue(e.target.value)}
        after={
          <Button type="submit" tone="soft">
            <Plus size={14} /> Adicionar
          </Button>
        }
      />
    </form>
  );
}
