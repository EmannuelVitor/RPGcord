import type { FieldValue } from "../core/types";

export type Status = { current: number; max: number };

export const asStatus = (value: FieldValue | undefined): Status => (typeof value === "object" ? value : { current: 0, max: 0 });

export function Bar({ value }: { value: Status }) {
  const percent = value.max > 0 ? Math.max(0, Math.min(100, (value.current / value.max) * 100)) : 0;
  return (
    <div className="h-1.5 overflow-hidden rounded-full bg-bg-deep">
      <div className="h-full bg-accent-deep" style={{ width: `${percent}%` }} />
    </div>
  );
}
