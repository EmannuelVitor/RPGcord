import { CircleAlert, X } from "lucide-react";
import { useEffect, useRef } from "react";
import { message } from "../core/errors";
import { IconButton } from "./Button";

/** Fica na camada de cima do navegador, a única que passa na frente das janelas de pergunta. */
export function ErrorBanner({ code, onClose }: { code: string; onClose: () => void }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => ref.current?.showPopover(), []);
  return (
    <div
      ref={ref}
      popover="manual"
      role="alert"
      className="fixed inset-x-0 bottom-4 top-auto m-auto flex h-fit w-fit max-w-[calc(100vw-2rem)] items-center gap-2 rounded-card border border-danger bg-surface-elevated py-1.5 pl-3 pr-1.5 text-danger shadow-(--shadow-popover)"
    >
      <CircleAlert size={16} className="shrink-0" />
      {message(code)}
      <IconButton label="Fechar aviso" onClick={onClose}>
        <X size={16} />
      </IconButton>
    </div>
  );
}
