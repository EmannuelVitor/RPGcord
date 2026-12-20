import { type InputHTMLAttributes, type ReactNode, useId } from "react";

export const inputStyle = "ui-control min-w-0 rounded-control border border-line bg-surface-elevated px-3 py-2 text-sm text-ink outline-none hover:border-line-strong focus:border-accent-deep";

/** `before` e `after`: botões grudados no campo, como um só controle. */
export type FieldProps = InputHTMLAttributes<HTMLInputElement> & { label: string; before?: ReactNode; after?: ReactNode };

export function Field({ label, before, after, className = "", ...props }: FieldProps) {
  // número é curto: o campo tem o tamanho do que cabe nele, com o valor no meio
  const number = props.type === "number";
  const joined = !!(before || after);
  const uid = useId();
  const input = <input id={uid} className={`${inputStyle} h-10 min-w-0 ${number ? "w-24 text-center" : joined ? "flex-1" : ""} ${className}`} {...props} />;
  return (
    <div className="flex min-w-0 flex-col gap-1 text-ink-dim">
      <label htmlFor={props.id ?? uid} className="text-body-sm font-medium">{label}</label>
      {joined ? (
        <span className="joined">
          {before}
          {input}
          {after}
        </span>
      ) : (
        input
      )}
    </div>
  );
}
