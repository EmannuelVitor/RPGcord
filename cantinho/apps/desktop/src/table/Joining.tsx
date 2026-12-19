import type { NetState } from "../core/types";
import { BrandMark } from "../ui/BrandMark";
import { Button } from "../ui/Button";
import { statusText } from "./status";

/** Entre mandar o código e ser aceito. */
export function Joining({ net, onCancel }: { net: NetState | null; onCancel: () => void }) {
  const player = net?.role === "player" ? net : undefined;
  return (
    <main className="flex min-h-screen items-center justify-center p-6">
      <div className="flex w-full max-w-sm flex-col items-center gap-4 rounded-window border border-line bg-surface p-6 text-center">
        <BrandMark size={56} />
        <h1 className="text-xl" aria-live="polite">
          {statusText(player?.status ?? { state: "connecting" }, !!player?.online)}
        </h1>
        {player && !player.online && (
          <>
            <p className="text-ink-dim">Seu número de conferência. O mestre vê o mesmo antes de aceitar.</p>
            <p className="rounded-card bg-bg-deep px-4 py-2 font-mono text-2xl tracking-wider text-accent">{player.number}</p>
          </>
        )}
        <Button onClick={onCancel}>Cancelar</Button>
      </div>
    </main>
  );
}
