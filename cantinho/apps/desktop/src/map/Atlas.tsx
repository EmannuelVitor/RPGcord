import { EyeOff, ImagePlus, LoaderCircle, Upload } from "lucide-react";
import { useRef, useState } from "react";
import { setScene, type Run } from "../core/api";
import { upload } from "../core/image";
import type { CampaignId } from "../core/types";
import { Button } from "../ui/Button";

/** A imagem é escolhida pela mesma ação na cena e no primeiro uso do mapa. */
export function MapPicker({ campaign, run, replace = false, primary = false }: {
  campaign: CampaignId;
  run: Run;
  replace?: boolean;
  primary?: boolean;
}) {
  const input = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState(false);
  const select = async (file?: File) => {
    if (!file || busy) return;
    setBusy(true);
    await run(async () => setScene(campaign, { image: await upload(file) }));
    if (input.current) input.current.value = "";
    setBusy(false);
  };
  return (
    <>
      <input hidden ref={input} type="file" accept="image/*" aria-label="Imagem do mapa" onChange={(event) => void select(event.target.files?.[0])} />
      <Button
        tone={primary ? "primary" : "soft"}
        className={primary ? "pointer-events-auto min-h-10 px-4" : "min-w-0 flex-1"}
        disabled={busy}
        onClick={() => input.current?.click()}
      >
        {busy ? <LoaderCircle size={16} className="animate-spin" /> : replace ? <Upload size={15} /> : <ImagePlus size={17} />}
        {busy ? "Preparando…" : replace ? "Trocar imagem" : "Escolher mapa"}
      </Button>
    </>
  );
}

/** Rosa dos ventos com quadrantes, marcações de cinco graus e estrela de oito pontas. */
export function Compass() {
  return (
    <svg viewBox="-125 -125 250 250" aria-hidden fill="none" className="atlas-compass text-accent" stroke="currentColor">
      <circle r="105" strokeDasharray="1 5" opacity=".55" />
      <circle r="92" opacity=".6" />
      <circle r="76" opacity=".25" />
      <circle r="52" opacity=".5" strokeDasharray="2 3" />
      {Array.from({ length: 72 }, (_, i) => (
        <path key={i} transform={`rotate(${i * 5})`} d={i % 3 ? "M0 -84V-88" : "M0 -78V-88"} opacity={i % 3 ? ".4" : ".95"} />
      ))}
      {[0, 90, 180, 270].map((angle) => (
        <g key={angle} transform={`rotate(${angle})`} strokeLinejoin="round">
          <path d="M0 -122L4 -111 0 -101 -4 -111Z" fill="var(--color-primary)" stroke="none" />
          <path d="M-14 -98H-6M6 -98H14M-24 -96L-18 -97M18 -97L24 -96" opacity=".6" />
          <g transform="rotate(45)">
            <path d="M0 -69L12 -20 0 0 -12 -20Z" fill="var(--color-surface-hover)" />
            <path d="M0 -69L12 -20 0 0Z" fill="currentColor" stroke="none" opacity=".6" />
            <path d="M-29 -68L0 -99 29 -68" opacity=".23" />
            <circle r="2.8" cy="-99" fill="currentColor" />
          </g>
          <path d="M0 -94L17 -17 0 0 -17 -17Z" fill="var(--color-selected)" stroke="var(--color-primary)" />
          <path d="M0 -94L17 -17 0 0Z" fill="var(--color-primary)" stroke="none" />
          <path d="M0 -85V-15" opacity=".6" stroke="#ffebc0" />
        </g>
      ))}
      <circle r="22" fill="var(--color-surface)" stroke="var(--color-primary)" strokeWidth="2" />
      <circle r="18" strokeOpacity=".5" />
      <path d="M1 -12A12 12 0 1 0 12 3A11 11 0 0 1 1 -12ZM9 -13L10 -9 14 -8 10 -7 9 -3 8 -7 4 -8 8 -9Z" fill="var(--color-primary)" stroke="none" />
    </svg>
  );
}

export function Away() {
  return (
    <div className="atlas-paper flex min-h-0 flex-1 flex-col items-center justify-center gap-3 p-6 text-center text-ink-dim">
      <span className="grid size-16 place-items-center rounded-full border border-line bg-surface text-accent">
        <EyeOff size={30} />
      </span>
      <h2 className="text-xl text-ink">Fora da cena atual</h2>
      <p className="max-w-xs">Você continua na mesa. O mestre deixou este mapa oculto para sua personagem.</p>
    </div>
  );
}
