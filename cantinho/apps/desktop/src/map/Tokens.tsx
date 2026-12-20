// Os pinos: desenho, cartão de um pino e como pôr um novo.
import { Eye, EyeOff, Lock, Plus, Skull, Trash2, Unlock, UserRound, X } from "lucide-react";
import { useState } from "react";
import { core, editToken, enqueue, newId, type Run } from "../core/api";
import { upload, useImage } from "../core/image";
import type { Token, TokenKind, View } from "../core/types";
import { MonsterSheetEditor } from "../prep/MonsterSheetEditor";
import { Button, IconButton } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import type { Point } from "./geometry";
import { heroOf, isGm, mine, newToken, tokenName } from "./pieces";
import type { useDrag } from "./useDrag";

type Drag = ReturnType<typeof useDrag>;

const initials = (name: string) => Array.from(name).slice(0, 2).join("").toUpperCase();

function PinPortrait({ name, color, url }: { name: string; color: string; url?: string }) {
  return (
    <span className="atlas-pin relative grid size-10 shrink-0 place-items-center overflow-hidden rounded-full border-2 border-ink font-display text-sm font-bold" style={{ backgroundColor: color }}>
      {url ? <img src={url} alt="" draggable={false} className="size-full object-cover" /> : (
        <span className="grid size-full place-items-center bg-bg-deep/35 text-white">{initials(name)}</span>
      )}
    </span>
  );
}

export function Pin({ view, token, drag, onTap }: { view: View; token: Token; drag: Drag; onTap: () => void }) {
  const url = useImage("monster" in token.kind ? token.kind.monster.image?.hash : undefined);
  const name = tokenName(view, token);
  const at: Point = drag.at(token);
  const movable = isGm(view) || (mine(view, token) && !token.locked_by);
  // uma criatura pode estar sob a névoa: para o jogador é só desenho, sem cursor nem cartão
  const inert = !isGm(view) && "monster" in token.kind;
  return (
    <button
      type="button"
      aria-label={inert ? undefined : name}
      aria-hidden={inert || undefined}
      tabIndex={inert ? -1 : undefined}
      className={`${inert ? "pointer-events-none" : ""} absolute flex -translate-x-1/2 -translate-y-1/2 flex-col items-center rounded-full ${movable ? "cursor-grab active:cursor-grabbing" : "cursor-pointer"} ${token.hidden ? "opacity-50" : ""}`}
      style={{ left: `${at.x}%`, top: `${at.y}%` }}
      onClick={(event) => { if (!event.detail && !inert) onTap(); }}
      {...drag.bind(token, movable, onTap)}
    >
      <PinPortrait name={name} color={token.color} url={url} />
      <span className="absolute top-full mt-0.5 flex w-max max-w-28 items-center gap-1 rounded-md border border-white/10 bg-bg-deep/90 px-1.5 text-meta font-medium">
        {token.hidden && <EyeOff size={10} />}
        {token.locked_by && <Lock size={9} />}
        <span className="truncate">{name}</span>
      </span>
    </button>
  );
}

type CardProps = { view: View; token: Token; run: Run; onClose: () => void };

export function TokenCard({ view, token, run, onClose }: CardProps) {
  const [removing, setRemoving] = useState(false);
  const gm = isGm(view);
  const handles = gm || mine(view, token);
  const url = useImage("monster" in token.kind ? token.kind.monster.image?.hash : undefined);
  const hero = heroOf(view, token);
  const players = hero?.controllers.map((id) => view.members[id]?.name).filter(Boolean).join(" / ");
  const campaign = view.campaign;
  const name = tokenName(view, token);
  return (
    <div role="region" aria-label={`Pino de ${name}`} className="atlas-editor flex flex-col gap-3 rounded-window border border-line-strong bg-surface p-3">
      <header className="flex items-center gap-3">
        <PinPortrait name={name} color={token.color} url={url} />
        <div className="min-w-0 flex-1">
          <h3 className="truncate text-lg" title={name}>{name}</h3>
          <p className="truncate text-body-sm text-ink-dim" title={players}>{"monster" in token.kind ? "Criatura do mestre" : players || "Herói"}</p>
        </div>
        <IconButton label="Fechar cartão" onClick={onClose}>
          <X size={16} />
        </IconButton>
      </header>
      {handles && (
        <div className="flex flex-wrap gap-1.5 border-t border-line pt-3 text-body-sm">
          <Button className="flex-1 px-2" tone={token.locked_by ? "soft" : "quiet"} onClick={() => void run(() => enqueue(campaign, { type: "lock_token", id: token.id, locked: !token.locked_by }))}>
            {token.locked_by ? <><Unlock size={14} /> Liberar</> : <><Lock size={14} /> Fixar</>}
          </Button>
          {gm && (
            <Button className="flex-1 px-2" tone={token.hidden ? "soft" : "quiet"} onClick={() => void run(() => editToken(campaign, token.id, (now) => ({ ...now, hidden: !now.hidden })))}>
              {token.hidden ? <><Eye size={14} /> Mostrar</> : <><EyeOff size={14} /> Ocultar</>}
            </Button>
          )}
          <Button className="px-2 text-danger" onClick={() => setRemoving(true)}>
            <Trash2 size={14} /> Tirar
          </Button>
        </div>
      )}
      {gm && "monster" in token.kind && token.kind.monster.sheet && <PinSheet view={view} id={token.id} monster={token.kind.monster} run={run} />}
      {removing && (
        <Dialog
          title={`Tirar “${name}” do mapa?`}
          confirm="Tirar"
          tone="danger"
          onCancel={() => setRemoving(false)}
          onConfirm={() => {
            setRemoving(false);
            void run(() => core.execute(campaign, { type: "delete_token", id: token.id })).then((done) => done && onClose());
          }}
        >
          <p>O pino sai do mapa e da iniciativa.</p>
        </Dialog>
      )}
    </div>
  );
}

