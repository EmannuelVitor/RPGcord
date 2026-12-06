import { describe, expect, it, vi } from "vitest";
import type { Creature, Note } from "./types";

// um Rust de faz de conta: guarda a nota e o bestiário, e demora a gravar
let note: Note = { content: "", with_gm: false, with: [] };
const creatures: Record<string, Creature> = {
  c: { id: "c", name: "Lobo", initials: "L", color: "#000000", image: null, sheet: { level: 1, hp: 5, maxHp: 5, attributes: [], weaknesses: [], abilities: [] } },
};
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (name: string, args: { note?: Note; command?: { type: string; id?: string; creature?: Creature } }) => {
    await new Promise((done) => setTimeout(done, 5));
    if (name === "state") return structuredClone({ snapshot: { note, secrets: { creatures, npcs: {} } } });
    if (name === "save_note") note = args.note!;
    else if (args.command!.type === "delete_creature") delete creatures[args.command!.id!];
    else creatures[args.command!.creature!.id] = args.command!.creature!;
  },
}));

import { deleteCreature, editCreature, editNote } from "./api";

describe("preparação", () => {
  it("texto e partilha da nota, mudados em seguida, ficam os dois", async () => {
    await Promise.all([editNote("m", (n) => ({ ...n, content: "pista" })), editNote("m", (n) => ({ ...n, with_gm: true }))]);
    expect(note).toEqual({ content: "pista", with_gm: true, with: [] });
  });

  it("uma edição atrasada não recria a criatura apagada", async () => {
    const late = editCreature("m", "c", (c) => ({ ...c, name: "Alcateia" }));
    await Promise.all([late, deleteCreature("m", "c")]);
    expect(creatures).toEqual({});
    await expect(editCreature("m", "c", (c) => c)).rejects.toBe("not_found");
  });
});
