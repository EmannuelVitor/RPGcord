import { Crown, Pencil, UserMinus, Users } from "lucide-react";
import { useState } from "react";
import { core, type Run } from "../core/api";
import type { AppState, CampaignItem, PlayerId, View } from "../core/types";
import { color } from "../game/chat";
import { Button, IconButton } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { netOf, NetworkSection } from "./NetworkSection";

type Props = { state: AppState; item: CampaignItem; run: Run };
type Asking = { kind: "rename" } | { kind: "remove"; id: PlayerId; name: string };

export function TablePanel({ state, item, run }: Props) {
  const view = state.snapshot?.view;
  return (
    <div className="flex flex-col gap-5">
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
  const members = Object.entries(view.members).sort(([a], [b]) => Number(b === view.gm) - Number(a === view.gm));
  const close = () => setAsking(undefined);
  const done = async (action: () => Promise<unknown>) => {
    if (await run(action)) close();
  };
  return (
    <section className="flex flex-col gap-3">
      <h3 className="section-title">
        <Users size={17} /> Participantes
        <span className="rounded-full bg-accent-soft px-2 font-mono text-xs text-accent">{members.length}</span>
      </h3>
      <ul className="divide-y divide-line/60 rounded-card border border-line/70 bg-surface-elevated/40 px-2.5">
        {members.map(([id, member]) => (
          <li key={id} className="flex items-center gap-2.5 py-2.5">
            <span
              aria-hidden
              className="relative flex size-9 shrink-0 items-center justify-center rounded-full border border-current/20 font-display text-heading font-semibold"
              style={{ color: color(view, id), background: "color-mix(in srgb, currentColor 14%, transparent)" }}
            >
              {Array.from(member.name)[0]?.toUpperCase()}
              {connected && id !== view.gm && (
                <span title={connected.includes(id) ? "Conectado" : "Fora da mesa"} className={`absolute -bottom-0.5 -right-0.5 size-3 rounded-full border-2 border-surface-elevated ${connected.includes(id) ? "bg-ok" : "bg-ink-ghost"}`} />
              )}
            </span>
            {connected && id !== view.gm && <span className="sr-only">{connected.includes(id) ? "conectado" : "fora"}</span>}
            <div className="min-w-0 flex-1">
              <p className="flex items-center gap-1.5">
                <span className="truncate font-medium" title={member.name}>{member.name}</span>
                {id === view.you && <span className="shrink-0 text-xs text-ink-faint">(você)</span>}
              </p>
              {id === view.gm ? (
                <p className="flex items-center gap-1 text-xs text-primary"><Crown size={13} /> Mestre</p>
              ) : (
                <p className="truncate text-xs text-ink-dim">{(member.character && view.characters[member.character]?.name) || "Jogador"}</p>
              )}
            </div>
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
          tone="ghost"
          className="border border-line text-body-sm"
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
            <input type="checkbox" checked={block} onChange={(e) => setBlock(e.target.checked)} className="shrink-0 accent-(--color-accent)" />
            Remover e bloquear (só vale para quem entrou pela internet)
          </label>
        </Dialog>
      )}
    </section>
  );
}
