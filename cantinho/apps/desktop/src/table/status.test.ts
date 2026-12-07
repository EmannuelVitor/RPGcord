import { describe, expect, it } from "vitest";
import type { NetState } from "../core/types";
import { isRemoved, networkNote } from "./status";

const player = (state: "online" | "offline" | "rejected"): NetState => ({
  role: "player",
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
