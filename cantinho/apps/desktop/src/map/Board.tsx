import { EyeOff, ImageOff, Lightbulb, Minus, Plus, RotateCcw } from "lucide-react";
import { useState } from "react";
import { core, enqueue, type Run, type SceneChange, setScene } from "../core/api";
import { useImage } from "../core/image";
import { IconButton } from "../ui/Button";
import type { Asset, Id, Light, Scene, View } from "../core/types";
import { toPercent } from "./geometry";
import { LightEditor } from "./LightEditor";
import { has, newLight, without, withLight } from "./lights";
import type { Tool as PointerTool } from "./tool";
import { useBrush } from "./useBrush";
import { AddToken, Pin, TokenCard } from "./Tokens";
import { useDrag } from "./useDrag";
import { useViewport } from "./useViewport";
import { Fog, Glows } from "./Overlays";
import { isGm, sceneOf } from "./pieces";

type Props = { view: View; run: Run; tool: PointerTool; editing?: Light; onEdit: (light?: Light) => void };

export function Board(props: Props) {
  const { view } = props;
  const scene = sceneOf(view);
  if (!scene) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center gap-2 bg-bg-deep p-6 text-center text-ink-faint">
        <EyeOff size={34} className="text-accent" />
        <strong className="text-ink">Você está fora da cena atual</strong>
        <p>O mestre escondeu este mapa da sua personagem. Você continua na mesa.</p>
      </div>
    );
  }
  return <Stage {...props} scene={scene} />;
}

