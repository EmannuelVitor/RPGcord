import { BookOpenText, Eye, Feather } from "lucide-react";
import { core, type Run } from "../core/api";
import type { View } from "../core/types";
import { isGm } from "../map/pieces";
import { CommitArea } from "../ui/Commit";
import { AlmanacArt } from "./AlmanacArt";
import "./prep.css";

export function JournalPanel({ view, run }: { view: View; run: Run }) {
  const master = isGm(view);
  return (
    <section className="flex h-full min-h-72 flex-col gap-3">
      <header className="prep-cover flex shrink-0 items-center gap-2 overflow-hidden rounded-card border border-line py-2 pl-4">
        <div className="min-w-0 flex-1">
          <p className="eyebrow inline-flex items-center gap-1.5 text-accent">
            {master ? <Feather size={13} /> : <BookOpenText size={13} />}
            {master ? "Escrita" : "Leitura"}
          </p>
          <h3 className="mt-1 line-clamp-2 text-lg leading-tight [overflow-wrap:anywhere]" title={view.name}>{view.name}</h3>
        </div>
        <AlmanacArt kind="book" />
      </header>
      <p className="flex items-center gap-2 text-body-sm text-ink-dim">
        <Eye size={15} className="shrink-0 text-accent" /> Toda a mesa pode ler.
      </p>
      {master ? (
        <>
          <div className="prep-writing min-h-40 flex-1">
            <CommitArea
              label=""
              aria-label="Diário da campanha"
              className="prep-paper"
              maxLength={20000}
              placeholder="Como começou a aventura?"
              value={view.journal}
              onCommit={(content) => run(() => core.execute(view.campaign, { type: "set_journal", content }))}
            />
          </div>
          <p className="text-body-sm text-ink-faint">O texto é salvo ao sair do campo.</p>
        </>
      ) : (
        <div className="prep-paper flex-1 whitespace-pre-wrap [overflow-wrap:anywhere]">
          {view.journal || <p className="text-ink-faint">O mestre ainda não escreveu no diário.</p>}
        </div>
      )}
    </section>
  );
}
