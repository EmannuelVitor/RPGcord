import { expect, test } from "vitest";
import { badge, inCloud } from "./cloud";

test.each([
  ["local", "Só neste PC", "Enviar para minha conta"],
  ["synced", "Na nuvem", null],
  ["pending", "Enviando…", null],
  ["conflict", "Mudou em dois aparelhos", "Escolher"],
  ["remote_only", "Na sua conta", "Baixar"],
  ["gone", "Apagada da nuvem", "Enviar de novo"],
] as const)("%s", (state, label, action) => {
  expect(badge(state)).toEqual({ label, action });
});

test("apagar da nuvem só é oferecido para o que está nela", () => {
  expect(["local", "gone", "remote_only", null].map((s) => inCloud(s as never))).toEqual([false, false, false, false]);
  expect((["synced", "pending", "conflict"] as const).map(inCloud)).toEqual([true, true, true]);
});
