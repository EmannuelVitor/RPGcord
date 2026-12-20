import { Check, Copy, Globe, LockKeyhole, Plug, RefreshCw, Unplug, Wifi, WifiOff, X } from "lucide-react";
import { useEffect, useState } from "react";
import { core, type Run } from "../core/api";
import type { AppState, CampaignItem, NetState } from "../core/types";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { Invite } from "./Invite";
import { statusText } from "./status";

type Props = { state: AppState; item: CampaignItem; run: Run };

/** A conexão atual, se for desta campanha. Quem acabou de entrar ainda não diz de qual é. */
export function netOf(net: NetState | null, item: CampaignItem): NetState | undefined {
  if (!net) return undefined;
  if ((net.role === "master") !== item.is_gm) return undefined;
  const here = net.campaign === item.campaign || net.campaign === null;
  return here ? net : undefined;
}

export function NetworkSection(props: Props) {
  return (
    <section className="flex flex-col gap-3">
      <h3 className="eyebrow">Conexão</h3>
      {props.item.is_gm ? <Hosting {...props} /> : <Playing {...props} />}
    </section>
  );
}

function Connection({ mode, text, live, detail }: {
  mode: "internet" | "local" | "closed";
  text: string;
  live: boolean;
  detail?: string;
}) {
  const Icon = mode === "internet" ? Globe : mode === "local" ? Wifi : LockKeyhole;
  return (
    <div role="status" className="panel-block flex items-center gap-3">
      <span className="relative grid size-10 shrink-0 place-items-center rounded-full bg-accent-soft text-accent">
        <Icon size={21} />
        <span className={`absolute bottom-0 right-0 size-3 rounded-full border-2 border-surface ${live ? "bg-ok" : mode === "closed" ? "bg-ink-ghost" : "bg-warn"}`} />
      </span>
      <div className="min-w-0">
        <p className="font-display text-heading font-semibold">{text}</p>
        {detail && <p className="text-body-sm text-ink-dim">{detail}</p>}
      </div>
    </div>
  );
}

