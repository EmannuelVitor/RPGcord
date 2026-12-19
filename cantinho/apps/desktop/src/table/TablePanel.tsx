import { Pencil, UserMinus } from "lucide-react";
import { useState } from "react";
import { core, type Run } from "../core/api";
import type { AppState, CampaignItem, PlayerId, View } from "../core/types";
import { Button, IconButton } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { netOf, NetworkSection } from "./NetworkSection";

type Props = { state: AppState; item: CampaignItem; run: Run };
type Asking = { kind: "rename" } | { kind: "remove"; id: PlayerId; name: string };

export function TablePanel({ state, item, run }: Props) {
  const view = state.snapshot?.view;
  return (
    <div className="flex flex-col gap-6">
      <NetworkSection state={state} item={item} run={run} />
      {view && <Members state={state} item={item} run={run} view={view} />}
    </div>
  );
}

function Members({ state, item, run, view }: Props & { view: View }) {
  const [asking, setAsking] = useState<Asking>();
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [block, setBlock] = useState(false);
  const net = netOf(state.net, item);
  const connected = net?.role === "master" ? net.connected : undefined;
  const close = () => setAsking(undefined);
  const done = async (action: () => Promise<unknown>) => {
    if (await run(action)) close();
  };
  return (
    <section className="flex flex-col gap-2">
      <h3 className="text-heading">Participantes</h3>
      <ul className="flex flex-col gap-1">
        {Object.entries(view.members).map(([id, member]) => (
          <li key={id} className="flex min-h-11 items-center gap-2.5 rounded-control bg-surface-elevated px-2 py-1">
            <span aria-hidden className="relative flex size-7 shrink-0 items-center justify-center rounded-full bg-accent-soft text-meta font-semibold text-accent">
              {member.name.slice(0, 1).toUpperCase()}
              {connected && id !== view.gm && (
                <span title={connected.includes(id) ? "conectado" : "fora"} className={`absolute -bottom-0.5 -right-0.5 size-2.5 rounded-full border-2 border-surface-elevated ${connected.includes(id) ? "bg-ok" : "bg-ink-ghost"}`} />
              )}
            </span>
            {connected && id !== view.gm && <span className="sr-only">{connected.includes(id) ? "conectado" : "fora"}</span>}
            <span className="min-w-0 flex-1 truncate">{member.name}</span>
            <span className="text-ink-faint">{[id === view.gm && "mestre", id === view.you && "você"].filter(Boolean).join(", ")}</span>
            {item.is_gm && id !== view.gm && (
              <IconButton label={`Remover ${member.name}`} danger onClick={() => { setBlock(false); setAsking({ kind: "remove", id, name: member.name }); }}>
                <UserMinus size={16} />
              </IconButton>
            )}
          </li>
        ))}
      </ul>
      {item.is_gm && (
        <Button
          onClick={() => {
            setName(view.name);
            setDescription(view.description);
            setAsking({ kind: "rename" });
          }}
        >
          <Pencil size={14} /> Renomear campanha
        </Button>
      )}
      {asking?.kind === "rename" && (
        <Dialog title="Renomear campanha" confirm="Salvar" onCancel={close} onConfirm={() => void done(() => core.execute(item.campaign, { type: "rename_campaign", name, description }))}>
          <Field label="Nome" value={name} maxLength={80} autoFocus onChange={(e) => setName(e.target.value)} />
          <Field label="Descrição" value={description} maxLength={1000} onChange={(e) => setDescription(e.target.value)} />
        </Dialog>
      )}
      {asking?.kind === "remove" && (
        <Dialog title={`Remover ${asking.name}?`} confirm="Remover" tone="danger" onCancel={close} onConfirm={() => void done(() => core.removeMember(item.campaign, asking.id, block))}>
          <p>A pessoa perde o acesso à mesa. Para voltar, precisa entrar de novo.</p>
          <label className="flex items-center gap-2">
            <input type="checkbox" checked={block} onChange={(e) => setBlock(e.target.checked)} className="accent-(--color-accent)" />
            Remover e bloquear (só vale para quem entrou pela internet)
          </label>
        </Dialog>
      )}
    </section>
  );
}
