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

export const MASTER_COLOR = "#f5b85c";

/** Uma para cada jogador de uma mesa cheia, todas legíveis no fundo escuro. */
export const COLORS = [
  "#6fd3ff", "#ff8fa3", "#8ee68a", "#c9a6ff", "#ff9f5a", "#4fe0c8", "#f48ce0", "#e6e265",
  "#8fb0ff", "#ff7a7a", "#b7e36b", "#67c7a0", "#d7a58a", "#a9c4d6", "#e2b8ff",
];

/** A cor vem da ordem dos membros, que é a mesma em todos os PCs. */
export function color(view: View, player: string) {
  if (player === view.gm) return MASTER_COLOR;
  const players = Object.keys(view.members).filter((id) => id !== view.gm).sort();
  return COLORS[players.indexOf(player)] ?? "#9a93ad";
}

const PAUSE_MS = 5 * 60_000;

export const sameSpeaker = (before: Message | undefined, message: Message) =>
  before?.from === message.from && message.created_at - before.created_at < PAUSE_MS;

export function showEnd(element: Element | null) {
  void element?.scrollIntoView({ block: "end" });
}
