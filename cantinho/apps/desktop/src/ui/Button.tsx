import type { ButtonHTMLAttributes } from "react";

// primary é o âmbar: uma ação principal por tela. soft é o lilás de seleção (ferramenta ativa, alternância ligada).
const STYLES = {
  primary: "bg-primary text-on-primary hover:bg-primary-hover shadow-[inset_0_1px_0_#ffffff38]",
  soft: "bg-selected text-accent hover:bg-surface-hover hover:text-ink",
  quiet: "bg-surface-elevated hover:bg-surface-hover",
  danger: "bg-danger-fill text-white hover:bg-danger-fill-hover",
  ghost: "text-ink-dim hover:bg-surface-hover hover:text-ink",
};

type Props = ButtonHTMLAttributes<HTMLButtonElement> & { tone?: keyof typeof STYLES };

export function Button({ tone = "quiet", className = "", type = "button", ...props }: Props) {
  return (
    <button
      type={type}
      className={`ui-button inline-flex min-h-9 cursor-pointer items-center justify-center gap-1.5 rounded-control px-3 py-1.5 font-medium leading-snug disabled:opacity-50 ${STYLES[tone]} ${className}`}
      {...props}
    />
  );
}

/** Só o ícone: o nome vai no `label`, para leitores de tela e na dica do cursor. */
export function IconButton({ label, danger, className = "", ...props }: Omit<ButtonHTMLAttributes<HTMLButtonElement>, "aria-label"> & { label: string; danger?: boolean }) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      className={`ui-button inline-flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-control disabled:opacity-50 ${danger ? "text-danger hover:bg-danger-soft" : "text-ink-dim hover:bg-surface-hover hover:text-ink"} ${className}`}
      {...props}
    />
  );
}
