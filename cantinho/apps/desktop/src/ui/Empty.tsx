import type { ReactNode } from "react";
import { Scroll } from "lucide-react";

/** O aviso de lista ou área vazia, igual em todos os painéis. */
export function Empty({ children }: { children: ReactNode }) {
  return (
    <div className="flex flex-col items-center gap-2 rounded-card bg-accent-soft/50 px-4 py-5 text-center text-body-sm text-ink-dim">
      <Scroll className="my-1 text-accent" size={28} />
      {children}
    </div>
  );
}