type Monster = Extract<TokenKind, { monster: unknown }>["monster"];

/** A ficha de um pino de criatura, com o que os jogadores veem dela. Só o mestre a abre. */
function PinSheet({ view, id, monster, run }: { view: View; id: string; monster: Monster; run: Run }) {
  const edit = (change: (now: Monster) => Monster) =>
    run(() => editToken(view.campaign, id, (now) => ("monster" in now.kind ? { ...now, kind: { monster: change(now.kind.monster) } } : now)));
  const toggle = (key: string) =>
    void edit((now) => {
      const keys = now.revealed ?? [];
      return { ...now, revealed: keys.includes(key) ? keys.filter((k) => k !== key) : [...keys, key] };
    });
  return (
    <MonsterSheetEditor
      sheet={monster.sheet!}
      reveal={{ keys: monster.revealed ?? [], toggle }}
      onChange={(change) => edit((now) => ({ ...now, sheet: change(now.sheet!) }))}
    />
  );
}

export function AddToken({ view, run }: { view: View; run: Run }) {
  const [busy, setBusy] = useState(false);
  const [asking, setAsking] = useState(false);
  const [name, setName] = useState("");
  const [color, setColor] = useState("#b75252");
  const [file, setFile] = useState<File>();
  const campaign = view.campaign;

  if (!isGm(view)) {
    if (Object.values(view.tokens).some((token) => mine(view, token))) return null;
    const mineToPlace = async () => {
      setBusy(true);
      const done = await run(async () => {
        let character = Object.values(view.characters).find((c) => c.owner === view.you || c.controllers.includes(view.you))?.id;
        if (!character) {
          character = newId();
          const name = view.members[view.you]?.name ?? "Herói";
          await core.execute(campaign, { type: "create_character", id: character, owner: null, name, fields: {} });
        }
        await core.execute(campaign, { type: "save_token", token: newToken({ hero: { character } }) });
      });
      if (!done) setBusy(false);
    };
    return (
      <Button className="shrink-0 text-body-sm" tone="primary" disabled={busy} onClick={() => void mineToPlace()}>
        <UserRound size={14} /> Colocar meu pino
      </Button>
    );
  }

  const create = async () => {
    const done = await run(async () => {
      const image = file ? await upload(file) : null;
      await core.execute(campaign, { type: "save_token", token: newToken({ monster: { name, image } }, color) });
    });
    if (done) setAsking(false);
  };
  return (
    <>
      <Button
        className="atlas-dock shrink-0 text-body-sm hover:bg-surface-hover"
        onClick={() => {
          setName("");
          setFile(undefined);
          setAsking(true);
        }}
      >
        <Plus size={16} className="text-accent" /> Pino de criatura
      </Button>
      {asking && (
        <Dialog title="Pino de criatura" confirm="Colocar" onCancel={() => setAsking(false)} onConfirm={() => void create()}>
          <div className="panel-block flex items-center gap-3">
            <PinPortrait name={name || "?"} color={color} />
            <div className="min-w-0">
              <p className="flex items-center gap-1 text-body-sm text-ink-dim"><Skull size={14} /> Criatura</p>
              <p className="truncate font-medium">{name || "Novo pino"}</p>
            </div>
          </div>
          <div className="grid grid-cols-[1fr_4rem] gap-2">
            <Field label="Nome" value={name} maxLength={100} autoFocus required onChange={(e) => setName(e.target.value)} />
            <Field label="Cor" type="color" className="h-10 w-full cursor-pointer p-1" value={color} onChange={(e) => setColor(e.target.value)} />
          </div>
          <Field label="Imagem (opcional)" type="file" accept="image/*" onChange={(e) => setFile(e.target.files?.[0])} />
        </Dialog>
      )}
    </>
  );
}
