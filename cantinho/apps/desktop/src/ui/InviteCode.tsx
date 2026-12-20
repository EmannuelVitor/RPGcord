import { Check, Copy } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { Button } from "./Button";

/** Os grupos facilitam a leitura em voz alta. A cópia usa o código original. */
export function InviteCode({ label, code }: { label: string; code: string }) {
  const id = useId();
  const [result, setResult] = useState<"copied" | "failed">();
  useEffect(() => {
    if (result !== "copied") return;
    const timer = window.setTimeout(() => setResult(undefined), 2500);
    return () => window.clearTimeout(timer);
  }, [result]);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(code);
      setResult("copied");
    } catch {
      setResult("failed");
    }
  };
  return (
    <div className="flex min-w-0 flex-col gap-1.5">
      <label htmlFor={id} className="text-body-sm font-medium text-ink-dim">{label}</label>
      <div className="@container flex flex-wrap items-center gap-1.5 rounded-control border border-line-strong bg-bg-deep p-1.5 focus-within:border-accent">
        <input
          id={id}
          readOnly
          value={code.replace(/^(.{4})(.{4})(.{4})$/, "$1-$2-$3")}
          onFocus={(e) => e.target.select()}
          className="min-w-0 flex-1 text-center font-mono text-[15px] font-semibold tracking-wide text-accent outline-none @min-[17rem]:text-base"
        />
        <Button tone="soft" onClick={() => void copy()} title="Copiar código" aria-label={result === "copied" ? "Código copiado" : "Copiar código"}>
          {result === "copied" ? <Check size={16} className="text-ok" /> : <Copy size={16} />}
          <span className="hidden @min-[17rem]:inline">{result === "copied" ? "Copiado" : "Copiar"}</span>
        </Button>
      </div>
      <span role="status" className={result === "failed" ? "text-body-sm text-danger" : "sr-only"}>
        {result === "copied" && "Código copiado"}
        {result === "failed" && "Não foi possível copiar. Selecione o código e copie manualmente."}
      </span>
    </div>
  );
}
