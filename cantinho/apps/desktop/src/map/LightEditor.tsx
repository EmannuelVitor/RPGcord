// Uma fonte de luz, com pré-visualização no mapa enquanto se ajusta.
import type { Light } from "../core/types";
import { Lightbulb, Trash2 } from "lucide-react";
import { Button, IconButton } from "../ui/Button";
import { Check } from "../ui/Check";
import { Field } from "../ui/Field";

type Props = { light: Light; isNew: boolean; onChange: (light: Light) => void; onSave: () => void; onDelete: () => void; onCancel: () => void };

export function LightEditor({ light, isNew, onChange, onSave, onDelete, onCancel }: Props) {
  const set = (change: Partial<Light>) => onChange({ ...light, ...change });
  return (
    <form
      className="atlas-editor flex flex-col gap-3 rounded-window border border-line-strong bg-surface p-4"
      onSubmit={(event) => {
        event.preventDefault();
        onSave();
      }}
    >
      <header className="flex items-center justify-between gap-2">
        <h3 className="section-title"><Lightbulb size={18} style={{ color: light.enabled ? light.color : undefined }} /> {isNew ? "Nova luz" : "Editar luz"}</h3>
        <Check label="Acesa" checked={light.enabled} onChange={(enabled) => set({ enabled })} />
      </header>
      <div className="grid grid-cols-[1fr_3.5rem] gap-2">
        <Field label="Nome" value={light.name} maxLength={80} onChange={(e) => set({ name: e.target.value })} />
        <Field label="Cor" type="color" value={light.color} onChange={(e) => set({ color: e.target.value })} />
      </div>
      <div className="panel-block flex flex-col gap-1">
        <Field label={`Alcance · ${light.dim}%`} type="range" min={3} max={45} value={light.dim} onChange={(e) => set({ dim: +e.target.value, bright: Math.min(light.bright, +e.target.value) })} />
        <Field label={`Luz forte · ${light.bright}%`} type="range" min={1} max={light.dim} value={light.bright} onChange={(e) => set({ bright: +e.target.value })} />
        <Field label={`Intensidade · ${Math.round(100 * light.intensity)}%`} type="range" min={0} max={1} step={0.05} value={light.intensity} onChange={(e) => set({ intensity: +e.target.value })} />
      </div>
      <div className="flex items-center justify-end gap-2">
        {!isNew && <IconButton danger label="Apagar luz" className="mr-auto" onClick={onDelete}><Trash2 size={16} /></IconButton>}
        <Button onClick={onCancel}>Cancelar</Button>
        <Button type="submit" tone="primary">
          Salvar
        </Button>
      </div>
    </form>
  );
}
