import { type FormEvent, type ReactNode, useEffect, useId, useRef } from "react";
import { TriangleAlert, X } from "lucide-react";
import { Button, IconButton } from "./Button";

/** Dois envios mais próximos que isto são um clique duplo. */
const DOUBLE_CLICK_MS = 500;

type Props = {
  title: string;
  confirm: string;
  tone?: "primary" | "danger";
  dismissOnly?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
  children: ReactNode;
};

/** Janela com uma pergunta: confirmar envia o formulário, Esc cancela. */
export function Dialog({ title, confirm, tone = "primary", dismissOnly, onConfirm, onCancel, children }: Props) {
  const titleId = useId();
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (!ref.current?.open) ref.current?.showModal();
    ref.current?.querySelector<HTMLElement>("input:not([readonly]):not([disabled]):not([type=radio]):not([type=checkbox]), textarea")?.focus();
  }, []);
  const lastSubmit = useRef(-Infinity);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    // o segundo clique de um clique duplo não repete a ação
    if (event.timeStamp - lastSubmit.current < DOUBLE_CLICK_MS) return;
    lastSubmit.current = event.timeStamp;
    onConfirm();
  };
  return (
    <dialog
      ref={ref}
      aria-labelledby={titleId}
      onCancel={onCancel}
      className="ui-dialog m-auto max-h-[calc(100vh-2rem)] w-[28rem] max-w-[calc(100vw-3rem)] overflow-y-auto rounded-window border border-line bg-surface p-6 text-ink shadow-(--shadow-popover) backdrop:bg-scrim"
    >
      <form onSubmit={submit} className="flex flex-col gap-4">
        <div className="flex items-center gap-3">
          {tone === "danger" && <TriangleAlert className="shrink-0 text-danger" size={22} />}
          <h2 id={titleId} className="min-w-0 flex-1 text-[22px] leading-7 [overflow-wrap:anywhere]">{title}</h2>
          <IconButton label={dismissOnly ? confirm : "Fechar janela"} onClick={onCancel}><X size={18} /></IconButton>
        </div>
        {children}
        {!dismissOnly && (
          <div className="mt-1 flex justify-end gap-2 border-t border-line/70 pt-4">
            <Button tone="ghost" onClick={onCancel}>Cancelar</Button>
            <Button type="submit" tone={tone}>{confirm}</Button>
          </div>
        )}
      </form>
    </dialog>
  );
}
