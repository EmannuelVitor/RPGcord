import type { InputHTMLAttributes } from "react";

export const inputStyle = "rounded-control border border-line bg-surface-elevated px-3 py-2 text-ink outline-none focus:border-accent-deep";

export function Field({ label, className = "", ...props }: InputHTMLAttributes<HTMLInputElement> & { label: string }) {
  return (
    <label className="flex min-w-0 flex-col gap-1 text-ink-dim">
      {label}
      <input className={`${inputStyle} min-w-0 ${className}`} {...props} />
    </label>
  );
}
