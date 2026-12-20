import type { FieldValue } from "../core/types";

export type Status = { current: number; max: number };

export const asStatus = (value: FieldValue | undefined): Status => (typeof value === "object" ? value : { current: 0, max: 0 });

export function Bar({ value }: { value: Status }) {
  const percent = value.max > 0 ? Math.max(0, Math.min(100, (value.current / value.max) * 100)) : 0;
  return (
    <div aria-hidden className="relative h-2 overflow-hidden rounded-full bg-bg-deep">
      <div className="h-full rounded-full bg-linear-to-r from-accent-deep to-accent transition-[width]" style={{ width: `${percent}%` }} />
      <div className="absolute inset-0 bg-[repeating-linear-gradient(to_right,transparent_0,transparent_calc(10%_-_1px),var(--color-bg-deep)_calc(10%_-_1px),var(--color-bg-deep)_10%)] opacity-50" />
    </div>
  );
}
