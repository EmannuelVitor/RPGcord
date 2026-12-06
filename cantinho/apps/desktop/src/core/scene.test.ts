import { describe, expect, it, vi } from "vitest";
import type { Scene } from "./types";

// um Rust de faz de conta: guarda a cena e demora a gravar
let scene = { name: "antiga", grid: false, excluded: [] as string[] };
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (name: string, args: { command?: { scene: typeof scene } }) => {
    await new Promise((done) => setTimeout(done, 5));
    if (name === "state") return { snapshot: { view: { scene: { here: scene } } } };
    scene = args.command!.scene;
  },
}));

import { setScene } from "./api";

describe("gravação da cena", () => {
  it("não perde uma mudança feita enquanto outra ainda grava", async () => {
    await Promise.all([
      setScene("c", { name: "nova" }),
      setScene("c", { grid: true }),
      setScene("c", (now: Scene) => ({ excluded: [...now.excluded, "a"] })),
      setScene("c", (now: Scene) => ({ excluded: [...now.excluded, "b"] })),
    ]);
    expect(scene).toEqual({ name: "nova", grid: true, excluded: ["a", "b"] });
  });
});
