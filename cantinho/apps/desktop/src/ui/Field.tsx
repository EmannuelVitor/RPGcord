import type { InputHTMLAttributes, ReactNode } from "react";

export const inputStyle = "rounded-control border border-line bg-surface-elevated px-3 py-2 text-ink outline-none focus:border-accent-deep";

/** `before` e `after`: botões grudados no campo, como um só controle. */
export type FieldProps = InputHTMLAttributes<HTMLInputElement> & { label: string; before?: ReactNode; after?: ReactNode };

export function Field({ label, before, after, className = "", ...props }: FieldProps) {
  // número é curto: o campo tem o tamanho do que cabe nele, com o valor no meio
  const number = props.type === "number";
  const joined = !!(before || after);
  const input = <input className={`${inputStyle} h-10 min-w-0 ${number ? "w-24 text-center" : joined ? "flex-1" : ""} ${className}`} {...props} />;
  return (
    <label className="flex min-w-0 flex-col gap-1 text-ink-dim">
      {label}
      {joined ? (
        <span className="joined">
          {before}
          {input}
          {after}
        </span>
      ) : (
        input
      )}
    </label>
  );
}
