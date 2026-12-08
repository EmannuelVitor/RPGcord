import { core, type Run } from "../core/api";
import type { View } from "../core/types";
import { isGm } from "../map/pieces";
import { CommitArea } from "../ui/Commit";
import { Empty } from "../ui/Empty";

export function JournalPanel({ view, run }: { view: View; run: Run }) {
  if (!isGm(view)) {
    return view.journal ? <p className="whitespace-pre-wrap break-words">{view.journal}</p> : <Empty>O diário ainda está em branco.</Empty>;
  }
  return (
    <CommitArea
      label="Todos os jogadores podem ler. Grava ao sair do texto."
      rows={22}
      maxLength={20000}
      placeholder="Sessão 1: o grupo chegou à cidade..."
      value={view.journal}
      onCommit={(content) => run(() => core.execute(view.campaign, { type: "set_journal", content }))}
    />
  );
}
