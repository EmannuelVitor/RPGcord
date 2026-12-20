import { Check } from "lucide-react";
import type { ReactNode } from "react";

const names = ["Torre da lua", "Floresta encantada", "Reino do dragão", "Mar das auroras"];
const key = (id: string) => "cantinho:capa:" + id;

// Preferência visual deste aparelho. A capa não altera o arquivo da campanha.
export function coverOf(id: string) {
  try {
    const saved = localStorage.getItem(key(id));
    if (saved !== null && names[Number(saved)]) return Number(saved);
  } catch { /* sem armazenamento local */ }
  return [...id].reduce((sum, c) => sum + c.charCodeAt(0), 0) % names.length;
}

export function saveCover(id: string, index: number) {
  try { localStorage.setItem(key(id), String(index)); } catch { /* não interromper a criação da campanha */ }
}

export function Cover({ index, children }: { index: number; children?: ReactNode }) {
  return <span className="cover" data-cover={index}>{children}</span>;
}

export function CoverPicker({ value, onChange }: { value: number; onChange: (index: number) => void }) {
  return (
    <fieldset>
      <legend className="mb-2 text-body-sm font-medium text-ink-dim">Capa neste PC</legend>
      <div className="grid grid-cols-2 gap-2.5">
        {names.map((name, index) => (
          <label className="relative cursor-pointer" key={name} title={name}>
            <input type="radio" name="capa" className="peer sr-only" checked={index === value} onChange={() => onChange(index)} aria-label={name} />
            <span className="block overflow-hidden rounded-control opacity-65 transition hover:opacity-100 peer-checked:opacity-100 peer-checked:ring-2 peer-checked:ring-accent peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-primary [&>.cover]:aspect-[2.15]">
              <Cover index={index}>
                {index === value && <span className="absolute top-2 right-2 rounded-full bg-accent p-1 text-bg-deep"><Check size={14} /></span>}
              </Cover>
            </span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}
