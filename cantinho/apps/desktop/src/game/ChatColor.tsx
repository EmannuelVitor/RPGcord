import { Check, Clock3, LockKeyhole, Palette } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { core, type Run } from "../core/api";
import type { View } from "../core/types";
import { IconButton } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { CHAT_COLORS, colorIndex, GM_CHAT_COLOR, takenColors } from "./chat";
import { rollerName } from "./rolls";

type Props = { view: View; run: Run; waiting: boolean };

export function ChatColor({ view, run, waiting }: Props) {
  const [choice, choose] = useState<number>();
  const open = choice !== undefined;
  const checked = useRef<HTMLInputElement>(null);
  const [saving, setSaving] = useState(false);
  const current = colorIndex(view, view.you);
  const selected = choice ?? current;
  const taken = takenColors(view);
  const [label, tint] = CHAT_COLORS[selected];
  const name = rollerName(view, view.you, view.members[view.you].name);
  // Uma versão antiga do mestre ainda não reconhece o comando.
  const supported = view.you === view.gm || view.members[view.you].chat_color != null;

  useEffect(() => {
    if (open) checked.current?.focus();
  }, [open]);

  const save = async () => {
    if (saving || waiting || taken.has(selected)) return;
    if (selected === current) return choose(undefined);
    setSaving(true);
    if (await run(() => core.execute(view.campaign, { type: "set_chat_color", color: selected }))) choose(undefined);
    setSaving(false);
  };

  return (
    <>
      <IconButton
        label="Minha cor no chat"
        title={!supported ? "A mesa precisa da versão com cores de chat" : waiting ? "Cor aguardando o mestre" : "Minha cor no chat"}
        className="size-11 border border-line bg-surface-elevated"
        aria-haspopup="dialog"
        disabled={!supported || waiting || saving}
        onClick={() => choose(current)}
      >
        {waiting ? <Clock3 size={18} className="text-warn" /> : <Palette size={19} color={CHAT_COLORS[current][1]} />}
      </IconButton>
      {open && (
        <Dialog title="Minha cor no chat" confirm="Salvar cor" onConfirm={() => void save()} onCancel={() => choose(undefined)}>
          <div className="flex items-center gap-3 rounded-card border p-4"
            style={{ borderColor: `color-mix(in srgb, ${tint} 25%, transparent)`, background: `linear-gradient(105deg, color-mix(in srgb, ${tint} 17%, transparent), transparent)` }}>
            <span aria-hidden className="grid size-11 shrink-0 place-items-center rounded-full border font-display text-xl font-semibold"
              style={{ color: tint, background: `color-mix(in srgb, ${tint} 14%, transparent)`, borderColor: `color-mix(in srgb, ${tint} 35%, transparent)` }}>
              {Array.from(name)[0]?.toUpperCase()}
            </span>
            <div className="min-w-0">
              <p className="truncate font-display text-lg font-semibold" style={{ color: tint }} title={name}>{name}</p>
              <p aria-live="polite" className="text-body-sm text-ink-dim">Sua cor nesta mesa · {label}</p>
            </div>
          </div>
          <fieldset className="grid min-w-0 grid-cols-5 gap-y-3 py-1" disabled={saving}>
            <legend className="eyebrow mb-2">Cores do chat</legend>
            {CHAT_COLORS.map(([name, hex], index) => {
              const owner = taken.get(index);
              const hint = owner ? `${name} · ${index === GM_CHAT_COLOR ? "Reservada ao mestre" : `Em uso por ${owner}`}` : name;
              return (
                <label key={hex} title={hint} className="relative grid cursor-pointer place-items-center">
                  <input ref={selected === index ? checked : undefined} type="radio" name="chat-color" className="peer sr-only" aria-label={hint}
                    disabled={!!owner} checked={selected === index} onChange={() => choose(index)} />
                  <span aria-hidden style={{ background: hex }}
                    className="grid size-10 place-items-center rounded-full text-bg-deep shadow-[inset_0_2px_1px_#ffffff48,inset_0_-3px_0_#0001] transition-transform hover:scale-105 peer-checked:ring-2 peer-checked:ring-ink peer-checked:ring-offset-2 peer-checked:ring-offset-surface peer-focus-visible:outline-2 peer-focus-visible:outline-offset-3 peer-focus-visible:outline-accent peer-disabled:cursor-default peer-disabled:opacity-60 peer-disabled:hover:scale-100">
                    {owner ? <LockKeyhole size={15} /> : selected === index ? <Check size={21} strokeWidth={3} /> : null}
                  </span>
                </label>
              );
            })}
          </fieldset>
          {taken.has(selected) ? (
            <p role="alert" className="text-warn">Alguém acabou de escolher essa cor. Escolha outra.</p>
          ) : (
            <p className="flex items-center gap-2 text-body-sm text-ink-dim">
              <LockKeyhole size={14} /> Cores em uso ou reservadas.
            </p>
          )}
        </Dialog>
      )}
    </>
  );
}
