import { Bold, Italic, List } from "lucide-react";
import { type TextareaHTMLAttributes, useEffect, useRef, useState } from "react";
import { Field, type FieldProps, inputStyle } from "./Field";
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

type Props = Omit<FieldProps, "value"> & { value: string | number; onCommit: (value: string) => unknown };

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

type AreaProps = Omit<TextareaHTMLAttributes<HTMLTextAreaElement>, "value"> & { label: string; value: string; onCommit: (value: string) => unknown; format?: boolean };

const MARKS = [["Negrito", "**", "**", <Bold size={14} />], ["Itálico", "_", "_", <Italic size={14} />], ["Lista", "- ", "", <List size={14} />]] as const;

/** O mesmo para texto de várias linhas: grava ao sair. */
export function CommitArea({ label, value, onCommit, format, ...props }: AreaProps) {
  const { draft, type, commit } = useDraft(value, onCommit);
  const area = useRef<HTMLTextAreaElement>(null);
  const mark = (before: string, after: string) => {
    const { selectionStart: start, selectionEnd: end } = area.current!;
    type(draft.slice(0, start) + before + draft.slice(start, end) + after + draft.slice(end));
    requestAnimationFrame(() => {
      area.current?.focus();
      area.current?.setSelectionRange(start + before.length, end + before.length);
    });
  };
  return (
    <label className="flex min-w-0 flex-col gap-1 text-body-sm text-ink-dim">
      {label}
      {format && (
        <span className="flex gap-1">
          {MARKS.map(([name, before, after, icon]) => (
            // o foco fica no texto, para o rascunho não ser gravado no meio da marcação
            <button key={name} type="button" title={name} aria-label={name} onMouseDown={(e) => e.preventDefault()} onClick={() => mark(before, after)} className="grid size-7 cursor-pointer place-items-center rounded-control hover:bg-surface-hover hover:text-ink">
              {icon}
            </button>
          ))}
        </span>
      )}
      <textarea ref={area} rows={4} className={inputStyle} {...props} value={draft} onChange={(e) => type(e.target.value)} onBlur={() => void commit()} />
    </label>
  );
}
