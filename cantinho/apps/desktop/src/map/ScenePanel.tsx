// O que o mestre ajusta na cena. Cada mudança manda a cena inteira.
import { CloudFog, Eraser, ImageOff, Lightbulb, Map, MousePointer2, Paintbrush, Pencil, Plus, Scan, Trash2, UserMinus } from "lucide-react";
import { useState } from "react";
import { core, type Run, type SceneChange, setScene } from "../core/api";
import type { Light, Scene, View } from "../core/types";
import { Button, IconButton } from "../ui/Button";
import { Check } from "../ui/Check";
import { Commit } from "../ui/Commit";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { Select } from "../ui/Select";
import { AssetsSection } from "./AssetsSection";
import { MapPicker } from "./Atlas";
import { without, withLight } from "./lights";
import { heroOf, tokenName } from "./pieces";
import { MOVE, type Tool } from "./tool";

type Props = { view: View; scene: Scene; run: Run; tool: Tool; onTool: (tool: Tool) => void; onEditLight: (light: Light) => void };

const BRUSH = 10;

export function ScenePanel({ view, scene, run, tool, onTool, onEditLight }: Props) {
  const save = (change: SceneChange) => run(() => setScene(view.campaign, change));
  const [covering, setCovering] = useState(false);
  const radius = "radius" in tool ? tool.radius : BRUSH;
  const bounds = scene.bounds;
  const players = Object.entries(view.members).filter(([id]) => id !== view.gm);
  const heroes = Object.values(view.tokens).filter((token) => heroOf(view, token));

  const brushButton = (kind: "move" | "reveal" | "hide", label: string, icon: React.ReactNode) => (
    <Button
      tone={tool.kind === kind ? "soft" : "ghost"}
      className="min-w-0 flex-col px-0! py-2 text-xs"
      aria-pressed={tool.kind === kind}
      onClick={() => onTool(kind === "move" ? MOVE : { kind, radius })}
    >
      {icon} {label}
    </Button>
  );

  return (
    <div className="atlas-scene flex flex-col gap-5">
      <section className="flex flex-col gap-3">
        <h3 className="section-title">
          <Map size={18} /> Mapa
          {scene.image && <span className="ml-auto font-sans text-meta font-normal text-ink-dim">{scene.image.width} × {scene.image.height} px</span>}
        </h3>
        <Commit label="Nome da cena" value={scene.name} maxLength={80} onCommit={(name) => save({ name })} />
        <div className="flex items-center gap-2">
          <MapPicker campaign={view.campaign} run={run} replace={!!scene.image} />
          {scene.image && <IconButton label="Tirar a imagem" danger onClick={() => void save({ image: null })}><ImageOff size={16} /></IconButton>}
        </div>
        <Select label="Ajuste" value={scene.fit} options={{ contain: "Inteiro", cover: "Preencher", stretch: "Esticar" }} onChange={(fit) => void save({ fit })} />
        <Check label="Grade" checked={scene.grid} onChange={(grid) => void save({ grid })} />
        {scene.grid && <Commit label="Tamanho da grade" type="number" min={8} max={256} value={scene.grid_size} onCommit={(v) => save({ grid_size: Math.round(+v) || 48 })} />}
      </section>

      <section className="flex flex-col gap-3">
        <h3 className="section-title"><CloudFog size={18} /> Névoa</h3>
        <Check label="Cobrir o mapa com névoa" checked={scene.fog} onChange={(fog) => { onTool(MOVE); void save({ fog }); }} />
        {scene.fog && (
          <>
            <div role="group" aria-label="Ferramenta da névoa" className="grid grid-cols-3 gap-1 rounded-control bg-bg-deep p-1">
              {brushButton("move", "Mover", <MousePointer2 size={16} />)}
              {brushButton("reveal", "Revelar", <Paintbrush size={16} />)}
              {brushButton("hide", "Encobrir", <Eraser size={16} />)}
            </div>
            {"radius" in tool && <Field label={`Pincel (${radius}%)`} type="range" min={2} max={30} value={radius} onChange={(e) => onTool({ ...tool, radius: +e.target.value })} />}
            <Button onClick={() => setCovering(true)}>
              <CloudFog size={14} /> Cobrir tudo
            </Button>
            <Select label="Visão dos heróis" value={scene.vision} options={{ shared: "Compartilhada", individual: "Cada um a sua" }} onChange={(vision) => void save({ vision })} />
            <Commit label={`Alcance geral (${scene.vision_radius}%)`} type="range" min={3} max={45} value={scene.vision_radius} onCommit={(v) => save({ vision_radius: +v })} />
            {heroes.map((token) => (
              <div key={token.id} className="flex items-end gap-2">
                <div className="min-w-0 flex-1">
                  <Commit
                    label={`${tokenName(view, token)} (${token.vision === null ? "geral" : token.vision + "%"})`}
                    type="range"
                    min={3}
                    max={45}
                    value={token.vision ?? scene.vision_radius}
                    onCommit={(v) => run(() => core.execute(view.campaign, { type: "save_token", token: { ...token, vision: +v } }))}
                  />
                </div>
                {token.vision !== null && <Button onClick={() => void run(() => core.execute(view.campaign, { type: "save_token", token: { ...token, vision: null } }))}>Geral</Button>}
              </div>
            ))}
          </>
        )}
      </section>

      <section className="flex flex-col gap-2">
        <h3 className="section-title"><Lightbulb size={18} /> Luzes <span className="ml-auto text-body-sm font-normal text-ink-dim">{scene.lights.length}</span></h3>
        {scene.lights.map((light) => (
          <div key={light.id} className="flex items-center gap-1 rounded-control bg-surface-elevated/60 py-1 pr-1 pl-3">
            <label className="flex min-w-0 flex-1 cursor-pointer items-center gap-2" title={light.name}>
              <input type="checkbox" checked={light.enabled} onChange={(event) => {
                const enabled = event.target.checked;
                void save((now) => ({ lights: withLight(now, { ...light, enabled }) }));
              }} />
              <span className="size-2.5 shrink-0 rounded-full border border-white/25" style={{ backgroundColor: light.color }} />
              <span className={`truncate ${light.enabled ? "" : "text-ink-dim"}`}>{light.name}</span>
            </label>
            <IconButton label={`Editar ${light.name}`} onClick={() => { onTool(MOVE); onEditLight(light); }}><Pencil size={15} /></IconButton>
            <IconButton label={`Apagar ${light.name}`} danger onClick={() => void save((now) => ({ lights: without(now, light.id) }))}><Trash2 size={15} /></IconButton>
          </div>
        ))}
        <Button tone={tool.kind === "light" ? "soft" : "quiet"} aria-pressed={tool.kind === "light"} onClick={() => onTool(tool.kind === "light" ? MOVE : { kind: "light" })}>
          {tool.kind === "light" ? <><MousePointer2 size={16} /> Clique no mapa</> : <><Plus size={16} /> Colocar luz</>}
        </Button>
      </section>

      <section className="flex flex-col gap-2">
        <h3 className="section-title"><Scan size={18} /> Movimento</h3>
        <Check label="Limitar o movimento dos jogadores" checked={bounds.enabled} onChange={(enabled) => void save((now) => ({ bounds: { ...now.bounds, enabled } }))} />
        {bounds.enabled && (
          <div className="panel-block grid grid-cols-2 gap-2">
            <p className="col-span-2 text-body-sm text-ink-dim">Limites em porcentagem do mapa</p>
            {(["left", "right", "top", "bottom"] as const).map((side) => (
              <Commit
                key={side}
                label={{ left: "Esquerda", right: "Direita", top: "Topo", bottom: "Base" }[side]}
                type="number"
                className="w-full!"
                min={0}
                max={100}
                value={bounds[side]}
                onCommit={(v) => save((now) => ({ bounds: { ...now.bounds, [side]: +v } }))}
              />
            ))}
          </div>
        )}
      </section>

      <AssetsSection view={view} run={run} />

      {players.length > 0 && (
        <section className="flex flex-col gap-2">
          <h3 className="section-title"><UserMinus size={18} /> Fora da cena</h3>
          <p className="text-body-sm text-ink-dim">Quem estiver marcado deixa de ver o mapa atual.</p>
          {players.map(([id, member]) => (
            <Check
              key={id}
              label={member.name}
              checked={scene.excluded.includes(id)}
              onChange={(out) => void save((now) => ({ excluded: out ? [...now.excluded, id] : now.excluded.filter((other) => other !== id) }))}
            />
          ))}
        </section>
      )}

      {covering && (
        <Dialog title="Cobrir o mapa todo?" confirm="Cobrir" tone="danger" onCancel={() => setCovering(false)} onConfirm={() => { setCovering(false); void save({ revealed: [] }); }}>
          <p>Tudo o que foi revelado volta para a névoa.</p>
        </Dialog>
      )}
    </div>
  );
}
