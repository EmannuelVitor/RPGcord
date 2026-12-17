import { Check, Copy, Globe, Plug, RefreshCw, Unplug, Wifi, WifiOff, X } from "lucide-react";
import { useState } from "react";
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
      <h3 className="text-heading">Conexão</h3>
      {props.item.is_gm ? <Hosting {...props} /> : <Playing {...props} />}
    </section>
  );
}

function Hosting({ state, item, run }: Props) {
  const net = netOf(state.net, item);
  const [busy, setBusy] = useState(false);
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
        <p className="text-ink-dim">A mesa está fechada: ninguém entra nem recebe mudanças.</p>
        {state.net && <p className="text-warn">Abrir aqui fecha a outra conexão.</p>}
        <Button tone="primary" onClick={() => void run(() => core.openOnline(item.campaign))}>
          <Globe size={14} /> Abrir pela internet
        </Button>
        <Button onClick={() => void open(false)}>
          <Wifi size={14} /> Abrir na rede local
        </Button>
        {busy && (
          <>
            <p className="text-warn">Dá para usar outra porta, mas o código muda e os jogadores precisam do novo.</p>
            <Button onClick={() => void open(true)}>Abrir com outra porta</Button>
          </>
        )}
      </>
    );
  }
  if (net.online) {
    return (
      <>
        <p className="flex items-center gap-2 font-medium text-ok">
          <span aria-hidden className="size-2 rounded-full bg-current" /> Aberta pela internet
        </p>
        <Invite campaign={item.campaign} members={net.connected.length} run={run} />
        <Button className="self-start" onClick={() => void run(core.disconnect)}>
          <WifiOff size={14} /> Fechar a mesa
        </Button>
      </>
    );
  }
  return (
    <>
      {net.local_only && <p className="text-warn">Sem rede local neste PC: só quem está neste PC consegue entrar com este código.</p>}
      <Field
        label="Código de entrada"
        className="font-mono text-xs"
        readOnly
        value={net.code}
        onFocus={(e) => e.target.select()}
        after={
          <Button onClick={() => void run(() => navigator.clipboard.writeText(net.code))}>
            <Copy size={14} /> Copiar
          </Button>
        }
      />
      <Button className="self-start" onClick={() => void run(core.disconnect)}>
        <WifiOff size={14} /> Fechar na rede
      </Button>
      {net.waiting.map((who) => (
        <div key={who.id} className="flex flex-col gap-2 rounded-card border border-line-strong bg-surface-elevated p-3">
          <p>
            <strong>{who.name}</strong> quer entrar
          </p>
          <p className="text-ink-dim">
            Confira o número: <span className="font-mono text-ink">{who.number}</span>
          </p>
          <div className="joined self-start">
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
      <p className={`flex items-center gap-2 font-medium ${online ? "text-ok" : "text-warn"}`}>
        <span aria-hidden className="size-2 rounded-full bg-current" />
        {player ? statusText(player.status, player.online) : "Desconectado"}
      </p>
      {player && status === "waiting" && <p className="font-mono text-lg">{player.number}</p>}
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
              label="Código novo, se o endereço do mestre mudou"
              className="font-mono text-xs"
              value={code}
              onChange={(e) => setCode(e.target.value)}
              after={
                <Button type="submit" disabled={!code.trim()}>
                  <Plug size={14} /> Conectar
                </Button>
              }
            />
          </form>}
        </>
      )}
      {online && (
        <Button onClick={() => void run(core.disconnect)}>
          <Unplug size={14} /> Desconectar
        </Button>
      )}
    </>
  );
}
