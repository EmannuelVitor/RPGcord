import type { ButtonHTMLAttributes } from "react";

const STYLES = {
  primary: "bg-primary text-on-primary hover:bg-primary-hover",
  quiet: "bg-surface-elevated hover:bg-surface-hover",
  danger: "bg-danger-fill text-on-primary hover:bg-danger-fill-hover",
};

type Props = ButtonHTMLAttributes<HTMLButtonElement> & { tone?: keyof typeof STYLES };

export function Button({ tone = "quiet", className = "", type = "button", ...props }: Props) {
  return (
    <button
      type={type}
      className={`inline-flex cursor-pointer items-center gap-1.5 rounded-control px-3 py-1.5 font-medium disabled:cursor-default disabled:opacity-50 ${STYLES[tone]} ${className}`}
      {...props}
    />
  );
}
