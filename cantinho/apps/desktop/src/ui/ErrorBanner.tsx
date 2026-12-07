import { X } from "lucide-react";
import { useEffect, useRef } from "react";
import { message } from "../core/errors";

/** Fica na camada de cima do navegador, a única que passa na frente das janelas de pergunta. */
export function ErrorBanner({ code, onClose }: { code: string; onClose: () => void }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => ref.current?.showPopover(), []);
  return (
    <div
      ref={ref}
      popover="manual"
      role="alert"
      className="fixed inset-x-0 bottom-4 top-auto m-auto flex h-fit w-fit items-center gap-3 rounded-card border border-danger bg-surface-elevated px-4 py-2 text-danger"
    >
      {message(code)}
      <button type="button" aria-label="Fechar aviso" className="cursor-pointer" onClick={onClose}>
        <X size={16} />
      </button>
    </div>
  );
}
