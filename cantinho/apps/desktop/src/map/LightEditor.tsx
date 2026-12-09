// Uma fonte de luz, com pré-visualização no mapa enquanto se ajusta.
import type { Light } from "../core/types";
import { Button } from "../ui/Button";
import { Check } from "../ui/Check";
import { Field } from "../ui/Field";

type Props = { light: Light; isNew: boolean; onChange: (light: Light) => void; onSave: () => void; onDelete: () => void; onCancel: () => void };

export function LightEditor({ light, isNew, onChange, onSave, onDelete, onCancel }: Props) {
  const set = (change: Partial<Light>) => onChange({ ...light, ...change });
  return (
    <form
      className="absolute bottom-3 right-3 flex w-72 flex-col gap-2 rounded-card border border-line-strong bg-surface p-3 shadow-(--shadow-popover)"
      onSubmit={(event) => {
        event.preventDefault();
        onSave();
      }}
    >
      <strong>{isNew ? "Nova luz" : "Editar luz"}</strong>
      <Field label="Nome" value={light.name} maxLength={80} onChange={(e) => set({ name: e.target.value })} />
      <Field label={`Alcance (${light.dim}%)`} type="range" min={3} max={45} value={light.dim} onChange={(e) => set({ dim: +e.target.value, bright: Math.min(light.bright, +e.target.value) })} />
      <Field label={`Luz forte (${light.bright}%)`} type="range" min={1} max={light.dim} value={light.bright} onChange={(e) => set({ bright: +e.target.value })} />
      <Field label="Intensidade" type="range" min={0} max={1} step={0.05} value={light.intensity} onChange={(e) => set({ intensity: +e.target.value })} />
      <Field label="Cor" type="color" className="h-10" value={light.color} onChange={(e) => set({ color: e.target.value })} />
      <Check label="Acesa" checked={light.enabled} onChange={(enabled) => set({ enabled })} />
      <div className="flex justify-end gap-2">
        {!isNew && <Button onClick={onDelete}>Apagar</Button>}
        <Button onClick={onCancel}>Cancelar</Button>
        <Button type="submit" tone="primary">
          Salvar
        </Button>
      </div>
    </form>
  );
}
