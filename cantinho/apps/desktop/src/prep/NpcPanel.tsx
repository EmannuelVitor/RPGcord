// Os NPCs do mestre. Nunca saem deste PC.
import { useState } from "react";
import { core, deleteNpc, editNpc, newId, type Run } from "../core/api";
import type { Id, Npc, View } from "../core/types";
import { Commit, CommitArea } from "../ui/Commit";
import { DeleteButton } from "./DeleteButton";
import { Roster } from "./Roster";

const LINES = [
  ["role", "Papel ou ocupação", 120],
  ["location", "Localização", 120],
] as const;

const TEXTS = [
  ["description", "Resumo narrativo", 4000],
  ["appearance", "Aparência", 2000],
  ["personality", "Personalidade", 2000],
  ["goals", "Objetivos e motivações", 2000],
  ["notes", "Anotações privadas", 10000],
] as const;

export function NpcPanel({ view, npcs, run }: { view: View; npcs: Record<Id, Npc>; run: Run }) {
  const [selected, setSelected] = useState<Id>();
  const npc = selected ? npcs[selected] : undefined;

  const create = async () => {
    const id = newId();
    if (await run(() => core.execute(view.campaign, { type: "save_npc", npc: { id, name: "Novo NPC" } }))) setSelected(id);
  };
  const save = (id: Id, change: Partial<Npc>) => run(() => editNpc(view.campaign, id, (now) => ({ ...now, ...change })));

  return (
    <div className="flex flex-col gap-5">
      <Roster
        items={Object.values(npcs).map((n) => ({ id: n.id, name: n.name, detail: [n.role, n.location].filter(Boolean).join(" · "), terms: n.tags }))}
        selected={npc?.id}
        create="Novo NPC"
        empty="Nenhum NPC ainda."
        onSelect={setSelected}
        onCreate={() => void create()}
      />
      {npc && (
        <section key={npc.id} className="flex flex-col gap-3">
          <Commit label="Nome" value={npc.name} maxLength={100} onCommit={(name) => save(npc.id, { name })} />
          {LINES.map(([key, label, max]) => (
            <Commit key={key} label={label} value={npc[key]} maxLength={max} onCommit={(value) => save(npc.id, { [key]: value })} />
          ))}
          {TEXTS.map(([key, label, max]) => (
            <CommitArea key={key} label={label} rows={3} value={npc[key]} maxLength={max} onCommit={(value) => save(npc.id, { [key]: value })} />
          ))}
          <Commit label="Tags, separadas por vírgula" value={npc.tags.join(", ")} onCommit={(value) => save(npc.id, { tags: value.split(",") })} />
          <DeleteButton label="Apagar NPC" name={npc.name} onConfirm={() => void run(() => deleteNpc(view.campaign, npc.id))} />
        </section>
      )}
    </div>
  );
}
