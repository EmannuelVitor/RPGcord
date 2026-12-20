import { CloudFog, Lightbulb, LoaderCircle, LocateFixed, MapPin, Minus, Plus } from "lucide-react";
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
import { Away, Compass, MapPicker } from "./Atlas";
import { AssetIcon } from "./AssetIcon";
import "./atlas.css";

type Props = { view: View; run: Run; tool: PointerTool; editing?: Light; onEdit: (light?: Light) => void };

export function Board(props: Props) {
  const { view } = props;
  const scene = sceneOf(view);
  if (!scene) return <Away />;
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
  const empty = !scene.image && !tokens.length && !assets.length && !shown.lights.length && !scene.grid && !scene.fog && !bounds.enabled;
  const grid = scene.grid_size * port.zoom;
  const line = "color-mix(in oklab, var(--color-ink) 14%, transparent)";
  return (
    <div className="relative min-h-0 flex-1 bg-bg-deep">
      <div ref={port.scroller} className={`absolute inset-0 touch-none overflow-hidden ${tool.kind === "move" ? "cursor-grab" : "cursor-crosshair [&_button]:pointer-events-none"}`} {...pointer}>
        <div className="flex items-center justify-center" style={port.stage}>
          <div
            ref={port.map}
            className={`relative shrink-0 overflow-hidden select-none ${scene.image ? "bg-surface" : "atlas-paper"}`}
            style={port.size}
            onClick={(event) => {
              if (tool.kind !== "light") return;
              onEdit(newLight(toPercent({ x: event.clientX, y: event.clientY }, port.map.current!.getBoundingClientRect())));
            }}
          >
            {url && <img src={url} alt="Mapa da cena" draggable={false} className="size-full" />}
            {scene.image && !url && (
              <div role="status" className="pointer-events-none absolute inset-0 flex items-center justify-center gap-2 text-ink-dim">
                <LoaderCircle size={18} className="animate-spin text-accent" /> Carregando mapa…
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
                    className={`absolute flex size-7 -translate-x-1/2 -translate-y-1/2 cursor-grab items-center justify-center rounded-full border bg-bg-deep/90 ${light.enabled ? "" : "opacity-50"}`}
                    style={{ left: `${at.x}%`, top: `${at.y}%`, borderColor: light.color, color: light.color, boxShadow: light.enabled ? "0 0 14px currentColor" : undefined }}
                    onClick={(event) => { if (!event.detail && tool.kind === "move") onEdit(light); }}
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
      {empty && tool.kind === "move" && (
        <div className="atlas-empty flex flex-col items-center justify-center gap-3 p-4 text-center">
          <Compass />
          <div className="flex flex-col gap-1">
            <h2 className="text-2xl">{gm ? "Prepare a cena" : "Aguardando o mapa"}</h2>
            <p className="atlas-hint max-w-xs text-body-sm text-ink-dim">
              {gm ? "Escolha uma imagem ou use a grade na aba Cena para jogar sem mapa." : "O mestre ainda não colocou uma imagem na mesa."}
            </p>
          </div>
          {gm && <MapPicker campaign={view.campaign} run={run} primary />}
        </div>
      )}
      <div role="group" aria-label="Zoom do mapa" className="atlas-dock absolute bottom-3 left-3 flex items-center gap-0.5 p-1">
        <IconButton label="Reduzir zoom" onClick={() => port.zoomBy(1 / 1.2)}><Minus size={16} /></IconButton>
        <span className="w-11 text-center font-mono text-xs font-medium text-ink">{Math.round(port.zoom * 100)}%</span>
        <IconButton label="Aumentar zoom" onClick={() => port.zoomBy(1.2)}><Plus size={16} /></IconButton>
        <span aria-hidden className="mx-0.5 h-5 w-px bg-line" />
        <IconButton label="Reenquadrar o mapa" onClick={port.reset}><LocateFixed size={17} /></IconButton>
      </div>
      <div className="pointer-events-none absolute inset-x-3 top-3 flex items-start gap-2 [&>button]:pointer-events-auto [&>dialog]:pointer-events-auto">
        <div className="atlas-dock pointer-events-none mr-auto flex min-h-9 min-w-0 items-center gap-2 px-3 text-body-sm font-medium">
          <MapPin size={15} className="shrink-0 text-accent" />
          <span className="max-w-56 truncate" title={scene.name}>{scene.name}</span>
          {scene.fog && <CloudFog aria-label="Névoa ativa" size={16} className="shrink-0 text-accent" />}
        </div>
        <AddToken view={view} run={run} />
      </div>
      {tool.kind !== "move" && !editing && (
        <div role="status" className="atlas-dock pointer-events-none absolute inset-x-3 top-16 mx-auto w-fit max-w-full px-3 py-1.5 text-center text-body-sm text-ink">
          {tool.kind === "light" ? "Clique para colocar uma luz" : tool.kind === "reveal" ? "Revelar mapa" : "Encobrir mapa"}
          <span className="ml-2 text-ink-dim">Esc para sair</span>
        </div>
      )}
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
        <span className="atlas-dock mx-auto flex w-fit max-w-full flex-col items-center gap-1 overflow-hidden p-1.5 text-micro">
          <AssetIcon kind={asset.kind} />
          <span className="max-w-full truncate">{asset.name}</span>
        </span>
      )}
    </Tag>
  );
}
