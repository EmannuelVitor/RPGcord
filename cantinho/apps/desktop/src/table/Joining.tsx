import type { NetState } from "../core/types";
import { Portal, PortalTitle } from "../ui/Portal";
import { Hourglass, Signal } from "lucide-react";
import { Button } from "../ui/Button";
import { statusText } from "./status";

/** Entre mandar o código e ser aceito. */
export function Joining({ net, onCancel }: { net: NetState | null; onCancel: () => void }) {
  const player = net?.role === "player" ? net : undefined;
  return (
    <Portal>
      <section className="flex flex-col gap-4">
        <div className="eyebrow flex items-center gap-2 text-accent">
          {player?.online ? <Signal size={18} /> : <Hourglass size={18} />}
          {player?.online ? "Mesa pela internet" : "Mesa em rede local"}
        </div>
        <PortalTitle hint={player && !player.online ? "Confira com o mestre se o número abaixo é igual ao que aparece na tela dele." : "Assim que o mestre aceitar seu pedido, a mesa vai abrir aqui."}>
          {statusText(player?.status ?? { state: "connecting" }, !!player?.online)}
        </PortalTitle>
        {player && !player.online && (
          <p className="rounded-card border border-line bg-surface/90 px-4 py-4 text-center font-mono text-2xl tracking-widest text-accent">{player.number}</p>
        )}
        <Button className="h-11" onClick={onCancel}>Cancelar</Button>
      </section>
    </Portal>
  );
}
