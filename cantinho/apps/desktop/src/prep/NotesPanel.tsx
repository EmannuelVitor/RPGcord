import { editNote, type Run } from "../core/api";
import type { Note, Snapshot, View } from "../core/types";
import { isGm } from "../map/pieces";
import { Check } from "../ui/Check";
import { CommitArea } from "../ui/Commit";
import { Empty } from "../ui/Empty";

type Props = { view: View; snapshot: Snapshot; run: Run };

export function NotesPanel({ view, snapshot, run }: Props) {
  const { note, pending } = snapshot;
  const edit = (change: (now: Note) => Note) => run(() => editNote(view.campaign, change));
  const players = Object.entries(view.members).filter(([id]) => id !== view.you && id !== view.gm);
  const shared = Object.entries(view.notes);

  return (
    <div className="flex flex-col gap-5">
      <section className="flex flex-col gap-2">
        <CommitArea
          label="Minha nota. Sem compartilhar, não sai deste PC."
          rows={12}
          maxLength={20000}
          placeholder="Pistas, suspeitas, objetivos..."
          value={note.content}
          onCommit={(content) => edit((now) => ({ ...now, content }))}
        />
        {!isGm(view) && <Check label="O mestre pode ler" checked={note.with_gm} onChange={(with_gm) => void edit((now) => ({ ...now, with_gm }))} />}
        {players.map(([id, member]) => (
          <Check
            key={id}
            label={`Compartilhar com ${member.name}`}
            checked={note.with.includes(id)}
            onChange={(on) => void edit((now) => ({ ...now, with: on ? [...now.with, id] : now.with.filter((p) => p !== id) }))}
          />
        ))}
        {pending.some((p) => p.command.type === "publish_note") && <p className="text-warn">A partilha da nota aguarda o mestre.</p>}
      </section>

      <section className="flex flex-col gap-2">
        <h3 className="text-heading">Compartilhadas comigo</h3>
        {!shared.length && <Empty>Ninguém compartilhou uma nota com você.</Empty>}
        {shared.map(([author, content]) => (
          <article key={author} className="rounded-card border border-line bg-surface-elevated p-3">
            <strong>{view.members[author]?.name ?? "Alguém que saiu"}</strong>
            <p className="whitespace-pre-wrap break-words">{content}</p>
          </article>
        ))}
      </section>
    </div>
  );
}
