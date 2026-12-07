import { Download, Pencil, Plus, Trash2, LogOut, Upload, LogIn } from "lucide-react";
import { useState } from "react";
import { core, type Run } from "../core/api";
import type { AppState, CampaignItem } from "../core/types";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { isRemoved, networkNote } from "../table/status";

type Asking =
  | { kind: "new" | "join" | "name" | "restore" }
  | { kind: "remove"; item: CampaignItem };

type Props = { state: AppState; run: Run; onOpen: (item: CampaignItem) => void; onJoin: (code: string) => void };

const title = (item: CampaignItem, net: AppState["net"]) =>
  item.name ?? (item.damaged ? "Arquivo ilegível" : isRemoved(net, item.campaign) ? "Mesa de que você foi removido" : "Mesa ainda não recebida");

export function Home({ state, run, onOpen, onJoin }: Props) {
  const [asking, setAsking] = useState<Asking>();
  const [text, setText] = useState("");
  const [description, setDescription] = useState("");

  const ask = (next: Asking, start = "") => {
    setText(start);
    setDescription("");
    setAsking(next);
  };
  const close = () => setAsking(undefined);
  const done = async (action: () => Promise<unknown>) => {
    if (await run(action)) close();
  };

  const restore = () =>
    run(async () => {
      if ((await core.pickBackup()) === "exists") ask({ kind: "restore" });
    });

  return (
    <main className="mx-auto flex max-w-3xl flex-col gap-5 p-6">
      <header className="flex items-center justify-between gap-3">
        <h1 className="text-2xl">Cantinho do RPG da Yoru</h1>
        <Button onClick={() => ask({ kind: "name" }, state.name ?? "")} aria-label="Trocar o meu nome">
          {state.name} <Pencil size={14} />
        </Button>
      </header>
      <div className="flex flex-wrap gap-2">
        <Button tone="primary" onClick={() => ask({ kind: "new" })}>
          <Plus size={16} /> Nova campanha
        </Button>
        <Button onClick={() => ask({ kind: "join" })}>
          <LogIn size={16} /> Entrar com código
        </Button>
        <Button onClick={() => void restore()}>
          <Upload size={16} /> Restaurar cópia
        </Button>
      </div>
      {state.campaigns.length === 0 && <p className="text-ink-faint">Nenhuma campanha neste PC ainda.</p>}
      <ul className="flex flex-col gap-2">
        {state.campaigns.map((item) => (
          <li key={item.campaign} className="flex flex-wrap items-center gap-3 rounded-card border border-line bg-surface px-4 py-3">
            <span className="min-w-0 flex-1 truncate text-base">{title(item, state.net)}</span>
            <NetNote net={state.net} campaign={item.campaign} />
            {!item.damaged && <span className="text-ink-faint">{item.is_gm ? "mestre" : "jogador"}</span>}
            {!item.damaged && (
              <Button tone="primary" onClick={() => onOpen(item)}>
                Abrir
              </Button>
            )}
            {item.is_gm && (
              <Button onClick={() => void run(() => core.exportBackup(item.campaign))}>
                <Download size={14} /> Cópia
              </Button>
            )}
            <Button onClick={() => ask({ kind: "remove", item })}>
              {item.is_gm || item.damaged ? <><Trash2 size={14} /> Apagar</> : <><LogOut size={14} /> Sair</>}
            </Button>
          </li>
        ))}
      </ul>
      {state.campaigns.some((c) => c.is_gm) && (
        <p className="text-ink-faint">A cópia de segurança ainda não leva as imagens da mesa.</p>
      )}

      {asking?.kind === "new" && (
        <Dialog title="Nova campanha" confirm="Criar" onCancel={close} onConfirm={() => void done(() => core.createCampaign(text, description))}>
          <Field label="Nome" value={text} maxLength={80} autoFocus onChange={(e) => setText(e.target.value)} />
          <Field label="Descrição (opcional)" value={description} maxLength={1000} onChange={(e) => setDescription(e.target.value)} />
        </Dialog>
      )}
      {asking?.kind === "join" && (
        <Dialog
          title="Entrar com código"
          confirm="Entrar"
          onCancel={close}
          onConfirm={() => {
            close();
            onJoin(text);
          }}
        >
          <Field label="Código que o mestre passou" className="font-mono" value={text} autoFocus onChange={(e) => setText(e.target.value)} />
        </Dialog>
      )}
      {asking?.kind === "name" && (
        <Dialog title="Seu nome" confirm="Salvar" onCancel={close} onConfirm={() => void done(() => core.setName(text))}>
          <Field label="Nome" value={text} maxLength={80} autoFocus onChange={(e) => setText(e.target.value)} />
          <p className="text-ink-faint">Mesas em que você já está continuam com o nome antigo.</p>
        </Dialog>
      )}
      {asking?.kind === "restore" && (
        <Dialog title="Substituir a campanha?" confirm="Substituir" tone="danger" onCancel={close} onConfirm={() => void done(core.confirmRestore)}>
          <p>Essa campanha já existe neste PC. O que há nela será trocado pelo conteúdo da cópia.</p>
        </Dialog>
      )}
      {asking?.kind === "remove" && (
        <Removal item={asking.item} name={title(asking.item, state.net)} onCancel={close} onConfirm={(action) => void done(action)} />
      )}
    </main>
  );
}

function Removal({ item, name, onCancel, onConfirm }: { item: CampaignItem; name: string; onCancel: () => void; onConfirm: (action: () => Promise<unknown>) => void }) {
  const owner = item.is_gm || item.damaged;
  return (
    <Dialog
      title={`${owner ? "Apagar" : "Sair de"} “${name}”?`}
      confirm={owner ? "Apagar" : "Sair"}
      tone="danger"
      onCancel={onCancel}
      onConfirm={() => onConfirm(() => (owner ? core.remove(item.campaign) : core.leave(item.campaign)))}
    >
      <p>
        {owner
          ? "A campanha é apagada deste PC e não dá para desfazer."
          : "A mesa é apagada deste PC. O mestre só é avisado se você estiver conectado a ela agora."}
      </p>
    </Dialog>
  );
}

function NetNote({ net, campaign }: { net: AppState["net"]; campaign: string }) {
  const note = networkNote(net, campaign);
  return note && <span className={note.ok ? "text-ok" : "text-danger"}>{note.text}</span>;
}
