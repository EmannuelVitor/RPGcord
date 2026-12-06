import { type InputHTMLAttributes, useEffect, useState } from "react";
import { Field } from "./Field";

type Props = Omit<InputHTMLAttributes<HTMLInputElement>, "value"> & { label: string; value: string | number; onCommit: (value: string) => void };

/** Campo que só grava quando a pessoa termina: ao sair, no Enter ou ao soltar o controle deslizante. */
export function Commit({ value, onCommit, ...props }: Props) {
  const [draft, setDraft] = useState(String(value));
  useEffect(() => setDraft(String(value)), [value]);
  const commit = () => {
    if (draft !== String(value)) onCommit(draft);
  };
  return (
    <Field
      {...props}
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={commit}
      onPointerUp={commit}
      onKeyUp={(e) => (e.key === "Enter" || props.type === "range") && commit()}
    />
  );
}
