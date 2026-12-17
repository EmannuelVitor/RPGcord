import { describe, expect, it } from "vitest";
import type { NetState } from "../core/types";
import { inviteFromLink, isRemoved, kindOfCode, networkNote, statusText } from "./status";

const player = (state: "online" | "offline" | "rejected"): NetState => ({
  role: "player",
  online: false,
  campaign: "c1",
  number: "1234",
  status: state === "online" ? { state, campaign: "c1" } : { state },
});

describe("networkNote", () => {
  it("só diz na rede de quem está online", () => {
    expect(networkNote(player("online"), "c1")).toEqual({ text: "na rede", ok: true });
    expect(networkNote(player("offline"), "c1")?.ok).toBe(false);
    expect(networkNote(player("rejected"), "c1")?.text).toContain("removido");
  });
  it("não diz nada de outra campanha", () => {
    expect(networkNote(player("online"), "c2")).toBeNull();
    expect(networkNote(null, "c1")).toBeNull();
  });
});

describe("isRemoved", () => {
  it("vale só para a campanha recusada", () => {
    expect(isRemoved(player("rejected"), "c1")).toBe(true);
    expect(isRemoved(player("online"), "c1")).toBe(false);
    expect(isRemoved(player("rejected"), "c2")).toBe(false);
  });
});

describe("statusText", () => {
  it("pela internet, sem conexão é o mestre que não está online", () => {
    expect(statusText({ state: "offline" }, true)).toBe("O mestre não está online");
    expect(statusText({ state: "offline" }, false)).toBe("Sem conexão com o mestre; tentando de novo");
  });
  it("diz quando a mesa foi aberta em outro aparelho", () => {
    expect(statusText({ state: "elsewhere" }, true)).toBe("Aberta em outro aparelho");
  });
});

describe("kindOfCode", () => {
  it("12 símbolos é convite pela internet, com ou sem traços e em minúsculas", () => {
    expect(kindOfCode("ABCD1234EFGH")).toBe("internet");
    expect(kindOfCode(" abcd-1234-efgh ")).toBe("internet");
  });
  it("26 símbolos é a rede local", () => {
    expect(kindOfCode("ABCDE-FGH12-34567-89ABC-DEFGH0")).toBe("lan");
  });
  it("o resto não é código", () => {
    expect(kindOfCode("oi")).toBeNull();
    expect(kindOfCode("")).toBeNull();
  });
});

describe("inviteFromLink", () => {
  it("tira o código de um link de convite", () => {
    expect(inviteFromLink("app.cantinho://entrar#ABCD1234EFGH")).toBe("ABCD1234EFGH");
    expect(inviteFromLink("app.cantinho://entrar/#abcd1234efgh")).toBe("ABCD1234EFGH");
  });
  it.each(["app.cantinho://auth#ABCD1234EFGH", "app.cantinho://entrar#ABCD1234EFG", "app.cantinho://entrar#<script>", "app.cantinho://entrar#ABCD1234EFGH&x=1", "https://exemplo/#ABCD1234EFGH"])("recusa %s", (link) => {
    expect(inviteFromLink(link)).toBeNull();
  });
});
