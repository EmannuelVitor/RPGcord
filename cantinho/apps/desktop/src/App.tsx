import { useState } from "react";
import { core, useApp } from "./core/api";
import { message } from "./core/errors";
import type { CampaignId } from "./core/types";
import { Home } from "./home/Home";
import { Welcome } from "./home/Welcome";
import { Button } from "./ui/Button";
import { ErrorBanner } from "./ui/ErrorBanner";

export function App() {
  const [selected, setSelected] = useState<CampaignId | null>(null);
  const { state, error, run, clearError } = useApp(selected);

  if (!state) return <p className="p-6">{error ? message(error) : "Abrindo..."}</p>;

  return (
    <>
      {state.name === null ? (
        <Welcome run={run} />
      ) : selected ? (
        <main className="p-6">
          <Button onClick={() => setSelected(null)}>Voltar</Button>
        </main>
      ) : (
        <Home state={state} run={run} onOpen={(item) => setSelected(item.campaign)} onJoin={(code) => void run(() => core.join(code))} />
      )}
      {error && <ErrorBanner code={error} onClose={clearError} />}
    </>
  );
}
