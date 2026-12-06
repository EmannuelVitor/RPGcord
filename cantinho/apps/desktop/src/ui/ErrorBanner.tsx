import { X } from "lucide-react";
import { message } from "../core/errors";

export function ErrorBanner({ code, onClose }: { code: string; onClose: () => void }) {
  return (
    <div role="alert" className="fixed inset-x-0 bottom-4 z-10 mx-auto flex w-fit items-center gap-3 rounded-card border border-danger bg-surface-elevated px-4 py-2 text-danger">
      {message(code)}
      <button type="button" aria-label="Fechar aviso" className="cursor-pointer" onClick={onClose}>
        <X size={16} />
      </button>
    </div>
  );
}
