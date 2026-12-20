import { FunctionSquare, Minus, Plus } from "lucide-react";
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
        return <Commit {...common} {...limits} className="w-full font-mono" value={Number(value ?? 0)} onCommit={(v) => set(Number(v))} />;
      case "counter": {
        const step = (by: number) => void onChange((now) => Number(now) + by);
        return (
          <Commit
            {...common}
            {...limits}
            className="min-w-0 flex-1 font-mono"
            value={Number(value ?? 0)}
            onCommit={(v) => set(Number(v))}
            before={
              <Button aria-label={`Diminuir ${field.label}`} onClick={() => step(-1)}>
                <Minus size={14} />
              </Button>
            }
            after={
              <Button aria-label={`Aumentar ${field.label}`} onClick={() => step(1)}>
                <Plus size={14} />
              </Button>
            }
          />
        );
      }
      case "status": {
        const status = asStatus(value);
        const part = (key: "current" | "max", label: string) => (
          <Commit {...limits} label={label} className="w-full font-mono" value={status[key]} onCommit={(v) => onChange((now) => ({ ...asStatus(now), [key]: Number(v) }))} />
        );
        return (
          <div className="flex flex-col gap-2">
            <div className="grid grid-cols-2 gap-2">
              {part("current", field.label)}
              {part("max", "Máximo")}
            </div>
            <Bar value={status} />
          </div>
        );
      }
      case "richtext":
        return <CommitArea format {...common} value={String(value ?? "")} onCommit={set} />;
      default:
        return <Commit {...common} value={String(value ?? "")} onCommit={set} />;
    }
  };

  return (
    <div className={`flex min-w-0 flex-col gap-1 ${field.type === "number" ? "" : "col-span-full"}`}>
      {input()}
      {field.formula && <small className="flex items-center gap-1.5 font-mono text-xs text-ink-dim [overflow-wrap:anywhere]"><FunctionSquare size={14} className="shrink-0 text-accent" /><span className="sr-only">Fórmula </span>{field.formula}</small>}
    </div>
  );
}
