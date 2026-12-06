import { describe, expect, it } from "vitest";
import { formula, rollerName } from "./rolls";
import type { View } from "../core/types";

describe("o que foi rolado", () => {
  it("escreve quantidade, dado e modificador", () => {
    expect(formula({ sides: 6, quantity: 2, modifier: 0, mode: "sum" })).toBe("2d6");
    expect(formula({ sides: 20, quantity: 1, modifier: 3, mode: "sum" })).toBe("1d20 +3");
    expect(formula({ sides: 20, quantity: 1, modifier: -2, mode: "highest" })).toBe("1d20 -2");
  });

  it("junta o personagem ao nome de quem rolou", () => {
    const view = { members: { a: { name: "Ana", character: "p" } }, characters: { p: { name: "Nina" } } } as unknown as View;
    expect(rollerName(view, "a", "Ana")).toBe("Nina (Ana)");
    expect(rollerName(view, "saiu", "Beto")).toBe("Beto");
  });
});
