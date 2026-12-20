import { describe, expect, it } from "vitest";
import type { View } from "../core/types";
import { CHAT_COLORS, color, conversation, GM_CHAT_COLOR, latest, sameSpeaker, showEnd, tabs, takenColors, unread, insertMention, mentionQuery, mentions } from "./chat";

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

  it("lê a última visão de uma versão antiga antes de sincronizar", () => {
    expect(color(view, "zeca")).toBe("#f5b85c");
    expect([color(view, "bia"), color(view, "eu")]).toEqual(["#6fd3ff", "#ff8fa3"]);
    expect(color({ ...view, you: "bia" }, "eu")).toBe(color(view, "eu"));
    expect(color(view, "saiu")).toBe("#9a93ad");
  });

  it("uma nova pessoa não muda as cores salvas, e a escolha é a mesma para todos", () => {
    const colors = { ...view, members: { ...view.members, eu: { ...view.members.eu, chat_color: 5 }, zeca: { ...view.members.zeca, chat_color: 19 } } };
    const more = { ...colors, members: { ...colors.members, ana: { name: "Ana", character: null, chat_color: 2 } } };
    expect(color(colors, "eu")).toBe("#4fe0c8");
    expect(color({ ...more, you: "bia" }, "eu")).toBe(color(colors, "eu"));
    expect(takenColors(more).has(5)).toBe(false);
    expect(takenColors(more).get(19)).toBe("Zeca");
    expect(takenColors(more).has(GM_CHAT_COLOR)).toBe(true);
    expect(takenColors({ ...more, you: "zeca" }).has(GM_CHAT_COLOR)).toBe(false);
    expect(new Set(CHAT_COLORS.map(([, hex]) => hex)).size).toBe(20);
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

describe("menções", () => {
  it("completa o nome depois do @", () => {
    expect(mentionQuery("oi @an")).toBe("an");
    expect(mentionQuery("email@casa")).toBeUndefined();
    expect(insertMention("oi @an", "Ana Clara")).toBe("oi @Ana Clara ");
  });
  it("marca o nome mais comprido e não interpreta símbolos", () => {
    expect(mentions("vai @Ana Clara", ["Ana", "Ana Clara"])).toEqual([{ text: "vai ", mention: false }, { text: "@Ana Clara", mention: true }]);
    expect(mentions("@a.b e @axb", ["a.b"]).filter((p) => p.mention).map((p) => p.text)).toEqual(["@a.b"]);
  });
});
