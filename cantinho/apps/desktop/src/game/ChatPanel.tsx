import { Crown, EyeOff, ImagePlus, LockKeyhole, Maximize2, Send, Users, X } from "lucide-react";
import { type FormEvent, Fragment, useEffect, useRef, useState } from "react";
import { core, type Run } from "../core/api";
import { upload, useImage } from "../core/image";
import type { ImageRef, Message, Snapshot, View } from "../core/types";
import { Button, IconButton } from "../ui/Button";
import { Empty } from "../ui/Empty";
import { color, conversation, insertMention, mentionQuery, mentions, sameSpeaker, showEnd, tabs, unread } from "./chat";
import { ChatColor } from "./ChatColor";
import { rollerName } from "./rolls";

type Props = {
  view: View;
  pending: Snapshot["pending"];
  run: Run;
  talk: string;
  onTalk: (who: string) => void;
  seen: Record<string, string>;
};

const HOUR = new Intl.DateTimeFormat("pt-BR", { timeStyle: "short" });
const DAY = new Intl.DateTimeFormat("pt-BR", { day: "numeric", month: "long", year: "numeric" });
type Draft = { text?: string; image?: ImageRef; spoiler?: boolean };

export function ChatPanel({ view, pending, run, talk, onTalk, seen }: Props) {
  // Um sussurro em edição não acompanha a troca de aba para a mesa.
  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const { text = "", image, spoiler = false } = drafts[talk] ?? {};
  const edit = (patch: Draft) => setDrafts((all) => ({ ...all, [talk]: { ...all[talk], ...patch } }));
  const [open, setOpen] = useState<string>();
  const [sending, setSending] = useState(false);
  const [attaching, setAttaching] = useState(false);
  const end = useRef<HTMLDivElement>(null);
  const picker = useRef<HTMLInputElement>(null);
  const waiting = pending.filter((p) => p.command.type === "say").length;
  const waitingColor = pending.some((p) => p.command.type === "set_chat_color");
  const choices = tabs(view);
  const messages = conversation(view, talk);
  const last = messages.at(-1)?.id;

  const query = mentionQuery(text)?.toLocaleLowerCase("pt-BR");
  const suggestions = query === undefined ? [] : Object.entries(view.members)
    .filter(([id, m]) => id !== view.you && m.name.toLocaleLowerCase("pt-BR").startsWith(query))
    .slice(0, 5);
  const field = useRef<HTMLInputElement>(null);

  useEffect(() => showEnd(end.current), [talk, last]);

  const attach = async (file?: File) => {
    if (!file || attaching || sending) return;
    setAttaching(true);
    await run(async () => edit({ image: await upload(file) }));
    setAttaching(false);
    if (picker.current) picker.current.value = "";
  };

  const send = async (event: FormEvent) => {
    event.preventDefault();
    if (sending || attaching || (!text.trim() && !image)) return;
    setSending(true);
    if (await run(() => core.execute(view.campaign, { type: "say", text, to: talk || null, image: image ?? null, spoiler }))) {
      edit({ text: "", image: undefined, spoiler: false });
    }
    setSending(false);
  };

  return (
    <div className="flex h-full flex-col gap-3">
      <div className="flex shrink-0 items-start gap-2">
        <div role="tablist" aria-label="Conversas" className="flex min-w-0 flex-1 gap-1 overflow-x-auto rounded-control bg-bg-deep p-1">
          {choices.map(([who, name], index) => {
            const news = who === talk ? 0 : unread(view, seen, who);
            return (
              <Button key={who} role="tab" id={`conversa-${who}`} aria-controls="mensagens" aria-selected={who === talk} title={name}
                tabIndex={who === talk ? 0 : -1}
                tone={who === talk ? "soft" : "ghost"} className="max-w-full shrink-0 grow px-2 text-body-sm"
                onClick={() => onTalk(who)}
                onKeyDown={(event) => {
                  const next = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
                  if (!next) return;
                  event.preventDefault();
                  const target = choices[(index + next + choices.length) % choices.length][0];
                  document.getElementById(`conversa-${target}`)?.focus();
                  onTalk(target);
                }}
              >
                {!who ? <Users size={15} /> : who === view.gm ? <Crown size={15} color={color(view, who)} /> : <span aria-hidden className="size-2 shrink-0 rounded-full" style={{ background: color(view, who) }} />}
                <span className="truncate">{name}</span>
                {news > 0 && <span className="rounded-full bg-accent px-1.5 text-micro font-semibold text-bg-deep">{news}</span>}
              </Button>
            );
          })}
        </div>
        {view.members[view.you] && <ChatColor view={view} run={run} waiting={waitingColor} />}
      </div>
      <section id="mensagens" role="tabpanel" tabIndex={0} aria-labelledby={`conversa-${talk}`} className="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto" aria-live="polite">
        {!messages.length && <div className="my-auto"><Empty>{talk ? "Nenhum sussurro ainda." : "Nenhuma mensagem na mesa ainda."}</Empty></div>}
        {messages.map((message, i) => {
          const date = DAY.format(message.created_at);
          const newDay = !i || DAY.format(messages[i - 1].created_at) !== date;
          return (
            <Fragment key={message.id}>
              {newDay && (
                <div className="my-1 flex items-center gap-3 text-meta font-medium text-ink-faint">
                  <span className="h-px flex-1 bg-line" />{date}<span className="h-px flex-1 bg-line" />
                </div>
              )}
              <Bubble view={view} message={message} joined={!newDay && sameSpeaker(messages[i - 1], message)} onOpen={setOpen} />
            </Fragment>
          );
        })}
        <div ref={end} />
      </section>
      {waiting > 0 && <p className="text-warn">Mensagens aguardando o mestre: {waiting}</p>}
      {waitingColor && <p role="status" className="text-body-sm text-warn">Cor aguardando confirmação do mestre.</p>}
      <form onSubmit={(e) => void send(e)} className="flex flex-col gap-2 rounded-window border border-line bg-surface-elevated/75 p-1.5 focus-within:border-accent-deep">
        {talk && (
          <p id="destino-sussurro" className="flex items-center gap-1.5 border-b border-line px-2 pt-1 pb-2 text-body-sm text-accent">
            <LockKeyhole aria-hidden size={14} className="shrink-0" />
            <span className="shrink-0">Sussurro para</span>
            <strong className="truncate" title={view.members[talk].name}>{view.members[talk].name}</strong>
          </p>
        )}
        {image && <Picture image={image} onRemove={() => edit({ image: undefined })} />}
        {suggestions.length > 0 && (
          <div role="group" aria-label="Mencionar" className="flex flex-wrap gap-1">
            {suggestions.map(([id, m]) => (
              <Button key={id} tone="soft" className="text-body-sm" onClick={() => { edit({ text: insertMention(text, m.name) }); field.current?.focus(); }}>
                @{m.name}
              </Button>
            ))}
          </div>
        )}
        <div className="@container flex items-center gap-1">
          <input ref={picker} type="file" accept="image/*" hidden onChange={(e) => void attach(e.target.files?.[0])} />
          <IconButton label="Anexar imagem" className="size-9" disabled={sending || attaching} onClick={() => picker.current?.click()}>
            <ImagePlus size={18} />
          </IconButton>
          <IconButton label="Marcar como spoiler" aria-pressed={spoiler} className={`size-9 ${spoiler ? "bg-selected text-accent" : ""}`} disabled={sending} onClick={() => edit({ spoiler: !spoiler })}>
            <EyeOff size={18} />
          </IconButton>
          <input
            ref={field}
            aria-label="Mensagem"
            aria-describedby={talk ? "destino-sussurro" : undefined}
            placeholder={talk ? "Sussurro" : "Mensagem para a mesa"}
            maxLength={1000}
            className="h-10 min-w-0 flex-1 bg-transparent px-1 text-sm text-ink outline-none @max-[18rem]:px-0 @max-[18rem]:placeholder:text-xs"
            value={text}
            readOnly={sending}
            onChange={(e) => edit({ text: e.target.value })}
          />
          <Button type="submit" tone="primary" className="size-9 shrink-0 p-0" aria-label="Enviar" disabled={sending || attaching || (!text.trim() && !image)}>
            <Send size={16} />
          </Button>
        </div>
      </form>
      {open && <Viewer hash={open} onClose={() => setOpen(undefined)} />}
    </div>
  );
}

