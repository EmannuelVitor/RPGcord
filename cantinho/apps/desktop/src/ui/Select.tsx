type Props<T extends string> = { label: string; value: T; options: Record<T, string>; onChange: (value: T) => void };

export function Select<T extends string>({ label, value, options, onChange }: Props<T>) {
  return (
    <label className="flex flex-col gap-1 text-ink-dim">
      {label}
      <select className="rounded-control border border-line bg-surface-elevated px-3 py-2 text-ink" value={value} onChange={(e) => onChange(e.target.value as T)}>
        {Object.entries<string>(options).map(([key, text]) => (
          <option key={key} value={key}>
            {text}
          </option>
        ))}
      </select>
    </label>
  );
}
