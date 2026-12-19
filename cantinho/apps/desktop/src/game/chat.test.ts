import { describe, expect, it } from "vitest";
import type { View } from "../core/types";
import { heading, showEnd, unread } from "./chat";

const message = (id: string, from: string, to: string | null = null) => ({ id, from, from_name: from.toUpperCase(), to, text: "oi", image: null, created_at: 0 });
const view = { you: "eu", members: { eu: { name: "Eu" }, ana: { name: "Ana" } }, chat: [message("1", "ana"), message("2", "eu"), message("3", "ana")] } as unknown as View;

describe("o chat", () => {
  it("conta o que chegou de outros depois do que já vi", () => {
    expect(unread(view, "1")).toBe(1);
    expect(unread(view, "3")).toBe(0);
    // a última vista já saiu da lista
    expect(unread(view, "0")).toBe(2);
  });

  it("rola até o fim sem devolver nada, ou o React tomaria por limpeza do efeito", () => {
    // no WebView2 atual, scrollIntoView devolve uma promessa
    const element = { scrollIntoView: () => Promise.resolve() } as unknown as Element;
    expect(showEnd(element)).toBeUndefined();
  });

  it("diz quem falou e para quem foi o sussurro", () => {
    expect(heading(view, message("1", "ana"))).toBe("ANA");
    expect(heading(view, message("1", "ana", "eu"))).toBe("ANA sussurrou para você");
    expect(heading(view, message("1", "eu", "ana"))).toBe("Você sussurrou para Ana");
  });
});
