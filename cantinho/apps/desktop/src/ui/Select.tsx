import { inputStyle } from "./Field";
import { ChevronDown } from "lucide-react";

type Props<T extends string> = { label: string; value: T; options: Record<T, string>; onChange: (value: T) => void };

export function Select<T extends string>({ label, value, options, onChange }: Props<T>) {
  return (
    <label className="relative flex min-w-0 flex-col gap-1 text-body-sm font-medium text-ink-dim">
      {label}
      <select className={`${inputStyle} h-10 w-full cursor-pointer appearance-none pr-9 font-normal`} value={value} onChange={(e) => onChange(e.target.value as T)}>
        {Object.entries<string>(options).map(([key, text]) => (
          <option key={key} value={key}>
            {text}
          </option>
        ))}
      </select>
      <ChevronDown size={16} className="pointer-events-none absolute right-3 bottom-3 text-accent" />
    </label>
  );
}
