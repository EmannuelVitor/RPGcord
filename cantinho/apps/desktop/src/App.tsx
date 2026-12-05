import { useEffect, useState } from "react";
import { core, useApp } from "./core/api";
import { message } from "./core/errors";
import type { CampaignId, CampaignItem } from "./core/types";
import { Home } from "./home/Home";
import { Welcome } from "./home/Welcome";
import { Joining } from "./table/Joining";
import { Table } from "./table/Table";
import { ErrorBanner } from "./ui/ErrorBanner";

export function App() {
  const [selected, setSelected] = useState<CampaignId | null>(null);
  const [joining, setJoining] = useState(false);
  const { state, error, run, clearError } = useApp(selected);

  // aceito: da espera direto para a mesa
  const online = state?.net?.role === "player" && state.net.status.state === "online" ? state.net.status.campaign : null;
  useEffect(() => {
    if (joining && online) {
      setJoining(false);
      setSelected(online);
    }
  }, [joining, online]);

  if (!state) return <p className="p-6">{error ? message(error) : "Abrindo..."}</p>;

  const item = state.campaigns.find((c) => c.campaign === selected);

  const open = (target: CampaignItem) => {
    setSelected(target.campaign);
    const connected = state.net?.campaign === target.campaign;
    if (!target.is_gm && target.has_code && !connected) void run(() => core.reconnect(target.campaign));
  };

  const join = async (code: string) => {
    setSelected(null);
    // só espera depois de a conexão antiga ter sido trocada
    if (await run(() => core.join(code))) setJoining(true);
  };

  return (
    <>
      {state.name === null ? (
        <Welcome run={run} />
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
        <Home state={state} run={run} onOpen={open} onJoin={(code) => void join(code)} />
      )}
      {error && <ErrorBanner code={error} onClose={clearError} />}
    </>
  );
}
