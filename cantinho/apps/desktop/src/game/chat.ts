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

export function showEnd(element: Element | null) {
  void element?.scrollIntoView({ block: "end" });
}