function Hosting({ state, item, run }: Props) {
  const net = netOf(state.net, item);
  const [busy, setBusy] = useState(false);
  const [copied, setCopied] = useState<string>();
  useEffect(() => {
    if (!copied) return;
    const timer = window.setTimeout(() => setCopied(undefined), 2500);
    return () => window.clearTimeout(timer);
  }, [copied]);
  const open = (fresh: boolean) =>
    run(async () => {
      if (fresh) await core.forgetPort(item.campaign);
      setBusy(false);
      await core.openNetwork(item.campaign).catch((code) => {
        setBusy(code === "busy");
        throw code;
      });
    });
  if (net?.role !== "master") {
    return (
      <>
        <Connection mode="closed" text="Mesa fechada" detail="Você pode preparar a sessão antes de abrir a mesa." live={false} />
        {state.net && <p className="text-warn">Abrir aqui fecha a outra conexão.</p>}
        <div className="grid gap-2">
          <Button tone="primary" className="min-h-10" onClick={() => void run(() => core.openOnline(item.campaign))}>
            <Globe size={16} /> Abrir pela internet
          </Button>
          <Button tone="soft" className="min-h-10" onClick={() => void open(false)}>
            <Wifi size={16} /> Abrir na rede local
          </Button>
        </div>
        {busy && (
          <>
            <p className="text-warn">Dá para usar outra porta, mas o código muda e os jogadores precisam do novo.</p>
            <Button onClick={() => void open(true)}>Abrir com outra porta</Button>
          </>
        )}
      </>
    );
  }
  const total = net.connected.length;
  const detail = total === 0 ? "Nenhum jogador conectado" : total === 1 ? "1 jogador conectado" : `${total} jogadores conectados`;
  if (net.online) {
    return (
      <>
        <Connection mode="internet" text="Aberta pela internet" live detail={detail} />
        <Invite campaign={item.campaign} members={net.connected.length} run={run} />
        <Button tone="ghost" className="border border-line" onClick={() => void run(core.disconnect)}>
          <WifiOff size={15} /> Fechar a mesa
        </Button>
      </>
    );
  }
  return (
    <>
      <Connection mode="local" text={net.local_only ? "Aberta neste PC" : "Aberta na rede local"} live detail={detail} />
      {net.local_only && <p className="rounded-control bg-warn-soft p-2 text-body-sm text-warn">Sem rede local. Só quem usa este PC consegue entrar com o código.</p>}
      <div className="grid gap-2">
        <p className="text-body-sm font-medium text-ink-dim">Código de entrada</p>
        <code className="select-all rounded-control border border-line bg-bg-deep px-3 py-2 text-center font-mono text-body-sm text-accent [overflow-wrap:anywhere]">{net.code}</code>
        <Button tone="soft" onClick={async () => {
          const ok = await run(() => navigator.clipboard.writeText(net.code));
          setCopied(ok ? net.code : undefined);
        }}>
          {copied === net.code ? <><Check size={15} /> Copiado</> : <><Copy size={15} /> Copiar</>}
        </Button>
      </div>
      <Button tone="ghost" className="border border-line" onClick={() => void run(core.disconnect)}>
        <WifiOff size={14} /> Fechar na rede
      </Button>
      {net.waiting.map((who) => (
        <div key={who.id} className="panel-block flex flex-col gap-2">
          <p>
            <strong>{who.name}</strong> quer entrar
          </p>
          <p className="text-body-sm text-ink-dim">
            Confira o número com a pessoa
            <span className="mt-2 block rounded-control bg-bg py-1.5 text-center font-mono text-lg tracking-wide text-accent">{who.number}</span>
          </p>
          <div className="grid grid-cols-2 gap-2 text-body-sm">
            <Button tone="primary" onClick={() => void run(() => core.accept(who.id))}>
              <Check size={14} /> Aceitar
            </Button>
            <Button onClick={() => void run(() => core.reject(who.id))}>
              <X size={14} /> Recusar
            </Button>
          </div>
        </div>
      ))}
    </>
  );
}

function Playing({ state, item, run }: Props) {
  const [code, setCode] = useState("");
  const net = netOf(state.net, item);
  const player = net?.role === "player" ? net : undefined;
  const status = player?.status.state;
  const pending = state.snapshot?.pending.length ?? 0;
  const online = status === "online";
  return (
    <>
      <Connection
        mode={player?.online || item.online ? "internet" : "local"}
        text={online ? (player?.online ? "Na mesa pela internet" : "Na mesa pela rede local") : player ? statusText(player.status, player.online) : "Desconectado"}
        live={online}
      />
      {player && status === "waiting" && <p className="rounded-control bg-bg-deep p-3 text-center font-mono text-lg tracking-wider text-accent">{player.number}</p>}
      {!online && pending > 0 && (
        <p className="rounded-card bg-warn-soft p-2 text-warn">O que você fez está na fila e vai quando a conexão voltar ({pending}).</p>
      )}
      {!online && (
        <>
          {(item.has_code || item.online) && (
            <Button tone="primary" onClick={() => void run(() => (item.online ? core.reconnectOnline : core.reconnect)(item.campaign))}>
              <RefreshCw size={14} /> {status === "elsewhere" ? "Jogar aqui" : "Reconectar"}
            </Button>
          )}
          {!item.online && <form
            className="flex flex-col gap-2"
            onSubmit={(event) => {
              event.preventDefault();
              void run(() => core.join(code));
            }}
          >
            <Field
              label="Novo código da rede local"
              placeholder="Cole o código do mestre"
              className="font-mono text-xs"
              value={code}
              onChange={(e) => setCode(e.target.value)}
            />
            <Button type="submit" tone="soft" disabled={!code.trim()}>
              <Plug size={14} /> Conectar
            </Button>
          </form>}
        </>
      )}
      {online && (
        <Button tone="ghost" className="border border-line" onClick={() => void run(core.disconnect)}>
          <Unplug size={14} /> Desconectar
        </Button>
      )}
    </>
  );
}
