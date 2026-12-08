// A lista de um catálogo do mestre: busca, novo item e escolha.
import { Plus } from "lucide-react";
import { useState } from "react";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { Empty } from "../ui/Empty";

type Item = { id: string; name: string; detail: string; terms?: string[] };

type Props = { items: Item[]; selected?: string; create: string; empty: string; onSelect: (id: string) => void; onCreate: () => void };

export function Roster({ items, selected, create, empty, onSelect, onCreate }: Props) {
  const [query, setQuery] = useState("");
  const term = query.trim().toLocaleLowerCase("pt-BR");
  const shown = items
    .filter((item) => [item.name, item.detail, ...(item.terms ?? [])].some((text) => text.toLocaleLowerCase("pt-BR").includes(term)))
    .sort((a, b) => a.name.localeCompare(b.name, "pt-BR"));
  return (
    <section className="flex flex-col gap-2">
      <Field label="Buscar" type="search" value={query} onChange={(e) => setQuery(e.target.value)} />
      <Button className="self-start" onClick={onCreate}>
        <Plus size={14} /> {create}
      </Button>
      {!shown.length && <Empty>{items.length ? "Nada corresponde à busca." : empty}</Empty>}
      <ul className="flex max-h-52 flex-col gap-1 overflow-y-auto">
        {shown.map((item) => (
          <li key={item.id}>
            <button
              type="button"
              aria-current={item.id === selected || undefined}
              className={`w-full cursor-pointer rounded-control border px-3 py-1.5 text-left ${item.id === selected ? "border-accent bg-selected" : "border-transparent bg-surface-elevated hover:bg-surface-hover"}`}
              onClick={() => onSelect(item.id)}
            >
              <span className="block truncate">{item.name}</span>
              <small className="block truncate text-ink-faint">{item.detail}</small>
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
