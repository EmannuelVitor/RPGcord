import { Minus, Plus } from "lucide-react";
import type { FieldValue, SheetField as Definition } from "../core/types";
import { Button } from "../ui/Button";
import { Check } from "../ui/Check";
import { Commit, CommitArea } from "../ui/Commit";
import { asStatus, Bar } from "./Bar";

type Props = {
  field: Definition;
  value: FieldValue | undefined;
  /** A mudança se calcula sobre o valor que estiver gravado na hora. */
  onChange: (change: (now: FieldValue) => FieldValue) => Promise<unknown>;
};

export function SheetField({ field, value, onChange }: Props) {
  const set = (next: FieldValue) => onChange(() => next);
  const common = { label: field.label, placeholder: field.placeholder };
  const limits = { type: "number", min: field.min, max: field.max };

  const input = () => {
    switch (field.type) {
      case "checkbox":
        return <Check label={field.label} checked={value === true} onChange={(on) => void set(on)} />;
      case "number":
        return <Commit {...common} {...limits} value={Number(value ?? 0)} onCommit={(v) => set(Number(v))} />;
      case "counter": {
        const step = (by: number) => void onChange((now) => Number(now) + by);
        return (
          <div className="flex items-end gap-1">
            <Button className="py-3" aria-label={`Diminuir ${field.label}`} onClick={() => step(-1)}>
              <Minus size={14} />
            </Button>
            <div className="min-w-0 flex-1">
              <Commit {...common} {...limits} value={Number(value ?? 0)} onCommit={(v) => set(Number(v))} />
            </div>
            <Button className="py-3" aria-label={`Aumentar ${field.label}`} onClick={() => step(1)}>
              <Plus size={14} />
            </Button>
          </div>
        );
      }
      case "status": {
        const status = asStatus(value);
        const part = (key: "current" | "max", label: string) => (
          <Commit {...limits} label={label} value={status[key]} onCommit={(v) => onChange((now) => ({ ...asStatus(now), [key]: Number(v) }))} />
        );
        return (
          <div className="flex flex-col gap-1">
            <div className="grid grid-cols-2 gap-2">
              {part("current", field.label)}
              {part("max", "Máximo")}
            </div>
            <Bar value={status} />
          </div>
        );
      }
      case "richtext":
        return <CommitArea {...common} value={String(value ?? "")} onCommit={set} />;
      default:
        return <Commit {...common} value={String(value ?? "")} onCommit={set} />;
    }
  };

  return (
    <div className="flex flex-col gap-1">
      {input()}
      {field.formula && <small className="text-ink-faint">Fórmula: {field.formula}</small>}
    </div>
  );
}
