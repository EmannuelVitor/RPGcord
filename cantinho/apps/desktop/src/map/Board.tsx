import { EyeOff, Minus, Plus, RotateCcw } from "lucide-react";
import { useImage } from "../core/image";
import type { Asset, Scene, Token, View } from "../core/types";
import { useViewport } from "./useViewport";
import { Fog, Glows } from "./Overlays";
import { isGm, sceneOf, tokenName } from "./pieces";

export function Board({ view }: { view: View }) {
  const scene = sceneOf(view);
  if (!scene) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center gap-2 bg-bg-deep p-6 text-center text-ink-faint">
        <EyeOff size={34} />
        <strong className="text-ink">Você está fora da cena atual</strong>
        <p>O mestre escondeu este mapa da sua personagem. Você continua na mesa.</p>
      </div>
    );
  }
  return <Stage view={view} scene={scene} />;
}

function Stage({ view, scene }: { view: View; scene: Scene }) {
  const url = useImage(scene.image?.hash);
  const port = useViewport(scene.image, scene.fit);
  const aspect = port.size.height / port.size.width;
  const gm = isGm(view);
  const assets = Object.values(view.assets).sort((a, b) => a.layer - b.layer);
  const tokens = Object.values(view.tokens);
  const bounds = scene.bounds;
  const grid = scene.grid_size * port.zoom;
  const line = "color-mix(in oklab, var(--color-ink) 14%, transparent)";
  return (
    <div className="relative min-h-0 flex-1 bg-bg-deep">
      <div ref={port.scroller} className="absolute inset-0 cursor-grab overflow-hidden touch-none" {...port.pan}>
        <div className="flex items-center justify-center" style={port.stage}>
          <div ref={port.map} className="relative shrink-0 overflow-hidden bg-surface select-none" style={port.size}>
            {url && <img src={url} alt="Mapa da cena" draggable={false} className="size-full" />}
            {scene.grid && (
              <div
                className="pointer-events-none absolute inset-0"
                style={{ backgroundImage: `linear-gradient(${line} 1px, transparent 1px), linear-gradient(90deg, ${line} 1px, transparent 1px)`, backgroundSize: `${grid}px ${grid}px` }}
              />
            )}
            {assets.filter((a) => a.fog_affected).map((a) => <AssetPiece key={a.id} asset={a} />)}
            {tokens.filter((t) => "monster" in t.kind).map((t) => <Pin key={t.id} view={view} token={t} />)}
            {scene.fog && <Fog view={view} scene={scene} aspect={aspect} />}
            {assets.filter((a) => !a.fog_affected).map((a) => <AssetPiece key={a.id} asset={a} />)}
            <Glows scene={scene} aspect={aspect} />
            {tokens.filter((t) => "hero" in t.kind).map((t) => <Pin key={t.id} view={view} token={t} />)}
            {gm && bounds.enabled && (
              <div
                className="pointer-events-none absolute border border-dashed border-warn"
                style={{ left: `${bounds.left}%`, top: `${bounds.top}%`, width: `${bounds.right - bounds.left}%`, height: `${bounds.bottom - bounds.top}%` }}
              />
            )}
          </div>
        </div>
      </div>
      <div className="absolute bottom-3 left-3 flex items-center gap-1 rounded-card border border-line bg-surface p-1">
        <Tool label="Reduzir zoom" onClick={() => port.zoomBy(1 / 1.2)}><Minus size={16} /></Tool>
        <span className="w-12 text-center text-meta">{Math.round(port.zoom * 100)}%</span>
        <Tool label="Aumentar zoom" onClick={() => port.zoomBy(1.2)}><Plus size={16} /></Tool>
        <Tool label="Reenquadrar o mapa" onClick={port.reset}><RotateCcw size={15} /></Tool>
      </div>
      <p className="pointer-events-none absolute left-3 top-3 rounded-control bg-surface px-2 py-1 text-meta text-ink-dim">{scene.name}</p>
    </div>
  );
}

function Tool({ label, onClick, children }: { label: string; onClick: () => void; children: React.ReactNode }) {
  return (
    <button type="button" aria-label={label} title={label} onClick={onClick} className="cursor-pointer rounded-control p-1.5 hover:bg-surface-hover">
      {children}
    </button>
  );
}

function AssetPiece({ asset }: { asset: Asset }) {
  const url = useImage(asset.image?.hash);
  return (
    <div
      title={asset.name}
      className={`absolute ${asset.hidden ? "opacity-50" : ""}`}
      style={{ left: `${asset.x}%`, top: `${asset.y}%`, width: `${asset.width}%`, transform: `translate(-50%, -50%) rotate(${asset.rotation}deg)` }}
    >
      {url ? (
        <img src={url} alt={asset.name} draggable={false} className="w-full" />
      ) : (
        <span className="block truncate rounded-control border border-line bg-surface-elevated p-1 text-center text-micro">{asset.name}</span>
      )}
    </div>
  );
}

function Pin({ view, token }: { view: View; token: Token }) {
  const url = useImage("monster" in token.kind ? token.kind.monster.image?.hash : undefined);
  const name = tokenName(view, token);
  return (
    <div className={`absolute flex -translate-x-1/2 -translate-y-1/2 flex-col items-center ${token.hidden ? "opacity-50" : ""}`} style={{ left: `${token.x}%`, top: `${token.y}%` }}>
      <span className="flex size-9 items-center justify-center overflow-hidden rounded-full border-2 border-ink font-semibold" style={{ backgroundColor: token.color }}>
        {url ? <img src={url} alt="" draggable={false} className="size-full object-cover" /> : name.slice(0, 2).toUpperCase()}
      </span>
      <span className="max-w-28 truncate rounded-control bg-scrim px-1 text-micro">{name}</span>
    </div>
  );
}