/** As minhas à direita; as dos outros à esquerda, com a inicial e o nome na cor de cada um. */
function Bubble({ view, message, joined, onOpen }: { view: View; message: Message; joined: boolean; onOpen: (hash: string) => void }) {
  const url = useImage(message.image?.hash);
  const mine = message.from === view.you;
  const tint = color(view, message.from);
  const name = rollerName(view, message.from, message.from_name);
  const [revealed, setRevealed] = useState(false);
  const hidden = !!message.spoiler && !revealed;
  const names = Object.values(view.members).map((m) => m.name);
  return (
    <article className={`flex gap-2.5 ${mine ? "flex-row-reverse" : ""} ${joined ? "" : "mt-3"}`}>
      {!mine && (
        <span aria-hidden className={`grid size-8 shrink-0 place-items-center rounded-full border font-display font-semibold ${joined ? "invisible h-0" : ""}`}
          style={{ color: tint, background: `color-mix(in srgb, ${tint} 14%, transparent)`, borderColor: `color-mix(in srgb, ${tint} 35%, transparent)` }}>
          {Array.from(name)[0]?.toUpperCase()}
        </span>
      )}
      <div className={`flex min-w-0 max-w-[85%] flex-col ${mine ? "items-end" : "items-start"}`}>
        {!joined && (
          <p className="mb-1.5 flex max-w-full items-center gap-2 text-body-sm">
            <span title={name} className="truncate font-semibold" style={{ color: tint }}>{mine ? "Você" : name}</span>
            {view.gm === message.from && !mine && <span className="inline-flex shrink-0 items-center gap-1 rounded-md bg-primary/10 px-1.5 py-0.5 text-meta font-semibold text-primary"><Crown size={12} />Mestre</span>}
            <time className="shrink-0 text-meta text-ink-faint">{HOUR.format(message.created_at)}</time>
          </p>
        )}
        <div
          title={HOUR.format(message.created_at)}
          className={`max-w-full rounded-window border px-3.5 py-2.5 text-[15px] leading-relaxed text-ink ${mine ? "rounded-tr-sm" : "rounded-tl-sm"}`}
          style={{ borderColor: `color-mix(in srgb, ${tint} 18%, transparent)`, background: `color-mix(in srgb, ${tint} ${mine ? 17 : 6}%, var(--color-surface-elevated))` }}
        >
          {hidden && (
            <button type="button" className="flex cursor-pointer items-center gap-2 text-ink-dim" onClick={() => setRevealed(true)}>
              <EyeOff size={15} /> Spoiler, clique para ver
            </button>
          )}
          {!hidden && message.text && (
            <p className="whitespace-pre-wrap [overflow-wrap:anywhere]">
              {mentions(message.text, names).map((part, i) => (part.mention ? <strong key={i} className="text-accent">{part.text}</strong> : part.text))}
            </p>
          )}
          {!hidden && message.image &&
            (url ? (
              <button type="button" className="group relative block max-w-full cursor-zoom-in rounded-control not-first:mt-2" onClick={() => onOpen(message.image!.hash)}>
                <img src={url} alt={`Imagem de ${message.from_name}`} className="max-h-60 rounded-control object-contain" />
                <Maximize2 size={26} className="absolute right-1 bottom-1 rounded-md bg-scrim p-1 opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100" />
              </button>
            ) : (
              <p className="text-ink-faint">Recebendo imagem…</p>
            ))}
        </div>
      </div>
    </article>
  );
}

