import { describe, expect, it } from "vitest";
import type { View } from "../core/types";
import { color, COLORS, conversation, latest, MASTER_COLOR, sameSpeaker, showEnd, tabs, unread } from "./chat";

const message = (id: string, from: string, to: string | null = null) => ({ id, from, from_name: from.toUpperCase(), to, text: "oi", image: null, created_at: 0 });
const members = { bia: { name: "Bia" }, eu: { name: "Eu" }, zeca: { name: "Zeca" } };
const chat = [message("1", "zeca"), message("2", "eu", "bia"), message("3", "bia", "eu"), message("4", "eu"), message("5", "bia")];
const view = { you: "eu", gm: "zeca", members, chat } as unknown as View;

describe("o chat", () => {
  it("separa a mesa de cada conversa particular", () => {
    expect(conversation(view, "").map((m) => m.id)).toEqual(["1", "4", "5"]);
    expect(conversation(view, "bia").map((m) => m.id)).toEqual(["2", "3"]);
    expect(conversation(view, "zeca")).toEqual([]);
  });

  it("tem a aba da mesa, a do mestre e depois as dos outros", () => {
    expect(tabs(view)).toEqual([["", "Mesa"], ["zeca", "Mestre"], ["bia", "Bia"]]);
    expect(tabs({ ...view, you: "zeca" })).toEqual([["", "Mesa"], ["bia", "Bia"], ["eu", "Eu"]]);
  });

  it("conta por conversa o que chegou de outros depois do que já vi", () => {
    expect(unread(view, {}, "")).toBe(2);
    expect(unread(view, { "": "1" }, "")).toBe(1);
    expect(unread(view, {}, "bia")).toBe(1);
    expect(unread(view, latest(view), "bia")).toBe(0);
    // a última vista já saiu da lista
    expect(unread(view, { "": "0" }, "")).toBe(2);
  });

  it("dá uma cor a cada pessoa, igual em todos os PCs, e a do mestre é só dele", () => {
    expect(color(view, "zeca")).toBe(MASTER_COLOR);
    expect([color(view, "bia"), color(view, "eu")]).toEqual(COLORS.slice(0, 2));
    expect(color({ ...view, you: "bia" }, "eu")).toBe(color(view, "eu"));
    expect(COLORS).not.toContain(color(view, "saiu"));
    expect(new Set([...COLORS, MASTER_COLOR]).size).toBe(16);
  });

  it("junta as mensagens seguidas de uma mesma pessoa", () => {
    expect(sameSpeaker(undefined, message("1", "bia"))).toBe(false);
    expect(sameSpeaker(message("1", "bia"), message("2", "bia"))).toBe(true);
    expect(sameSpeaker(message("1", "zeca"), message("2", "bia"))).toBe(false);
    // depois de uma pausa, o nome volta
    expect(sameSpeaker(message("1", "bia"), { ...message("2", "bia"), created_at: 6 * 60_000 })).toBe(false);
  });

  it("rola até o fim sem devolver nada, ou o React tomaria por limpeza do efeito", () => {
    // no WebView2 atual, scrollIntoView devolve uma promessa
    const element = { scrollIntoView: () => Promise.resolve() } as unknown as Element;
    expect(showEnd(element)).toBeUndefined();
  });
});
