import { describe, expect, it } from "vitest";
import type { View } from "../core/types";
import { shownSheet } from "./sheets";

/** As fichas que existem, e a que está ligada a mim. */
const table = (ids: string[], mine?: string) =>
  ({ you: "eu", members: { eu: { character: mine ?? null } }, characters: Object.fromEntries(ids.map((id) => [id, { id, controllers: [] }])) }) as unknown as View;

describe("a ficha na tela", () => {
  it("fica na primeira mostrada quando outra pessoa cria ou liga uma ficha", () => {
    const first = shownSheet(table(["b"]));
    expect(shownSheet(table(["a", "b"]), undefined, first)).toBe("b");
    expect(shownSheet(table(["b", "c"], "c"), undefined, first)).toBe("b");
  });

  it("a escolhida vale mais, e uma apagada dá lugar à seguinte", () => {
    expect(shownSheet(table(["a", "b"]), "a", "b")).toBe("a");
    // a recém-criada ainda não chegou; a que saiu não prende a tela
    expect(shownSheet(table(["a", "b"]), "nova", "b")).toBe("b");
    expect(shownSheet(table(["a"], "a"), undefined, "b")).toBe("a");
  });
});
