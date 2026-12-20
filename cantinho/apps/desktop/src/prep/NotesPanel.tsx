import { ChevronRight, Clock3, Crown, Inbox, LockKeyhole, NotebookPen, Users } from "lucide-react";
import { editNote, type Run } from "../core/api";
import type { Note, Snapshot, View } from "../core/types";
import { color } from "../game/chat";
import { CommitArea } from "../ui/Commit";
import { AlmanacArt } from "./AlmanacArt";
import "./prep.css";

type Props = { view: View; snapshot: Snapshot; run: Run };

function Author({ view, id }: { view: View; id: string }) {
  const name = view.members[id]?.name ?? "Alguém que saiu";
  return (
    <>
      <span aria-hidden className="grid size-7 shrink-0 place-items-center rounded-full text-body-sm font-semibold"
        style={{ color: color(view, id), background: "color-mix(in srgb, currentColor 14%, transparent)" }}>
        {id === view.gm ? <Crown size={15} /> : Array.from(name)[0]?.toUpperCase()}
      </span>
      <span className="min-w-0 flex-1 truncate font-medium" title={name}>{name}</span>
      {id === view.gm && <span className="text-body-sm text-ink-faint">Mestre</span>}
    </>
  );
}

export function NotesPanel({ view, snapshot, run }: Props) {
  const { note, pending } = snapshot;
  const edit = (change: (now: Note) => Note) => run(() => editNote(view.campaign, change));
  const others = Object.keys(view.members).filter((id) => id !== view.you);
  const shared = Object.entries(view.notes);
  const waiting = pending.some((p) => p.command.type === "publish_note");
  const privateNote = !note.with_gm && note.with.length === 0;

  return (
    <div className="flex flex-col gap-5">
      <section className="flex flex-col gap-3">
        <header className="flex flex-wrap items-center justify-between gap-2">
          <h3 className="section-title"><NotebookPen size={17} /> Minha nota</h3>
          <span className="flex items-center gap-1.5 rounded-full bg-accent-soft px-2.5 py-1 text-xs text-accent">
            {waiting ? <><Clock3 size={13} /> Pendente</> : privateNote ? <><LockKeyhole size={13} /> Privada</> : <><Users size={13} /> Compartilhada</>}
          </span>
        </header>
        <CommitArea
          label=""
          aria-label="Minha nota"
          className="prep-paper min-h-32 resize-y"
          rows={6}
          maxLength={20000}
          placeholder="Pistas, suspeitas, objetivos…"
          value={note.content}
          onCommit={(content) => edit((now) => ({ ...now, content }))}
        />
        {waiting && <p role="status" className="text-body-sm text-warn">A alteração aguarda confirmação do mestre.</p>}
        <fieldset className="min-w-0">
          <legend className="mb-1 text-body-sm font-semibold text-ink">Quem pode ler</legend>
          <p className="mb-2 text-body-sm text-ink-faint">Sem compartilhar, a nota fica só neste PC.</p>
          <div className="flex max-h-52 flex-col gap-1 overflow-y-auto">
            {others.map((id) => {
              const gm = id === view.gm;
              const checked = gm ? note.with_gm : note.with.includes(id);
              return (
                <label key={id} className={`flex cursor-pointer items-center gap-2 rounded-control px-2.5 py-2 hover:bg-surface-hover focus-within:ring-1 focus-within:ring-inset focus-within:ring-accent ${checked ? "bg-selected" : "bg-surface-elevated/65"}`}>
                  <Author view={view} id={id} />
                  <input
                    type="checkbox"
                    className="shrink-0"
                    aria-label={gm ? "O mestre pode ler" : `Compartilhar com ${view.members[id].name}`}
                    checked={checked}
                    onChange={(event) => {
                      const on = event.target.checked;
                      void edit((now) => gm
                        ? { ...now, with_gm: on }
                        : { ...now, with: on ? [...now.with, id] : now.with.filter((p) => p !== id) });
                    }}
                  />
                </label>
              );
            })}
          </div>
        </fieldset>
      </section>

      <section className="flex flex-col gap-2.5">
        <h3 className="section-title"><Inbox size={17} /> Compartilhadas comigo
          {!!shared.length && <span className="ml-auto text-body-sm text-accent">{shared.length}</span>}
        </h3>
        {!shared.length && (
          <div className="prep-cover flex items-center gap-1 rounded-card border border-line pr-3">
            <AlmanacArt kind="letter" />
            <p className="text-body-sm text-ink-dim">Ninguém compartilhou uma nota com você ainda.</p>
          </div>
        )}
        {shared.map(([author, content]) => (
          <details key={author} open className="prep-list rounded-card border border-line bg-surface-elevated/65">
            <summary className="flex items-center gap-2 rounded-card p-3 hover:bg-surface-hover">
              <Author view={view} id={author} />
              <ChevronRight size={16} className="prep-arrow shrink-0 text-accent" />
            </summary>
            <p className="mx-3 whitespace-pre-wrap border-t border-line py-3 leading-relaxed [overflow-wrap:anywhere]">{content || "Nota em branco."}</p>
          </details>
        ))}
      </section>
    </div>
  );
}