function Picture({ image, onRemove }: { image: ImageRef; onRemove: () => void }) {
  const url = useImage(image.hash);
  return (
    <div className="flex items-start justify-between gap-2 rounded-control bg-bg/60 p-1.5">
      {url && <img src={url} alt="Imagem anexada" className="min-w-0 max-h-20 rounded-control object-contain" />}
      <IconButton label="Tirar imagem" onClick={onRemove}>
        <X size={16} />
      </IconButton>
    </div>
  );
}

/** A imagem em tamanho grande; um clique ou Esc fecha. */
function Viewer({ hash, onClose }: { hash: string; onClose: () => void }) {
  const url = useImage(hash);
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (!ref.current?.open) ref.current?.showModal();
  }, []);
  return (
    <dialog ref={ref} aria-label="Imagem ampliada" onClose={onClose} onClick={onClose} className="m-auto max-h-[calc(100vh-4rem)] max-w-[calc(100vw-4rem)] cursor-zoom-out rounded-card bg-transparent shadow-(--shadow-popover) backdrop:bg-bg-deep/80 backdrop:backdrop-blur-sm">
      {url && <img src={url} alt="Imagem ampliada" className="max-h-[calc(100vh-4rem)] max-w-[calc(100vw-4rem)] object-contain" />}
      <IconButton label="Fechar imagem" className="fixed right-4 top-4 size-10 bg-surface-elevated">
        <X size={20} />
      </IconButton>
    </dialog>
  );
}
