// O que a tela precisa saber de um pino para desenhá-lo. Quem decide o que pode é o Rust.
import { newId } from "../core/api";
import type { Scene, Token, View } from "../core/types";

/** Um pino novo, no centro do mapa. */
export const newToken = (kind: Token["kind"], color = ""): Token => ({ id: newId(), x: 50, y: 50, color, hidden: false, locked_by: null, vision: null, kind });

export const sceneOf = (view: View): Scene | undefined => (view.scene === "away" ? undefined : view.scene.here);

export const heroOf = (view: View, token: Token) => ("hero" in token.kind ? view.characters[token.kind.hero.character] : undefined);

export const tokenName = (view: View, token: Token) =>
  "monster" in token.kind ? token.kind.monster.name : heroOf(view, token)?.name || "Herói";

export function mine(view: View, token: Token) {
  const hero = heroOf(view, token);
  return !!hero && (hero.owner === view.you || hero.controllers.includes(view.you));
}

export const isGm = (view: View) => view.you === view.gm;
