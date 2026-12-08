// A ordem de turnos. Quem ordena e passa a vez é o Rust; só o mestre mexe.
import { ChevronLeft, ChevronRight, Dices, Plus, RotateCcw, Swords, Trash2 } from "lucide-react";
import { type FormEvent, useState } from "react";
import { enqueue, newId, type Run, setInitiative } from "../core/api";
import type { Command, Initiative, View } from "../core/types";
import { isGm, tokenName } from "../map/pieces";
import { MonsterCards } from "../prep/MonsterCards";
import { Button } from "../ui/Button";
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
      <section>
        <p className="text-heading">Rodada {running ? round : "—"}</p>
        <p className="text-ink-dim">{current ? `Turno de ${current.name}` : running ? "Em combate" : "Combate ainda não iniciado"}</p>
      </section>

      {!entries.length && <Empty>Ninguém na ordem de iniciativa.</Empty>}
      <ol className="flex flex-col gap-1">
        {entries.map((entry) => (
          <li
            key={entry.id}
            aria-current={entry === current || undefined}
            className={`flex items-center gap-2 rounded-control border px-3 py-2 ${entry === current ? "border-accent bg-selected" : "border-transparent bg-surface-elevated"}`}
          >
            <span className="size-2 shrink-0 rounded-full bg-ink-faint" style={{ background: (entry.token && view.tokens[entry.token]?.color) || undefined }} />
            <span className="min-w-0 flex-1 truncate">{entry.name}</span>
            {gm ? (
              <>
                <Commit
                  label=""
                  aria-label={`Iniciativa de ${entry.name}`}
                  type="number"
                  className="w-20"
                  value={entry.value}
                  onCommit={(v) => change((now) => ({ ...now, entries: now.entries.map((e) => (e.id === entry.id ? { ...e, value: Math.trunc(+v) || 0 } : e)) }))}
                />
                <button
                  type="button"
                  aria-label={`Tirar ${entry.name}`}
                  className="cursor-pointer text-danger"
                  onClick={() => void change((now) => ({ ...now, entries: now.entries.filter((e) => e.id !== entry.id) }))}
                >
                  <Trash2 size={14} />
                </button>
              </>
            ) : (
              <strong className="font-mono">{entry.value}</strong>
            )}
          </li>
        ))}
      </ol>

      <MonsterCards view={view} />

      {gm && (
        <>
          <div className="flex gap-2">
            {running ? (
              <>
                <Button onClick={() => void send({ type: "advance_initiative", forward: false })}>
                  <ChevronLeft size={14} /> Anterior
                </Button>
                <Button tone="primary" onClick={() => void send({ type: "advance_initiative", forward: true })}>
                  Próximo <ChevronRight size={14} />
                </Button>
              </>
            ) : (
              <Button tone="primary" disabled={!entries.length} onClick={() => void send({ type: "advance_initiative", forward: true })}>
                <Swords size={14} /> Iniciar combate
              </Button>
            )}
          </div>
          <AddEntry view={view} change={change} />
          <div className="flex flex-wrap gap-2">
            <Button disabled={!Object.keys(view.tokens).length} onClick={rollAll}>
              <Dices size={14} /> Rolar todos os pinos
            </Button>
            <Button disabled={!entries.length} onClick={clear}>
              <RotateCcw size={14} /> Limpar combate
            </Button>
          </div>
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
    <form className="flex flex-col gap-2" onSubmit={(e) => void add(e)}>
      <h3 className="text-heading">Adicionar à ordem</h3>
      <Select label="Pino" value={chosen?.id ?? ""} options={{ "": "Participante avulso", ...Object.fromEntries(free.map((t) => [t.id, tokenName(view, t)])) }} onChange={setToken} />
      {!chosen && <Field label="Nome" value={name} maxLength={80} required onChange={(e) => setName(e.target.value)} />}
      <Field label="Valor" type="number" value={value} onChange={(e) => setValue(e.target.value)} />
      <Button type="submit" className="justify-center">
        <Plus size={14} /> Adicionar
      </Button>
    </form>
  );
}
