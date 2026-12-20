import { FilePenLine, ImagePlus, MapPin, ScrollText, Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import { core, deleteCreature, editCreature, newId, type Run, withCreature } from "../core/api";
import { upload, useImage } from "../core/image";
import type { Creature, Id, View } from "../core/types";
import { TemplateEditor } from "../game/TemplateEditor";
import { newToken } from "../map/pieces";
import { Button, IconButton } from "../ui/Button";
import { Commit } from "../ui/Commit";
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
      {!creature && (
        <div className="prep-cover flex flex-col gap-3 rounded-card border border-line p-3.5">
          <div className="flex items-center gap-3">
            <span className="grid size-10 shrink-0 place-items-center rounded-control bg-accent-soft text-accent"><ScrollText size={22} /></span>
            <div className="min-w-0">
              <h3 className="eyebrow text-ink-dim">Modelo de ficha</h3>
              <p className="truncate font-display text-base font-semibold" title={view.template.name}>{view.template.name}</p>
            </div>
          </div>
          <Button tone="soft" onClick={() => setTemplate(true)}><FilePenLine size={16} /> Editar modelo</Button>
        </div>
      )}
      <Roster
        kind="monster"
        items={Object.values(creatures).map((c) => ({ id: c.id, name: c.name, detail: `Nível ${c.sheet.level} · ${c.sheet.hp} PV`, color: c.color }))}
        selected={creature?.id}
        onSelect={setSelected}
        onCreate={create}
      >
        {creature && <CreatureEditor key={creature.id} view={view} creature={creature} run={run} />}
      </Roster>
    </div>
  );
}

function CreatureEditor({ view, creature, run }: { view: View; creature: Creature; run: Run }) {
  const [placed, setPlaced] = useState(false);
  const [busy, setBusy] = useState(false);
  const picker = useRef<HTMLInputElement>(null);
  const url = useImage(creature.image?.hash);
  const edit = (change: (now: Creature) => Creature) => run(() => editCreature(view.campaign, creature.id, change));
  const place = async () => {
    setPlaced(false);
    setBusy(true);
    setPlaced(await run(() => withCreature(view.campaign, creature.id, ({ name, image, sheet, color }) => ({ type: "save_token", token: newToken({ monster: { name, image, sheet } }, color) }))));
    setBusy(false);
  };
  const choose = async (file?: File) => {
    if (!file) return;
    setBusy(true);
    await run(async () => {
      const image = await upload(file);
      await editCreature(view.campaign, creature.id, (now) => ({ ...now, image }));
    });
    setBusy(false);
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="panel-block flex flex-col gap-3">
        <div className="flex items-center gap-3">
          <span aria-hidden className="grid size-12 shrink-0 place-items-center overflow-hidden rounded-full border-2 bg-bg font-display text-lg font-semibold" style={{ borderColor: creature.color }}>
            {url ? <img src={url} alt="" className="size-full object-cover" /> : creature.initials}
          </span>
          <div className="min-w-0 flex-1">
            <Commit label="Nome" value={creature.name} maxLength={100} onCommit={(name) => edit((now) => ({ ...now, name }))} />
          </div>
        </div>
        <div className="flex flex-wrap items-end gap-2">
          <Commit label="Cor do pino" type="color" className="h-10 w-full cursor-pointer p-1" value={creature.color} onCommit={(color) => edit((now) => ({ ...now, color }))} />
          <input ref={picker} type="file" accept="image/*" hidden onChange={(e) => {
            void choose(e.target.files?.[0]);
            e.target.value = "";
          }} />
          <div className="flex grow items-center gap-1">
            <Button className="min-h-10 grow px-2 text-body-sm" disabled={busy} onClick={() => picker.current?.click()}>
              <ImagePlus size={15} /> {creature.image ? "Trocar imagem" : "Imagem"}
            </Button>
            {creature.image && (
              <IconButton label="Tirar a imagem" danger disabled={busy} onClick={() => void edit((now) => ({ ...now, image: null }))}><Trash2 size={15} /></IconButton>
            )}
          </div>
        </div>
        <Button tone="primary" disabled={busy} onClick={() => void place()}><MapPin size={16} /> Pôr no mapa</Button>
        {placed && <span role="status" className="text-center text-body-sm text-ok">Pino no centro do mapa.</span>}
      </div>
      <MonsterSheetEditor sheet={creature.sheet} onChange={(change) => edit((now) => ({ ...now, sheet: change(now.sheet) }))} />
      <DeleteButton label="Apagar criatura" name={creature.name} onConfirm={() => void run(() => deleteCreature(view.campaign, creature.id))} />
    </div>
  );
}
