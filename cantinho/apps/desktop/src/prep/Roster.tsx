import { ArrowLeft, BookMarked, ChevronRight, LockKeyhole, Plus, Search, SearchX, Users } from "lucide-react";
import { type ReactNode, useLayoutEffect, useRef, useState } from "react";
import { Button } from "../ui/Button";
import { inputStyle } from "../ui/Field";
import { AlmanacArt } from "./AlmanacArt";
import "./prep.css";

type Item = { id: string; name: string; detail: string; tags?: string[]; color?: string };
type Props = {
  kind: "npc" | "monster";
  items: Item[];
  selected?: string;
  onSelect: (id?: string) => void;
  onCreate: () => Promise<void>;
  children: ReactNode;
};

const searchable = (text: string) => text.toLocaleLowerCase("pt-BR").normalize("NFD").replace(/\p{M}/gu, "");

/** A consulta continua preenchida quando o mestre volta da edição. */
export function Roster({ kind, items, selected, onSelect, onCreate, children }: Props) {
  const [query, setQuery] = useState("");
  const [creating, setCreating] = useState(false);
  const back = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const previous = useRef(selected);
  const npc = kind === "npc";
  const title = npc ? "NPCs da campanha" : "Bestiário";
  const create = npc ? "Novo NPC" : "Nova criatura";

  useLayoutEffect(() => {
    if (selected) back.current?.focus();
    else if (previous.current) {
      const last = list.current?.querySelector<HTMLButtonElement>(`[data-entry="${CSS.escape(previous.current)}"]`);
      (last ?? search.current)?.focus();
    }
    previous.current = selected;
  }, [selected]);

  if (selected) return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <button type="button" ref={back} className="inline-flex min-h-9 cursor-pointer items-center gap-1.5 rounded-control px-2 text-body-sm font-medium text-accent hover:bg-selected" onClick={() => onSelect()}>
          <ArrowLeft size={16} /> {npc ? "Todos os NPCs" : "Bestiário"}
        </button>
        <span className="flex items-center gap-1.5 text-xs text-ink-faint"><LockKeyhole size={13} /> Só o mestre</span>
      </div>
      {children}
    </div>
  );

  const term = searchable(query.trim());
  const shown = items
    .filter((item) => [item.name, item.detail, ...(item.tags ?? [])].some((text) => searchable(text).includes(term)))
    .sort((a, b) => a.name.localeCompare(b.name, "pt-BR"));

  return (
    <section className="flex min-w-0 flex-col gap-3">
      <header className="flex items-center justify-between gap-2">
        <h3 className="section-title">
          {npc ? <Users size={17} /> : <BookMarked size={17} />} {title}
        </h3>
        <span className="rounded-control bg-accent-soft px-2 py-0.5 font-mono text-xs text-accent" aria-live="polite">
          {term ? `${shown.length} / ${items.length}` : items.length}
        </span>
      </header>
      {!items.length ? (
        <div className="prep-cover flex flex-col items-center gap-2 rounded-card border border-line px-4 py-5 text-center">
          <AlmanacArt kind={kind} />
          <strong className="font-display text-base">{npc ? "Nenhum NPC ainda" : "O bestiário está vazio"}</strong>
          <p className="max-w-64 text-body-sm text-ink-dim">{npc
            ? "Guarde nomes, histórias e segredos de quem o grupo encontrar."
            : "Prepare criaturas e suas habilidades antes de colocá-las no mapa."}</p>
        </div>
      ) : (
        <label className="relative flex items-center">
          <Search size={16} className="pointer-events-none absolute left-3 text-ink-faint" />
          <input ref={search} aria-label={npc ? "Buscar NPCs" : "Buscar criaturas"} type="search"
            className={`${inputStyle} h-10 w-full min-w-0 pl-9 text-body-sm`}
            placeholder={npc ? "Nome, papel, local ou tag" : "Buscar criatura"}
            value={query} onChange={(e) => setQuery(e.target.value)}
          />
        </label>
      )}
      <Button tone="primary" className="w-full" disabled={creating} onClick={() => {
        setCreating(true);
        void onCreate().finally(() => setCreating(false));
      }}>
        <Plus size={16} /> {create}
      </Button>
      {!shown.length && !!items.length && (
        <div className="flex flex-col items-center gap-2 py-6 text-body-sm text-ink-dim">
          <SearchX size={26} className="text-accent" /> Nada corresponde à busca.
          <Button tone="soft" onClick={() => setQuery("")}>Limpar busca</Button>
        </div>
      )}
      {!!shown.length && (
        <ul ref={list} className="flex flex-col gap-2">
          {shown.map((item) => (
            <li key={item.id}>
              <button
                type="button" data-entry={item.id} title={item.name}
                className="group flex w-full cursor-pointer items-center gap-2.5 rounded-card border border-line bg-surface-elevated/60 p-2.5 text-left hover:border-line-strong hover:bg-surface-hover"
                onClick={() => onSelect(item.id)}
              >
                <span aria-hidden className={`flex size-10 shrink-0 items-center justify-center border bg-accent-soft font-display font-semibold text-accent ${npc ? "rounded-full border-line-strong" : "rounded-control border-2"}`} style={{ borderColor: item.color }}>
                  {item.name.trim().split(/\s+/).slice(0, 2).map((part) => Array.from(part)[0]).join("").toUpperCase()}
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-medium">{item.name}</span>
                  {item.detail && <span className="block truncate text-body-sm text-ink-dim">{item.detail}</span>}
                  {!!item.tags?.length && (
                    <span className="mt-1.5 flex gap-1">
                      {item.tags.slice(0, 2).map((tag) => <span key={tag} className="truncate rounded bg-accent-soft px-1.5 py-0.5 text-xs text-accent">{tag}</span>)}
                      {item.tags.length > 2 && <span className="self-center text-xs text-ink-faint">+{item.tags.length - 2}</span>}
                    </span>
                  )}
                </span>
                <ChevronRight size={16} className="shrink-0 text-ink-faint group-hover:text-accent" />
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
