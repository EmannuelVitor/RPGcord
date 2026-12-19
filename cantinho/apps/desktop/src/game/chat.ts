import type { Message, View } from "../core/types";

/** Quantas mensagens de outras pessoas vieram depois da última que vi. */
export function unread(view: View, seen: string) {
  const last = view.chat.findIndex((m) => m.id === seen);
  return view.chat.slice(last + 1).filter((m) => m.from !== view.you).length;
}

export function heading(view: View, { from, from_name, to }: Message) {
  if (!to) return from === view.you ? "Você" : from_name;
  if (from === view.you) return `Você sussurrou para ${view.members[to]?.name ?? "quem saiu"}`;
  return `${from_name} sussurrou para você`;
}

export function showEnd(element: Element | null) {
  void element?.scrollIntoView({ block: "end" });
}
