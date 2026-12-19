import { ImagePlus, Send, X } from "lucide-react";
import { type FormEvent, useEffect, useRef, useState } from "react";
import { core, type Run } from "../core/api";
import { upload, useImage } from "../core/image";
import type { ImageRef, Message, Snapshot, View } from "../core/types";
import { Button, IconButton } from "../ui/Button";
import { Empty } from "../ui/Empty";
import { inputStyle } from "../ui/Field";
import { conversation, showEnd, tabs, unread } from "./chat";

type Props = {
  view: View;
  pending: Snapshot["pending"];
  run: Run;
  talk: string;
  onTalk: (who: string) => void;
  seen: Record<string, string>;
};

const HOUR = new Intl.DateTimeFormat("pt-BR", { timeStyle: "short" });

export function ChatPanel({ view, pending, run, talk, onTalk, seen }: Props) {
  const [text, setText] = useState("");
  const [image, setImage] = useState<ImageRef>();
  const [open, setOpen] = useState<string>();
  const [sending, setSending] = useState(false);
  const end = useRef<HTMLDivElement>(null);
  const picker = useRef<HTMLInputElement>(null);
  const waiting = pending.filter((p) => p.command.type === "say").length;
  const messages = conversation(view, talk);
  const last = messages.at(-1)?.id;

  useEffect(() => showEnd(end.current), [talk, last]);

  const attach = async (file?: File) => {
    if (file) await run(async () => setImage(await upload(file)));
    if (picker.current) picker.current.value = "";
  };

  const send = async (event: FormEvent) => {
    event.preventDefault();
    if (sending || (!text.trim() && !image)) return;
    setSending(true);
    if (await run(() => core.execute(view.campaign, { type: "say", text, to: talk || null, image: image ?? null }))) {
      setText("");
      setImage(undefined);
    }
    setSending(false);
  };

  return (
    <div className="flex h-full flex-col gap-3">
      <div role="tablist" className="flex shrink-0 gap-1 overflow-x-auto">
        {tabs(view).map(([who, name]) => {
          const news = who === talk ? 0 : unread(view, seen, who);
          return (
            <Button key={who} role="tab" aria-selected={who === talk} tone={who === talk ? "soft" : "quiet"} className="shrink-0" onClick={() => onTalk(who)}>
              {name}
              {news > 0 && <span className="rounded-full bg-accent px-1.5 text-micro font-semibold text-bg-deep">{news}</span>}
            </Button>
          );
        })}
      </div>
      <section className="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto" aria-live="polite">
        {!messages.length && <Empty>Nenhuma mensagem ainda.</Empty>}
        {messages.map((message) => (
          <Bubble key={message.id} view={view} message={message} onOpen={setOpen} />
        ))}
        <div ref={end} />
      </section>
      {waiting > 0 && <p className="text-warn">Mensagens aguardando o mestre: {waiting}</p>}
      <form onSubmit={(e) => void send(e)} className="flex flex-col gap-2">
        {image && <Picture image={image} onRemove={() => setImage(undefined)} />}
        <div className="flex gap-2">
          <input ref={picker} type="file" accept="image/*" hidden onChange={(e) => void attach(e.target.files?.[0])} />
          <IconButton label="Anexar imagem" className="size-10" onClick={() => picker.current?.click()}>
            <ImagePlus size={18} />
          </IconButton>
          <input aria-label="Mensagem" placeholder={talk ? "Sussurro" : "Mensagem para a mesa"} maxLength={1000} className={`${inputStyle} h-10 min-w-0 flex-1`} value={text} onChange={(e) => setText(e.target.value)} />
          <Button type="submit" tone="primary" aria-label="Enviar" disabled={sending || (!text.trim() && !image)}>
            <Send size={16} />
          </Button>
        </div>
      </form>
      {open && <Viewer hash={open} onClose={() => setOpen(undefined)} />}
    </div>
  );
}

function Bubble({ view, message, onOpen }: { view: View; message: Message; onOpen: (hash: string) => void }) {
  const url = useImage(message.image?.hash);
  const mine = message.from === view.you;
  return (
    <article className={`rounded-card px-3 py-2 ${mine ? "bg-selected" : "bg-surface-elevated"} ${message.to ? "border border-accent-deep" : ""}`}>
      <p className="flex justify-between gap-2 text-meta text-ink-faint">
        <span className="truncate font-medium text-ink-dim">{mine ? "Você" : message.from_name}</span>
        <time>{HOUR.format(message.created_at)}</time>
      </p>
      {message.text && <p className="whitespace-pre-wrap break-words">{message.text}</p>}
      {message.image &&
        (url ? (
          <button type="button" className="mt-1 cursor-zoom-in" onClick={() => onOpen(message.image!.hash)}>
            <img src={url} alt={`Imagem de ${message.from_name}`} className="max-h-60 rounded-control" />
          </button>
        ) : (
          <p className="text-ink-faint">Recebendo imagem…</p>
        ))}
    </article>
  );
}

function Picture({ image, onRemove }: { image: ImageRef; onRemove: () => void }) {
  const url = useImage(image.hash);
  return (
    <div className="flex items-center gap-2">
      {url && <img src={url} alt="Imagem anexada" className="max-h-20 rounded-control" />}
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
    <dialog ref={ref} onClose={onClose} onClick={onClose} className="m-auto max-h-[calc(100vh-4rem)] max-w-[calc(100vw-4rem)] cursor-zoom-out bg-transparent backdrop:bg-scrim">
      {url && <img src={url} alt="Imagem ampliada" className="max-h-[calc(100vh-4rem)]" />}
    </dialog>
  );
}
