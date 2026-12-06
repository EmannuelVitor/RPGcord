import { type InputHTMLAttributes, type TextareaHTMLAttributes, useEffect, useRef, useState } from "react";
import { Field, inputStyle } from "./Field";
import { save } from "./saving";

/** O rascunho de um campo. Enquanto a pessoa digita, o que chega de fora não o apaga. */
function useDraft(value: string | number, onCommit: (value: string) => unknown) {
  const [draft, setDraft] = useState(String(value));
  const [saved, setSaved] = useState(0);
  const typing = useRef(false);
  useEffect(() => {
    if (!typing.current) setDraft(String(value));
  }, [value, saved]);
  return {
    draft,
    type: (text: string) => {
      typing.current = true;
      setDraft(text);
    },
    commit: async () => {
      if (!typing.current) return;
      typing.current = false;
      if (draft === String(value)) return;
      if (await save(() => onCommit(draft))) {
        // mostra o que ficou, mesmo que o Rust tenha ajustado
        setSaved((n) => n + 1);
        return;
      }
      // não gravou: o texto fica, para tentar de novo
      if (!typing.current) setDraft(draft);
      typing.current = true;
    },
  };
}

type Props = Omit<InputHTMLAttributes<HTMLInputElement>, "value"> & { label: string; value: string | number; onCommit: (value: string) => unknown };

/** Campo que só grava quando a pessoa termina: ao sair, no Enter ou ao soltar o controle deslizante. */
export function Commit({ value, onCommit, ...props }: Props) {
  const { draft, type, commit } = useDraft(value, onCommit);
  return (
    <Field
      {...props}
      value={draft}
      onChange={(e) => type(e.target.value)}
      onBlur={() => void commit()}
      onPointerUp={() => void commit()}
      onKeyUp={(e) => (e.key === "Enter" || props.type === "range") && void commit()}
    />
  );
}

type AreaProps = Omit<TextareaHTMLAttributes<HTMLTextAreaElement>, "value"> & { label: string; value: string; onCommit: (value: string) => unknown };

/** O mesmo para texto de várias linhas: grava ao sair. */
export function CommitArea({ label, value, onCommit, ...props }: AreaProps) {
  const { draft, type, commit } = useDraft(value, onCommit);
  return (
    <label className="flex flex-col gap-1 text-ink-dim">
      {label}
      <textarea rows={4} className={inputStyle} {...props} value={draft} onChange={(e) => type(e.target.value)} onBlur={() => void commit()} />
    </label>
  );
}
