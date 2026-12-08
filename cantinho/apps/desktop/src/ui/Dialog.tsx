import { type FormEvent, type ReactNode, useEffect, useRef } from "react";
import { Button } from "./Button";

/** Dois envios mais próximos que isto são um clique duplo. */
const DOUBLE_CLICK_MS = 500;

type Props = {
  title: string;
  confirm: string;
  tone?: "primary" | "danger";
  onConfirm: () => void;
  onCancel: () => void;
  children: ReactNode;
};

/** Janela com uma pergunta: confirmar envia o formulário, Esc cancela. */
export function Dialog({ title, confirm, tone = "primary", onConfirm, onCancel, children }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (!ref.current?.open) ref.current?.showModal();
  }, []);
  const lastSubmit = useRef(0);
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
      onCancel={onCancel}
      className="m-auto max-h-[calc(100vh-4rem)] w-[26rem] max-w-[calc(100vw-4rem)] overflow-y-auto rounded-window border border-line bg-surface p-6 text-ink shadow-(--shadow-popover) backdrop:bg-scrim"
    >
      <form onSubmit={submit} className="flex flex-col gap-4">
        <h2 className="text-lg">{title}</h2>
        {children}
        <div className="mt-2 flex justify-end gap-2">
          <Button onClick={onCancel}>Cancelar</Button>
          <Button type="submit" tone={tone}>
            {confirm}
          </Button>
        </div>
      </form>
    </dialog>
  );
}
