import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { useAccount } from "./account/api";
import { welcomeStep } from "./account/step";
import { core, useApp } from "./core/api";
import { message } from "./core/errors";
import type { CampaignId, CampaignItem } from "./core/types";
import { Home } from "./home/Home";
import { Welcome } from "./home/Welcome";
import { Joining } from "./table/Joining";
import { inviteFromLink, kindOfCode } from "./table/status";
import { Table } from "./table/Table";
import { Dialog } from "./ui/Dialog";
import { ErrorBanner } from "./ui/ErrorBanner";

export function App() {
  const [selected, setSelected] = useState<CampaignId | null>(null);
  const [joining, setJoining] = useState(false);
  const [switching, setSwitching] = useState<() => void>();
  const [invited, setInvited] = useState<string>();
  const { state, error, run, clearError } = useApp(selected);

  const accountApi = useAccount(run);
  const [skipped, setSkipped] = useState(false);

  // um link de convite só preenche o código; entrar é a pessoa que decide
  useEffect(() => {
    const take = () =>
      void invoke<string | null>("take_link").then((link) => {
        const code = link && inviteFromLink(link);
        if (!code) return;
        setSelected(null);
        setInvited(code);
      });
    take();
    const stop = listen("link", take);
    return () => void stop.then((unlisten) => unlisten());
  }, []);

  // aceito: da espera direto para a mesa
  const online = state?.net?.role === "player" && state.net.status.state === "online" ? state.net.status.campaign : null;
  useEffect(() => {
    if (joining && online) {
      setJoining(false);
      setSelected(online);
    }
  }, [joining, online]);

  if (!state || !accountApi.account) return <p className="p-6">{error ? message(error) : "Abrindo..."}</p>;

  const step = welcomeStep(accountApi.account, state.name, skipped);
  const item = state.campaigns.find((c) => c.campaign === selected);

  // trocar de mesa fecha a conexão aberta; antes, pergunta
  const guarded = (action: () => void) => (state.net ? setSwitching(() => action) : action());

  const open = (target: CampaignItem) => {
    setSelected(target.campaign);
    const connected = state.net?.campaign === target.campaign;
    if (target.is_gm || connected || !(target.has_code || target.online)) return;
    const again = target.online ? core.reconnectOnline : core.reconnect;
    guarded(() => void run(() => again(target.campaign)));
  };

  const join = async (code: string) => {
    setSelected(null);
    // só espera depois de a conexão antiga ter sido trocada
    const enter = kindOfCode(code) === "internet" ? core.joinOnline : core.join;
    if (await run(() => enter(code.replace(/[\s-]/g, "").toUpperCase()))) setJoining(true);
  };

  return (
    <>
      {step !== "done" ? (
        <Welcome run={run} step={step} api={accountApi} onSkip={() => setSkipped(true)} />
      ) : joining ? (
        <Joining
          net={state.net}
          onCancel={() => {
            setJoining(false);
            void run(core.disconnect);
          }}
        />
      ) : item ? (
        <Table key={item.campaign} state={state} item={item} run={run} onBack={() => setSelected(null)} />
      ) : (
        <Home account={accountApi} invited={invited} onInvited={() => setInvited(undefined)} state={state} run={run} onOpen={open} onJoin={(code) => guarded(() => void join(code))} />
      )}
      {switching && (
        <Dialog
          title="Trocar de mesa?"
          confirm="Trocar"
          onCancel={() => setSwitching(undefined)}
          onConfirm={() => {
            switching();
            setSwitching(undefined);
          }}
        >
          <p>A conexão com a mesa aberta agora será fechada.</p>
        </Dialog>
      )}
      {error && <ErrorBanner code={error} onClose={clearError} />}
    </>
  );
}
