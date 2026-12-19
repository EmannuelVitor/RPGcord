import { CloudDownload, CloudUpload, Crown, Dices, DoorOpen, Download, FileWarning, Info, LogIn, LogOut, Pencil, Plus, Trash2, Upload, Users } from "lucide-react";
import { useEffect, useState } from "react";
import { AccountMenu } from "../account/AccountMenu";
import type { AccountApi } from "../account/api";
import { core, type Run } from "../core/api";
import type { AppState, CampaignItem } from "../core/types";
import { BrandMark } from "../ui/BrandMark";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { isRemoved, networkNote } from "../table/status";
import { badge, inCloud } from "./cloud";

type Asking =
  | { kind: "new" | "join" | "name" | "restore" }
  | { kind: "remove" | "conflict"; item: CampaignItem };

type Props = { account: AccountApi; invited?: string; onInvited: () => void; state: AppState; run: Run; onOpen: (item: CampaignItem) => void; onJoin: (code: string) => void };

const title = (item: CampaignItem, net: AppState["net"]) =>
  item.name ?? (item.damaged ? "Arquivo ilegível" : isRemoved(net, item.campaign) ? "Mesa de que você foi removido" : item.online ? "Mesa pela internet" : "Mesa ainda não recebida");

export function Home({ account, invited, onInvited, state, run, onOpen, onJoin }: Props) {
  const [asking, setAsking] = useState<Asking>();
  const [text, setText] = useState("");
  const [description, setDescription] = useState("");

  const ask = (next: Asking, start = "") => {
    setText(start);
    setDescription("");
    setAsking(next);
  };
  const close = () => setAsking(undefined);

  useEffect(() => {
    if (!invited) return;
    ask({ kind: "join" }, invited);
    onInvited();
  }, [invited, onInvited]);
  const done = async (action: () => Promise<unknown>) => {
    if (await run(action)) close();
  };

  const [busy, setBusy] = useState<string>();
  const cloudAction = async (item: CampaignItem) => {
    if (item.cloud === "conflict") return ask({ kind: "conflict", item });
    setBusy(item.campaign);
    await run(() => (item.cloud === "remote_only" ? core.download(item.campaign) : core.sendToCloud(item.campaign)));
    setBusy(undefined);
  };

  const restore = () =>
    run(async () => {
      if ((await core.pickBackup()) === "exists") ask({ kind: "restore" });
    });

  return (
    <main className="mx-auto flex max-w-3xl flex-col gap-6 px-6 py-8">
      <header className="flex items-center gap-3">
        <BrandMark size={44} />
        <h1 className="min-w-0 flex-1 truncate text-2xl">Cantinho do RPG da Yoru</h1>
        <Button onClick={() => ask({ kind: "name" }, state.name ?? "")} aria-label="Trocar o meu nome" className="pl-1.5">
          <span aria-hidden className="flex size-6 items-center justify-center rounded-full bg-accent-soft text-meta font-semibold text-accent">
            {state.name?.slice(0, 1).toUpperCase()}
          </span>
          {state.name} <Pencil size={14} className="text-ink-faint" />
        </Button>
        <AccountMenu api={account} />
      </header>
      <div className="flex flex-wrap gap-2">
        <Button tone="primary" onClick={() => ask({ kind: "new" })}>
          <Plus size={16} /> Nova campanha
        </Button>
        <div className="joined">
          <Button onClick={() => ask({ kind: "join" })}>
            <LogIn size={16} /> Entrar com código
          </Button>
          <Button onClick={() => void restore()}>
            <Upload size={16} /> Restaurar cópia
          </Button>
        </div>
      </div>
      {state.campaigns.length === 0 && (
        <div className="flex flex-col items-center gap-2 rounded-card border border-dashed border-line px-6 py-10 text-center text-ink-faint">
          <Dices size={32} className="text-accent" />
          <p>Nenhuma campanha neste PC ainda.</p>
        </div>
      )}
      <ul className="flex flex-col gap-2">
        {state.campaigns.map((item) => (
          <li key={item.campaign} className="flex flex-wrap items-center gap-3 rounded-card border border-line bg-surface p-3 hover:border-line-strong">
            <span
              aria-hidden
              className={`flex size-10 shrink-0 items-center justify-center rounded-control ${item.damaged ? "bg-danger-soft text-danger" : "bg-accent-soft text-accent"}`}
            >
              {item.damaged ? <FileWarning size={20} /> : item.is_gm ? <Crown size={20} /> : <Users size={20} />}
            </span>
            <div className="min-w-0 flex-1">
              <p className="truncate font-display text-heading font-semibold">{title(item, state.net)}</p>
              <p className="flex gap-2 text-body-sm">
                {!item.damaged && <span className="text-ink-faint">{item.is_gm ? "mestre" : "jogador"}</span>}
                {item.cloud && <span className={item.cloud === "conflict" ? "text-danger" : "text-ink-faint"}>{badge(item.cloud).label}</span>}
                <NetNote net={state.net} campaign={item.campaign} />
              </p>
            </div>
            {item.cloud && badge(item.cloud).action && (
              <Button disabled={busy === item.campaign} onClick={() => void cloudAction(item)}>
                {item.cloud === "remote_only" ? <CloudDownload size={14} /> : <CloudUpload size={14} />}
                {busy === item.campaign ? "Aguarde…" : badge(item.cloud).action}
              </Button>
            )}
            {!item.damaged && item.cloud !== "remote_only" && (
              <Button tone="soft" onClick={() => onOpen(item)}>
                <DoorOpen size={14} /> Abrir
              </Button>
            )}
            {item.cloud !== "remote_only" && <div className="joined">
              {item.is_gm && (
                <Button onClick={() => void run(() => core.exportBackup(item.campaign))}>
                  <Download size={14} /> Cópia
                </Button>
              )}
              <Button onClick={() => ask({ kind: "remove", item })}>
                {item.is_gm || item.damaged ? <><Trash2 size={14} /> Apagar</> : <><LogOut size={14} /> Sair</>}
              </Button>
            </div>}
          </li>
        ))}
      </ul>
      {state.campaigns.some((c) => c.is_gm) && (
        <p className="flex items-center gap-2 text-body-sm text-ink-faint">
          <Info size={14} className="shrink-0" /> A cópia de segurança ainda não leva as imagens da mesa.
        </p>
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
      {asking?.kind === "conflict" && (
        <Conflict item={asking.item} name={title(asking.item, state.net)} onCancel={close} onConfirm={(keep) => void done(() => core.resolve(asking.item.campaign, keep))} />
      )}
      {asking?.kind === "remove" && (
        <Removal item={asking.item} name={title(asking.item, state.net)} onCancel={close} onConfirm={(action) => void done(action)} />
      )}
    </main>
  );
}

function Choice<T extends string>({ options, value, onChange }: { options: [T, string][]; value: T; onChange: (value: T) => void }) {
  return (
    <fieldset className="flex flex-col gap-2">
      {options.map(([option, label]) => (
        <label key={option} className="flex items-center gap-2">
          <input type="radio" checked={value === option} onChange={() => onChange(option)} className="accent-(--color-accent)" />
          {label}
        </label>
      ))}
    </fieldset>
  );
}

function Conflict({ item, name, onCancel, onConfirm }: { item: CampaignItem; name: string; onCancel: () => void; onConfirm: (keep: "mine" | "cloud") => void }) {
  const [keep, setKeep] = useState<"mine" | "cloud">("mine");
  return (
    <Dialog title={`“${name}” mudou em dois aparelhos`} confirm="Manter esta" onCancel={onCancel} onConfirm={() => onConfirm(keep)} key={item.campaign}>
      <p>Escolha qual versão continua. A outra não se perde: ela fica na lista como “(cópia)”.</p>
      <Choice value={keep} onChange={setKeep} options={[["mine", "A deste PC"], ["cloud", "A da nuvem"]]} />
    </Dialog>
  );
}

function Removal({ item, name, onCancel, onConfirm }: { item: CampaignItem; name: string; onCancel: () => void; onConfirm: (action: () => Promise<unknown>) => void }) {
  const owner = item.is_gm || item.damaged;
  const [where, setWhere] = useState<"here" | "everywhere">("here");
  const remove = where === "everywhere" ? core.deleteEverywhere : owner ? core.remove : core.leave;
  return (
    <Dialog
      title={`${owner ? "Apagar" : "Sair de"} “${name}”?`}
      confirm={owner ? "Apagar" : "Sair"}
      tone="danger"
      onCancel={onCancel}
      onConfirm={() => onConfirm(() => remove(item.campaign))}
    >
      {inCloud(item.cloud) ? (
        <>
          <Choice value={where} onChange={setWhere} options={[["here", "Só deste PC"], ["everywhere", "Deste PC e da nuvem"]]} />
          <p className="text-ink-faint">{where === "here" ? "Ela continua na sua conta e dá para baixar de novo." : "A campanha some deste PC e da sua conta. Não dá para desfazer."}</p>
        </>
      ) : (
        <p>
          {owner
            ? "A campanha é apagada deste PC e não dá para desfazer."
            : "A mesa é apagada deste PC. O mestre só é avisado se você estiver conectado a ela agora."}
        </p>
      )}
    </Dialog>
  );
}

function NetNote({ net, campaign }: { net: AppState["net"]; campaign: string }) {
  const note = networkNote(net, campaign);
  return note && <span className={note.ok ? "text-ok" : "text-danger"}>{note.text}</span>;
}
