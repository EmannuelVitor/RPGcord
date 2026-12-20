import { Drama, FileLock2, MapPin, Tag, UserRound } from "lucide-react";
import { useState } from "react";
import { core, deleteNpc, editNpc, newId, type Run } from "../core/api";
import type { Id, Npc, View } from "../core/types";
import { Commit, CommitArea } from "../ui/Commit";
import { DeleteButton } from "./DeleteButton";
import { Roster } from "./Roster";

const TRAITS = [
  ["description", "Resumo narrativo", 4000, "Como essa pessoa conhece o grupo?"],
  ["appearance", "Aparência", 2000, "O que chama a atenção de longe?"],
  ["personality", "Personalidade", 2000, "Jeito de falar, gestos e manias…"],
  ["goals", "Objetivos e motivações", 2000, "O que ela procura?"],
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
    <Roster
      kind="npc"
      items={Object.values(npcs).map((n) => ({ id: n.id, name: n.name, detail: [n.role, n.location].filter(Boolean).join(" · "), tags: n.tags }))}
      selected={npc?.id}
      onSelect={setSelected}
      onCreate={create}
    >
      {npc && (
        <div key={npc.id} className="flex flex-col gap-5">
          <div className="panel-block flex flex-col gap-3">
            <h3 className="section-title"><UserRound size={17} /> Identidade</h3>
            <Commit label="Nome" value={npc.name} maxLength={100} onCommit={(name) => save(npc.id, { name })} />
            <Commit label="Papel ou ocupação" value={npc.role} maxLength={120} placeholder="Ex. cartógrafa" onCommit={(role) => save(npc.id, { role })} />
            <Commit label="Localização" before={<span className="grid w-9 shrink-0 place-items-center bg-accent-soft text-accent"><MapPin size={16} /></span>} value={npc.location} maxLength={120} onCommit={(location) => save(npc.id, { location })} />
            <Commit label="Tags" before={<span className="grid w-9 shrink-0 place-items-center bg-accent-soft text-accent"><Tag size={16} /></span>} placeholder="Separe por vírgulas" value={npc.tags.join(", ")} onCommit={(value) => save(npc.id, { tags: value.split(",") })} />
          </div>
          <section className="flex flex-col gap-3">
            <h3 className="section-title"><Drama size={17} /> Interpretação</h3>
            {TRAITS.map(([key, label, max, placeholder]) => (
              <CommitArea key={key} label={label} rows={3} value={npc[key]} maxLength={max} placeholder={placeholder} onCommit={(value) => save(npc.id, { [key]: value })} />
            ))}
          </section>
          <section className="flex flex-col gap-2">
            <h3 className="section-title"><FileLock2 size={17} /> Anotações privadas</h3>
            <CommitArea label="" aria-label="Anotações privadas" rows={4} value={npc.notes} maxLength={10000} placeholder="Segredos e pistas para revelar depois…" onCommit={(notes) => save(npc.id, { notes })} />
          </section>
          <DeleteButton label="Apagar NPC" name={npc.name} onConfirm={() => void run(() => deleteNpc(view.campaign, npc.id))} />
        </div>
      )}
    </Roster>
  );
}
