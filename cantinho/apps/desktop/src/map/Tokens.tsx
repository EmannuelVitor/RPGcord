// Os pinos: desenho, cartão de um pino e como pôr um novo.
import { Eye, EyeOff, Lock, Plus, Trash2, Unlock, UserRound, X } from "lucide-react";
import { useState } from "react";
import { core, editToken, enqueue, newId, type Run } from "../core/api";
import { upload, useImage } from "../core/image";
import type { Token, TokenKind, View } from "../core/types";
import { MonsterSheetEditor } from "../prep/MonsterSheetEditor";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import type { Point } from "./geometry";
import { heroOf, isGm, mine, newToken, tokenName } from "./pieces";
import type { useDrag } from "./useDrag";

type Drag = ReturnType<typeof useDrag>;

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
      className={`${inert ? "pointer-events-none" : ""} absolute flex -translate-x-1/2 -translate-y-1/2 flex-col items-center ${movable ? "cursor-grab" : "cursor-pointer"} ${token.hidden ? "opacity-50" : ""}`}
      style={{ left: `${at.x}%`, top: `${at.y}%` }}
      {...drag.bind(token, movable, onTap)}
    >
      <span className="relative flex size-9 items-center justify-center overflow-hidden rounded-full border-2 border-ink font-semibold" style={{ backgroundColor: token.color }}>
        {url ? <img src={url} alt="" draggable={false} className="size-full object-cover" /> : name.slice(0, 2).toUpperCase()}
      </span>
      <span className="flex max-w-28 items-center gap-1 rounded-control bg-scrim px-1 text-micro">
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
  const hero = heroOf(view, token);
  const players = hero?.controllers.map((id) => view.members[id]?.name).filter(Boolean).join(" / ");
  const campaign = view.campaign;
  const name = tokenName(view, token);
  return (
    <div className="absolute bottom-3 right-3 flex max-h-[calc(100%-1.5rem)] w-80 flex-col gap-2 overflow-y-auto rounded-card border border-line-strong bg-surface p-3">
      <header className="flex items-center justify-between gap-2">
        <div className="min-w-0">
          <strong className="block truncate">{name}</strong>
          <small className="text-ink-faint">{"monster" in token.kind ? "Criatura do mestre" : players || "Herói"}</small>
        </div>
        <button type="button" aria-label="Fechar cartão" className="cursor-pointer" onClick={onClose}>
          <X size={16} />
        </button>
      </header>
      {handles && (
        <div className="flex flex-wrap gap-2">
          <Button onClick={() => void run(() => enqueue(campaign, { type: "lock_token", id: token.id, locked: !token.locked_by }))}>
            {token.locked_by ? <><Unlock size={14} /> Liberar</> : <><Lock size={14} /> Fixar</>}
          </Button>
          {gm && (
            <Button onClick={() => void run(() => editToken(campaign, token.id, (now) => ({ ...now, hidden: !now.hidden })))}>
              {token.hidden ? <><Eye size={14} /> Mostrar</> : <><EyeOff size={14} /> Ocultar</>}
            </Button>
          )}
          <Button onClick={() => setRemoving(true)}>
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
      <Button tone="primary" disabled={busy} onClick={() => void mineToPlace()}>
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
        onClick={() => {
          setName("");
          setFile(undefined);
          setAsking(true);
        }}
      >
        <Plus size={14} /> Pino de criatura
      </Button>
      {asking && (
        <Dialog title="Pino de criatura" confirm="Colocar" onCancel={() => setAsking(false)} onConfirm={() => void create()}>
          <Field label="Nome" value={name} maxLength={100} autoFocus required onChange={(e) => setName(e.target.value)} />
          <Field label="Cor" type="color" className="h-10" value={color} onChange={(e) => setColor(e.target.value)} />
          <Field label="Imagem (opcional)" type="file" accept="image/*" onChange={(e) => setFile(e.target.files?.[0])} />
        </Dialog>
      )}
    </>
  );
}
