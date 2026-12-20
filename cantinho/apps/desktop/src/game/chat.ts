import type { Message, View } from "../core/types";

/** Uma conversa é "" para a mesa toda, ou a outra pessoa de um sussurro. */
const partner = (view: View, { from, to }: Message) => (to ? (from === view.you ? to : from) : "");

export const conversation = (view: View, who: string) => view.chat.filter((m) => partner(view, m) === who);

/** As abas: a mesa, o mestre e depois os outros, cada um com o seu nome. */
export function tabs(view: View): [string, string][] {
  const others = Object.entries(view.members).filter(([id]) => id !== view.you && id !== view.gm);
  const master: [string, string][] = view.gm === view.you ? [] : [[view.gm, "Mestre"]];
  return [["", "Mesa"], ...master, ...others.map(([id, m]): [string, string] => [id, m.name])];
}

/** A última mensagem de cada conversa. */
export const latest = (view: View) => Object.fromEntries(view.chat.map((m) => [partner(view, m), m.id]));

/** Quantas mensagens de outras pessoas vieram, nessa conversa, depois da última que vi. */
export function unread(view: View, seen: Record<string, string>, who: string) {
  const messages = conversation(view, who);
  const last = messages.findIndex((m) => m.id === seen[who]);
  return messages.slice(last + 1).filter((m) => m.from !== view.you).length;
}

/** O índice é salvo na campanha. O dourado fica reservado ao mestre. */
export const GM_CHAT_COLOR = 15;
export const CHAT_COLORS = [
  ["Azul-céu", "#6fd3ff"], ["Rosa", "#ff8fa3"], ["Verde", "#8ee68a"], ["Lilás", "#c9a6ff"], ["Laranja", "#ff9f5a"],
  ["Turquesa", "#4fe0c8"], ["Orquídea", "#f48ce0"], ["Amarelo", "#e6e265"], ["Azul", "#8fb0ff"], ["Coral", "#ff7a7a"],
  ["Lima", "#b7e36b"], ["Jade", "#67c7a0"], ["Canela", "#d7a58a"], ["Prata", "#a9c4d6"], ["Lavanda", "#e2b8ff"],
  ["Dourado", "#f5b85c"], ["Menta", "#b7f6dc"], ["Pêssego", "#ffccb1"], ["Anil", "#a398ff"], ["Pérola", "#f3f0ff"],
] as const;

export function colorIndex(view: View, player: string) {
  const saved = view.members[player]?.chat_color;
  if (saved != null && Number.isInteger(saved) && CHAT_COLORS[saved] && (player === view.gm || saved !== GM_CHAT_COLOR)) return saved;
  // Visão de uma versão antiga, antes de sincronizar com o mestre atualizado.
  if (player === view.gm) return GM_CHAT_COLOR;
  const players = Object.keys(view.members).filter((id) => id !== view.gm).sort();
  return players.indexOf(player);
}

export function color(view: View, player: string) {
  const hex = CHAT_COLORS[colorIndex(view, player)]?.[1] ?? "#9a93ad";
  return hex;
}

export function takenColors(view: View) {
  const taken = new Map<number, string>();
  for (const [id, member] of Object.entries(view.members)) {
    if (id !== view.you) taken.set(colorIndex(view, id), member.name);
  }
  if (view.you !== view.gm) taken.set(GM_CHAT_COLOR, "Mestre");
  return taken;
}

/** O nome que se está escrevendo depois de um @, no fim do texto. */
export const mentionQuery = (text: string) => text.match(/(?:^|\s)@([^\s@]*)$/u)?.[1];

export const insertMention = (text: string, name: string) => text.replace(/@[^\s@]*$/u, `@${name.trim()} `);

/** O texto em pedaços, marcando os que citam alguém da mesa. */
export function mentions(text: string, names: string[]) {
  // o nome mais comprido primeiro, para "Ana Clara" não virar "Ana"
  const found = names.map((n) => n.trim()).filter(Boolean).sort((a, b) => b.length - a.length);
  if (!found.length) return [{ text, mention: false }];
  const escaped = found.map((n) => n.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  return text
    .split(new RegExp(`(@(?:${escaped.join("|")}))`, "giu"))
    .map((part, i) => ({ text: part, mention: i % 2 === 1 }))
    .filter((part) => part.text);
}

/** A cor para texto e marcas: no claro, o tom pastel escurece para continuar legível. */
export const tint = (view: View, player: string) => `color-mix(in oklab, ${color(view, player)}, black var(--chat-shade, 0%))`;

const PAUSE_MS = 5 * 60_000;

export const sameSpeaker = (before: Message | undefined, message: Message) =>
  before?.from === message.from && message.created_at - before.created_at < PAUSE_MS;

export function showEnd(element: Element | null) {
  void element?.scrollIntoView({ block: "end" });
}
