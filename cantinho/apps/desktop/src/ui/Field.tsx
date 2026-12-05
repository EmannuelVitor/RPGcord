import type { InputHTMLAttributes } from "react";

export function Field({ label, className = "", ...props }: InputHTMLAttributes<HTMLInputElement> & { label: string }) {
  return (
    <label className="flex flex-col gap-1 text-ink-dim">
      {label}
      <input
        className={`rounded-control border border-line bg-surface-elevated px-3 py-2 text-ink outline-none focus:border-accent-deep ${className}`}
        {...props}
      />
    </label>
  );
}
