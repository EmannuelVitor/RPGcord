import { Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import { core, editSheet, newId, type Run } from "../core/api";
import type { Category, Command, Id, Snapshot, View } from "../core/types";
import { isGm } from "../map/pieces";
import { Button } from "../ui/Button";
import { Check } from "../ui/Check";
import { Commit } from "../ui/Commit";
import { Dialog } from "../ui/Dialog";
import { Select } from "../ui/Select";
import { CATEGORIES } from "./categories";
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
  const doomed = deleting ? view.characters[deleting] : undefined;
  const send = (command: Command) => run(() => core.execute(view.campaign, command));

  const create = async () => {
    setBusy(true);
    const created = newId();
    const name = gm ? "Novo personagem" : (view.members[view.you]?.name ?? "Herói");
    if (await send({ type: "create_character", id: created, owner: null, name, fields: {} })) setSelected(created);
    setBusy(false);
  };

  return (
    <div className="flex flex-col gap-5">
      <section className="flex flex-col gap-2">
        {character && (
          <Select label="Ficha" value={character.id} options={Object.fromEntries(characters.map((c) => [c.id, c.name || "Sem nome"]))} onChange={setSelected} />
        )}
        <div className="flex flex-wrap gap-2">
          {(gm || !characters.some((c) => c.owner === view.you)) && (
            <Button disabled={busy} onClick={() => void create()}>
              <Plus size={14} /> {gm ? "Nova ficha" : "Criar minha ficha"}
            </Button>
          )}
        </div>
        {pending.some((p) => p.command.type === "create_character" || p.command.type === "update_character") && (
          <p className="text-warn">Há mudanças na ficha aguardando o mestre.</p>
        )}
        {!character && <Empty>Nenhuma ficha ainda.</Empty>}
      </section>

      {character && (
        <fieldset key={character.id} disabled={!gm && !character.controllers.includes(view.you)} className="flex min-w-0 flex-col gap-5 disabled:opacity-80">
          <section className="flex flex-col gap-2">
            <p className="text-ink-faint">{view.template.name}</p>
            <Commit label="Nome do personagem" value={character.name} maxLength={100} onCommit={(name) => send({ type: "update_character", id: character.id, name, fields: {} })} />
          </section>
          {(Object.keys(CATEGORIES) as Category[]).map((category) => {
            const fields = view.template.fields.filter((field) => field.category === category);
            if (!fields.length) return null;
            return (
              <section key={category} className="flex flex-col gap-3">
                <h3 className="text-heading">{CATEGORIES[category]}</h3>
                {fields.map((field) => (
                  <SheetField key={`${field.id}:${field.type}`} field={field} value={character.fields[field.id]} onChange={(change) => run(() => editSheet(view.campaign, character.id, field.id, change))} />
                ))}
              </section>
            );
          })}
        </fieldset>
      )}

      {character && gm && (
        <section className="flex flex-col gap-2">
          <h3 className="text-heading">Quem joga</h3>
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
        <Button className="self-start" onClick={() => setDeleting(character.id)}>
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
