import type { Id, View } from "../core/types";

/** A ficha a mostrar: a escolhida, a que já está na tela, a minha ou a primeira. */
export function shownSheet(view: View, selected?: Id, shown?: Id): Id | undefined {
  const controlled = Object.values(view.characters).find((c) => c.controllers.includes(view.you));
  const candidates = [selected, shown, view.members[view.you]?.character, controlled?.id, Object.keys(view.characters)[0]];
  return candidates.find((c): c is Id => !!c && c in view.characters);
}
