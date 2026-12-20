import { useMemo } from "react";
import type { View } from "../core/types";
import { embedUrl } from "./music";

/** Fica por cima do mapa, para a trilha não parar quando se troca de painel. */
export function MusicPlayer({ music }: { music: NonNullable<View["music"]> }) {
  // o endereço só muda quando o mestre mexe: recalcular a cada desenho recomeçaria o vídeo
  const url = useMemo(() => embedUrl(music), [music.video, music.playing, music.position, music.since]);
  return (
    <iframe
      key={url}
      src={url}
      title="Trilha da mesa"
      allow="autoplay; encrypted-media"
      referrerPolicy="strict-origin-when-cross-origin"
      sandbox="allow-scripts allow-same-origin allow-presentation"
      className="absolute right-3 bottom-3 z-10 h-[200px] w-[260px] rounded-card border border-line bg-bg-deep shadow-(--shadow-popover)"
    />
  );
}
