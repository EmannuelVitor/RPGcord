import type { PlayerId, RollMode, RollSpec, View } from "../core/types";

export const MODES: Record<RollMode, string> = { sum: "Somar todos", highest: "Maior dado", lowest: "Menor dado" };

export const formula = ({ quantity, sides, modifier }: RollSpec) => `${quantity}d${sides}${modifier ? ` ${modifier > 0 ? "+" : ""}${modifier}` : ""}`;

/** "Personagem (Pessoa)", ou só o nome que a rolagem guardou. */
export function rollerName(view: View, player: PlayerId, saved: string) {
  const id = view.members[player]?.character;
  const character = id ? view.characters[id]?.name : "";
  return character && character !== saved ? `${character} (${saved})` : saved;
}
