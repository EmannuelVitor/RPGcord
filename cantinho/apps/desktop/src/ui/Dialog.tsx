import { type FormEvent, type ReactNode, useEffect, useRef } from "react";
import { Button } from "./Button";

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
  const submit = (event: FormEvent) => {
    event.preventDefault();
    onConfirm();
  };
  return (
    <dialog
      ref={ref}
      onCancel={onCancel}
      className="m-auto w-96 rounded-window border border-line bg-surface p-5 text-ink backdrop:bg-scrim"
    >
      <form onSubmit={submit} className="flex flex-col gap-3">
        <h2 className="text-lg">{title}</h2>
        {children}
        <div className="flex justify-end gap-2">
          <Button onClick={onCancel}>Cancelar</Button>
          <Button type="submit" tone={tone}>
            {confirm}
          </Button>
        </div>
      </form>
    </dialog>
  );
}
