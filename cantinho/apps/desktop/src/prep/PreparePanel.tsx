// Preparar mesa: o modelo de ficha e o bestiário do mestre.
import { MapPin, Settings2 } from "lucide-react";
import { useState } from "react";
import { core, deleteCreature, editCreature, newId, type Run, withCreature } from "../core/api";
import { upload } from "../core/image";
import type { Creature, Id, View } from "../core/types";
import { TemplateEditor } from "../game/TemplateEditor";
import { newToken } from "../map/pieces";
import { Button } from "../ui/Button";
import { Commit } from "../ui/Commit";
import { Field } from "../ui/Field";
import { DeleteButton } from "./DeleteButton";
import { MonsterSheetEditor } from "./MonsterSheetEditor";
import { Roster } from "./Roster";

export function PreparePanel({ view, creatures, run }: { view: View; creatures: Record<Id, Creature>; run: Run }) {
  const [selected, setSelected] = useState<Id>();
  const [template, setTemplate] = useState(false);
  const creature = selected ? creatures[selected] : undefined;

  if (template) return <TemplateEditor key={view.template.version} view={view} run={run} onClose={() => setTemplate(false)} />;

  const create = async () => {
    const id = newId();
    if (await run(() => core.execute(view.campaign, { type: "save_creature", creature: { id, name: "Nova criatura" } }))) setSelected(id);
  };

  return (
    <div className="flex flex-col gap-5">
      <section className="flex flex-col gap-2">
        <h3 className="text-heading">Modelo de ficha</h3>
        <p className="text-ink-faint">{view.template.name}</p>
        <Button className="self-start" onClick={() => setTemplate(true)}>
          <Settings2 size={14} /> Editar modelo
        </Button>
      </section>
      <h3 className="text-heading">Bestiário</h3>
      <Roster
        items={Object.values(creatures).map((c) => ({ id: c.id, name: c.name, detail: `Nível ${c.sheet.level} · ${c.sheet.hp} PV` }))}
        selected={creature?.id}
        create="Nova criatura"
        empty="O bestiário está vazio."
        onSelect={setSelected}
        onCreate={() => void create()}
      />
      {creature && <CreatureEditor key={creature.id} view={view} creature={creature} run={run} />}
    </div>
  );
}

function CreatureEditor({ view, creature, run }: { view: View; creature: Creature; run: Run }) {
  const [placed, setPlaced] = useState(false);
  const edit = (change: (now: Creature) => Creature) => run(() => editCreature(view.campaign, creature.id, change));
  const place = async () => {
    setPlaced(false);
    setPlaced(await run(() => withCreature(view.campaign, creature.id, ({ name, image, sheet, color }) => ({ type: "save_token", token: newToken({ monster: { name, image, sheet } }, color) }))));
  };

  return (
    <section className="flex flex-col gap-3">
      <Commit label="Nome" value={creature.name} maxLength={100} onCommit={(name) => edit((now) => ({ ...now, name }))} />
      <Commit label="Cor do pino" type="color" className="h-10" value={creature.color} onCommit={(color) => edit((now) => ({ ...now, color }))} />
      <Field
        label={creature.image ? "Trocar a imagem" : "Imagem (opcional)"}
        type="file"
        accept="image/*"
        onChange={(event) => {
          const input = event.target;
          const file = input.files?.[0];
          if (!file) return;
          void run(async () => {
            const image = await upload(file);
            await editCreature(view.campaign, creature.id, (now) => ({ ...now, image }));
          }).then(() => (input.value = ""));
        }}
      />
      {creature.image && <Button className="self-start" onClick={() => void edit((now) => ({ ...now, image: null }))}>Tirar a imagem</Button>}
      <div className="flex items-center gap-2">
        <Button tone="primary" onClick={() => void place()}>
          <MapPin size={14} /> Pôr no mapa
        </Button>
        {placed && <span className="text-ink-faint">Pino no centro do mapa.</span>}
      </div>
      <MonsterSheetEditor sheet={creature.sheet} onChange={(change) => edit((now) => ({ ...now, sheet: change(now.sheet) }))} />
      <DeleteButton label="Apagar criatura" name={creature.name} onConfirm={() => void run(() => deleteCreature(view.campaign, creature.id))} />
    </section>
  );
}
