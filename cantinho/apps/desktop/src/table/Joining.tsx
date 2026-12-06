import type { NetState } from "../core/types";
import { Button } from "../ui/Button";
import { STATUS_TEXT } from "./status";

/** Entre mandar o código e ser aceito. */
export function Joining({ net, onCancel }: { net: NetState | null; onCancel: () => void }) {
  const player = net?.role === "player" ? net : undefined;
  return (
    <main className="mx-auto flex min-h-screen max-w-sm flex-col items-center justify-center gap-4 p-6 text-center">
      <h1 className="text-2xl">{STATUS_TEXT[player?.status.state ?? "connecting"]}</h1>
      {player && (
        <>
          <p className="text-ink-dim">Seu número de conferência. O mestre vê o mesmo antes de aceitar.</p>
          <p className="font-mono text-2xl">{player.number}</p>
        </>
      )}
      <Button onClick={onCancel}>Cancelar</Button>
    </main>
  );
}
