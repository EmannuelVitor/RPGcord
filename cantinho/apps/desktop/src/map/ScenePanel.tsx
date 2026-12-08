// O que o mestre ajusta na cena. Cada mudança manda a cena inteira.
import { CloudFog, Eraser, ImageOff, Lightbulb, MousePointer2, Paintbrush, Pencil, Trash2 } from "lucide-react";
import { useState } from "react";
import { core, type Run, type SceneChange, setScene } from "../core/api";
import { upload } from "../core/image";
import type { Light, Scene, View } from "../core/types";
import { Button } from "../ui/Button";
import { Check } from "../ui/Check";
import { Commit } from "../ui/Commit";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { Select } from "../ui/Select";
import { AssetsSection } from "./AssetsSection";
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

  const toolButton = (kind: Tool["kind"], label: string, icon: React.ReactNode) => (
    <Button tone={tool.kind === kind ? "primary" : "quiet"} aria-pressed={tool.kind === kind} onClick={() => onTool(kind === "reveal" || kind === "hide" ? { kind, radius } : { kind })}>
      {icon} {label}
    </Button>
  );

  return (
    <div className="flex flex-col gap-5">
      <section className="flex flex-col gap-2">
        <Commit label="Nome da cena" value={scene.name} maxLength={80} onCommit={(name) => save({ name })} />
        <Field
          label="Imagem do mapa"
          type="file"
          accept="image/*"
          onChange={(event) => {
            const input = event.target;
            const file = input.files?.[0];
            if (!file) return;
            void run(async () => setScene(view.campaign, { image: await upload(file) })).then(() => (input.value = ""));
          }}
        />
        {scene.image && (
          <Button onClick={() => void save({ image: null })}>
            <ImageOff size={14} /> Tirar a imagem
          </Button>
        )}
        <Select label="Ajuste" value={scene.fit} options={{ contain: "Inteiro", cover: "Preencher", stretch: "Esticar" }} onChange={(fit) => void save({ fit })} />
        <Check label="Grade" checked={scene.grid} onChange={(grid) => void save({ grid })} />
        {scene.grid && <Commit label="Tamanho da grade" type="number" min={8} max={256} value={scene.grid_size} onCommit={(v) => save({ grid_size: Math.round(+v) || 48 })} />}
      </section>

      <section className="flex flex-col gap-2">
        <h3 className="text-heading">Névoa</h3>
        <Check label="Cobrir o mapa com névoa" checked={scene.fog} onChange={(fog) => { onTool(MOVE); void save({ fog }); }} />
        {scene.fog && (
          <>
            <div role="group" aria-label="Ferramenta da névoa" className="grid grid-cols-3 gap-1 rounded-control bg-bg-deep p-1">
              {toolButton("move", "Mover", <MousePointer2 size={14} />)}
              {toolButton("reveal", "Revelar", <Paintbrush size={14} />)}
              {toolButton("hide", "Encobrir", <Eraser size={14} />)}
            </div>
            {"radius" in tool && <Field label={`Pincel (${radius}%)`} type="range" min={2} max={30} value={radius} onChange={(e) => onTool({ ...tool, radius: +e.target.value })} />}
            <Button onClick={() => setCovering(true)}>
              <CloudFog size={14} /> Cobrir tudo
            </Button>
            <Select label="Visão dos heróis" value={scene.vision} options={{ shared: "Compartilhada", individual: "Cada um a sua" }} onChange={(vision) => void save({ vision })} />
            <Commit label={`Alcance geral (${scene.vision_radius}%)`} type="range" min={3} max={45} value={scene.vision_radius} onCommit={(v) => save({ vision_radius: +v })} />
            {heroes.map((token) => (
              <div key={token.id} className="flex items-end gap-2">
                <div className="flex-1">
                  <Commit
                    label={`${tokenName(view, token)} (${token.vision ?? "geral"})`}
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
        <h3 className="text-heading">Luzes</h3>
        {toolButton("light", tool.kind === "light" ? "Clique no mapa" : "Colocar luz", <Lightbulb size={14} />)}
        {scene.lights.map((light) => (
          <div key={light.id} className="flex items-center gap-2">
            <div className="min-w-0 flex-1 truncate">
              <Check label={light.name} checked={light.enabled} onChange={(enabled) => void save((now) => ({ lights: withLight(now, { ...light, enabled }) }))} />
            </div>
            <div className="joined">
              <Button aria-label={`Editar ${light.name}`} onClick={() => onEditLight(light)}>
                <Pencil size={14} />
              </Button>
              <Button aria-label={`Apagar ${light.name}`} onClick={() => void save((now) => ({ lights: without(now, light.id) }))}>
                <Trash2 size={14} />
              </Button>
            </div>
          </div>
        ))}
      </section>

      <section className="flex flex-col gap-2">
        <h3 className="text-heading">Movimento</h3>
        <Check label="Limitar o movimento dos jogadores" checked={bounds.enabled} onChange={(enabled) => void save((now) => ({ bounds: { ...now.bounds, enabled } }))} />
        {bounds.enabled && (
          <div className="grid grid-cols-2 gap-2">
            {(["left", "right", "top", "bottom"] as const).map((side) => (
              <Commit
                key={side}
                label={{ left: "Esquerda", right: "Direita", top: "Topo", bottom: "Base" }[side]}
                type="number"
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
          <h3 className="text-heading">Fora da cena</h3>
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
