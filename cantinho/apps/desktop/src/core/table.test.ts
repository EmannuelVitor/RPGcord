import { describe, expect, it, vi } from "vitest";
import type { FieldValue, Initiative } from "./types";

// um Rust de faz de conta: guarda a ficha e a ordem, e demora a gravar
let hp = { current: 5, max: 5 };
let initiative: Initiative = { entries: [], active: null, round: 0, running: false };
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (name: string, args: { command?: { fields?: { hp: typeof hp }; initiative?: Initiative } }) => {
    await new Promise((done) => setTimeout(done, 5));
    if (name === "state") return { snapshot: { view: { initiative, characters: { p: { fields: { hp } } } } } };
    if (args.command!.fields) hp = args.command!.fields.hp;
    else initiative = args.command!.initiative!;
  },
}));

import { editSheet, setInitiative } from "./api";

type Status = { current: number; max: number };

describe("gravações seguidas", () => {
  it("cada mudança da ficha parte do valor que a anterior deixou", async () => {
    const lose = (now: FieldValue) => ({ ...(now as Status), current: (now as Status).current - 1 });
    await Promise.all([
      editSheet("c", "p", "hp", lose),
      editSheet("c", "p", "hp", lose),
      editSheet("c", "p", "hp", (now) => ({ ...(now as Status), max: 9 })),
    ]);
    expect(hp).toEqual({ current: 3, max: 9 });
  });

  it("duas entradas na iniciativa ficam as duas", async () => {
    const add = (name: string) => setInitiative("c", (now) => ({ ...now, entries: [...now.entries, { id: name, token: null, name, value: 1 }] }));
    await Promise.all([add("a"), add("b")]);
    expect(initiative.entries.map((e) => e.name)).toEqual(["a", "b"]);
  });
});
