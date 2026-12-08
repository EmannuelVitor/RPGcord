import type { ReactNode } from "react";

/** O aviso de lista ou área vazia, igual em todos os painéis. */
export function Empty({ children }: { children: ReactNode }) {
  return <p className="rounded-card border border-dashed border-line px-3 py-4 text-center text-ink-faint">{children}</p>;
}
