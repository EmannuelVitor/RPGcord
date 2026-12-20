import { Eye, ImagePlus, Plus, ScrollText, Trash2, Users } from "lucide-react";
import { useState } from "react";
import { core, editSheet, newId, type Run } from "../core/api";
import type { Category, Command, Id, Snapshot, View } from "../core/types";
import { isGm } from "../map/pieces";
import { Button } from "../ui/Button";
import { Check } from "../ui/Check";
import { upload, useImage } from "../core/image";
import { Commit } from "../ui/Commit";
import { Dialog } from "../ui/Dialog";
import { Select } from "../ui/Select";
import { CATEGORIES, CATEGORY_ICONS } from "./categories";
import { SheetField } from "./SheetField";
import { shownSheet } from "./sheets";
import { Empty } from "../ui/Empty";

type Props = { view: View; pending: Snapshot["pending"]; run: Run };

export function SheetPanel({ view, pending, run }: Props) {
  const [selected, setSelected] = useState<Id>();
  const [shown, setShown] = useState<Id>();
  const [deleting, setDeleting] = useState<Id>();
  const [busy, setBusy] = useState(false);
  const gm = isGm(view);
  const characters = Object.values(view.characters);
  const id = shownSheet(view, selected, shown);
  // a que apareceu fica, para a ficha de outra pessoa não tomar o lugar dela
  if (id !== shown) setShown(id);
  const character = id ? view.characters[id] : undefined;
  const readOnly = !gm && !character?.controllers.includes(view.you);
  const canCreate = gm || !characters.some((c) => c.owner === view.you);
  const doomed = deleting ? view.characters[deleting] : undefined;
  const send = (command: Command) => run(() => core.execute(view.campaign, command));
  const portrait = useImage(character?.image?.hash);

  const create = async () => {
    setBusy(true);
    const created = newId();
    const name = gm ? "Novo personagem" : (view.members[view.you]?.name ?? "Herói");
    if (await send({ type: "create_character", id: created, owner: null, name, fields: {} })) setSelected(created);
    setBusy(false);
  };

  return (
    <div className="flex flex-col gap-5">
      <div className="flex flex-col gap-3">
        {!character && <Empty>Nenhuma ficha ainda.</Empty>}
        <div className="flex flex-wrap items-end gap-2">
          {character && (
            <div className="min-w-0 grow basis-32">
              <Select label="Ficha" value={character.id} options={Object.fromEntries(characters.map((c) => [c.id, c.name || "Sem nome"]))} onChange={setSelected} />
            </div>
          )}
          {canCreate && (
            <Button tone={character ? "soft" : "primary"} disabled={busy} className="min-h-10 grow" onClick={() => void create()}>
              <Plus size={16} /> {gm ? "Nova ficha" : "Criar minha ficha"}
            </Button>
          )}
        </div>
        {pending.some((p) => p.command.type === "create_character" || p.command.type === "update_character") && (
          <p role="status" className="rounded-control bg-warn-soft p-2 text-body-sm text-warn">Há mudanças na ficha aguardando o mestre.</p>
        )}
      </div>

      {character && (
        <fieldset key={character.id} disabled={readOnly} className="flex min-w-0 flex-col gap-5">
          <section className="flex flex-col gap-3 rounded-card border border-accent/20 bg-linear-to-br from-selected to-surface p-3">
            <div className="flex items-center gap-3">
              <div className="relative grid size-12 shrink-0 place-items-center text-accent" aria-hidden>
                <svg viewBox="0 0 48 48" fill="none" stroke="currentColor" className="absolute inset-0">
                  <path d="M24 2 42 9V26Q42 36 24 46Q6 36 6 26V9Z" fill="currentColor" fillOpacity=".08" />
                  <path d="M24 6 38 12V26Q38 34 24 42Q10 34 10 26V12Z" opacity=".4" />
                </svg>
                <span className="mb-1 font-display text-lg font-semibold text-ink">{Array.from(character.name)[0]?.toUpperCase() || "?"}</span>
              </div>
              <div className="min-w-0 flex-1">
                <p className="eyebrow flex items-center gap-1.5 text-accent"><ScrollText size={13} /> Modelo</p>
                <p className="truncate font-display text-base font-semibold" title={view.template.name}>{view.template.name}</p>
              </div>
              {!readOnly && character.image && (
                <Button tone="ghost" onClick={() => void send({ type: "set_portrait", id: character.id, image: null })}>Tirar imagem</Button>
              )}
            </div>
            {portrait && <img src={portrait} alt={`Imagem de ${character.name}`} className="max-h-56 rounded-card object-contain" />}
            {!readOnly && (
              <label className="flex cursor-pointer items-center gap-1.5 text-body-sm text-accent">
                <ImagePlus size={15} /> {character.image ? "Trocar imagem" : "Imagem da personagem"}
                <input type="file" accept="image/*" className="sr-only" onChange={(e) => {
                  const file = e.target.files?.[0];
                  e.target.value = "";
                  if (file) void run(async () => core.execute(view.campaign, { type: "set_portrait", id: character.id, image: await upload(file) }));
                }} />
              </label>
            )}
            <Commit label="Nome do personagem" value={character.name} maxLength={100} onCommit={(name) => send({ type: "update_character", id: character.id, name, fields: {} })} />
            {readOnly && <p className="flex items-center gap-1.5 text-body-sm text-ink-dim"><Eye size={15} /> Somente leitura</p>}
          </section>
          {(Object.keys(CATEGORIES) as Category[]).map((category) => {
            const fields = view.template.fields.filter((field) => field.category === category);
            if (!fields.length) return null;
            const Icon = CATEGORY_ICONS[category];
            return (
              <section key={category} className="flex flex-col gap-2.5">
                <h3 className="section-title"><Icon size={17} />{CATEGORIES[category]}</h3>
                <div className="grid grid-cols-2 gap-3">
                  {fields.map((field) => (
                    <SheetField key={`${field.id}:${field.type}`} field={field} value={character.fields[field.id]} onChange={(change) => run(() => editSheet(view.campaign, character.id, field.id, change))} />
                  ))}
                </div>
              </section>
            );
          })}
        </fieldset>
      )}

      {character && gm && (
        <section className="panel-block flex flex-col gap-2.5">
          <h3 className="section-title"><Users size={17} /> Quem joga</h3>
          {Object.entries(view.members).map(([player, member]) => (
            <Check
              key={player}
              label={member.name}
              checked={member.character === character.id}
              onChange={(on) => void send({ type: "link_character", player, character: on ? character.id : null })}
            />
          ))}
        </section>
      )}
      {character && (gm || character.owner === view.you) && (
        <Button tone="ghost" className="self-start text-danger" onClick={() => setDeleting(character.id)}>
          <Trash2 size={14} /> Apagar ficha
        </Button>
      )}
      {doomed && (
        <Dialog
          title={`Apagar a ficha “${doomed.name || "Sem nome"}”?`}
          confirm="Apagar"
          tone="danger"
          onCancel={() => setDeleting(undefined)}
          onConfirm={() => {
            setDeleting(undefined);
            void send({ type: "delete_character", id: doomed.id });
          }}
        >
          <p>O pino desta ficha sai do mapa. Não dá para desfazer.</p>
        </Dialog>
      )}
    </div>
  );
}