function Stage({ view, scene, run, tool, editing, onEdit }: Props & { scene: Scene }) {
  const url = useImage(scene.image?.hash);
  const port = useViewport(scene.image, scene.fit);
  const aspect = port.size.height / port.size.width;
  const gm = isGm(view);
  const save = (change: SceneChange) => run(() => setScene(view.campaign, change));
  const brush = useBrush(port.map, tool, scene.revealed, (revealed) => save({ revealed }));
  const lamp = useDrag(port.map, async (id, at) => {
    // com o editor aberto, arrastar ajusta o rascunho: senão o "Salvar" desfaria o arraste
    if (editing?.id === id) return onEdit({ ...editing, ...at });
    await save((now) => ({ lights: now.lights.map((l) => (l.id === id ? { ...l, ...at } : l)) }));
  });
  // o que está sendo pintado ou ajustado aparece antes de ser gravado
  const shown: Scene = { ...scene, revealed: brush.areas, lights: editing ? withLight(scene, editing) : scene.lights };
  const painting = scene.fog && (tool.kind === "reveal" || tool.kind === "hide");
  const pointer = painting ? brush.handlers : tool.kind === "light" ? {} : port.pan;
  const furniture = useDrag(port.map, (id, at) => run(() => core.execute(view.campaign, { type: "save_asset", asset: { ...view.assets[id], ...at } })));
  const assets = Object.values(view.assets).sort((a, b) => a.layer - b.layer);
  const props = (fog: boolean) =>
    assets.filter((a) => a.fog_affected === fog).map((a) => <AssetPiece key={a.id} asset={a} drag={gm ? furniture : undefined} />);
  const tokens = Object.values(view.tokens);
  const [picked, setPicked] = useState<Id>();
  const card = picked ? view.tokens[picked] : undefined;
  const drag = useDrag(port.map, (id, at) => run(() => enqueue(view.campaign, { type: "move_token", id, ...at })));
  const pin = (kind: "hero" | "monster") =>
    tokens.filter((t) => kind in t.kind).map((t) => <Pin key={t.id} view={view} token={t} drag={drag} onTap={() => setPicked(t.id)} />);
  const bounds = scene.bounds;
  const grid = scene.grid_size * port.zoom;
  const line = "color-mix(in oklab, var(--color-ink) 14%, transparent)";
  return (
    <div className="relative min-h-0 flex-1 bg-bg-deep">
      <div ref={port.scroller} className={`absolute inset-0 touch-none overflow-hidden ${tool.kind === "move" ? "cursor-grab" : "cursor-crosshair [&_button]:pointer-events-none"}`} {...pointer}>
        <div className="flex items-center justify-center" style={port.stage}>
          <div
            ref={port.map}
            className="relative shrink-0 overflow-hidden bg-surface select-none"
            style={port.size}
            onClick={(event) => {
              if (tool.kind !== "light") return;
              onEdit(newLight(toPercent({ x: event.clientX, y: event.clientY }, port.map.current!.getBoundingClientRect())));
            }}
          >
            {url && <img src={url} alt="Mapa da cena" draggable={false} className="size-full" />}
            {!scene.image && (
              <div className="pointer-events-none absolute inset-0 flex flex-col items-center justify-center gap-2 p-6 text-center text-ink-faint">
                <ImageOff size={34} className="text-accent" />
                <strong className="text-ink">Mapa sem imagem</strong>
                {gm && <p>Escolha uma imagem na aba Cena.</p>}
              </div>
            )}
            {scene.grid && (
              <div
                className="pointer-events-none absolute inset-0"
                style={{ backgroundImage: `linear-gradient(${line} 1px, transparent 1px), linear-gradient(90deg, ${line} 1px, transparent 1px)`, backgroundSize: `${grid}px ${grid}px` }}
              />
            )}
            {props(true)}
            {pin("monster")}
            {shown.fog && <Fog view={view} scene={shown} aspect={aspect} />}
            {props(false)}
            <Glows scene={shown} aspect={aspect} />
            {gm &&
              shown.lights.map((light) => {
                const at = lamp.at(light);
                return (
                  <button
                    key={light.id}
                    type="button"
                    aria-label={`Luz ${light.name}`}
                    title={light.name}
                    className={`absolute flex size-6 -translate-x-1/2 -translate-y-1/2 cursor-grab items-center justify-center rounded-full border bg-scrim ${light.enabled ? "" : "opacity-50"}`}
                    style={{ left: `${at.x}%`, top: `${at.y}%`, borderColor: light.color, color: light.color }}
                    {...lamp.bind(light, true, () => onEdit(light))}
                  >
                    <Lightbulb size={13} />
                  </button>
                );
              })}
            {pin("hero")}
            {gm && bounds.enabled && (
              <div
                className="pointer-events-none absolute border border-dashed border-warn"
                style={{ left: `${bounds.left}%`, top: `${bounds.top}%`, width: `${bounds.right - bounds.left}%`, height: `${bounds.bottom - bounds.top}%` }}
              />
            )}
          </div>
        </div>
      </div>
      <div className="absolute bottom-3 left-3 flex items-center gap-0.5 rounded-card border border-line bg-surface p-1 shadow-(--shadow-popover)">
        <IconButton label="Reduzir zoom" onClick={() => port.zoomBy(1 / 1.2)}><Minus size={16} /></IconButton>
        <span className="w-11 text-center font-mono text-meta text-ink-dim">{Math.round(port.zoom * 100)}%</span>
        <IconButton label="Aumentar zoom" onClick={() => port.zoomBy(1.2)}><Plus size={16} /></IconButton>
        <span aria-hidden className="mx-0.5 h-5 w-px bg-line" />
        <IconButton label="Reenquadrar o mapa" onClick={port.reset}><RotateCcw size={15} /></IconButton>
      </div>
      <div className="absolute right-3 top-3">
        <AddToken view={view} run={run} />
      </div>
      {editing && (
        <LightEditor
          light={editing}
          isNew={!has(scene, editing)}
          onChange={onEdit}
          onSave={() => void save((now) => ({ lights: withLight(now, editing) })).then((done) => done && onEdit())}
          onDelete={() => void save((now) => ({ lights: without(now, editing.id) })).then((done) => done && onEdit())}
          onCancel={() => onEdit()}
        />
      )}
      {card && !editing && <TokenCard key={card.id} view={view} token={card} run={run} onClose={() => setPicked(undefined)} />}
      <p className="pointer-events-none absolute left-3 top-3 max-w-[40%] truncate rounded-control border border-line bg-surface px-2.5 py-1 text-body-sm font-medium text-ink-dim">{scene.name}</p>
    </div>
  );
}


/** Só o mestre recebe `drag`. Para o jogador é só desenho: nada que o cursor ache sob a névoa. */
function AssetPiece({ asset, drag }: { asset: Asset; drag?: ReturnType<typeof useDrag> }) {
  const url = useImage(asset.image?.hash);
  const at = drag ? drag.at(asset) : asset;
  const movable = !!drag && !asset.locked;
  const Tag = drag ? "button" : "div";
  return (
    <Tag
      {...(drag ? { type: "button" as const, "aria-label": asset.name, title: asset.name, ...drag.bind(asset, movable) } : { "aria-hidden": true })}
      className={`absolute ${movable ? "cursor-grab" : ""} ${drag ? "" : "pointer-events-none"} ${asset.hidden ? "opacity-50" : ""}`}
      style={{ left: `${at.x}%`, top: `${at.y}%`, width: `${asset.width}%`, transform: `translate(-50%, -50%) rotate(${asset.rotation}deg)` }}
    >
      {url ? (
        <img src={url} alt="" draggable={false} className="w-full" />
      ) : (
        <span className="block truncate rounded-control border border-line bg-surface-elevated p-1 text-center text-micro">{asset.name}</span>
      )}
    </Tag>
  );
}
