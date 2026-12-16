import { describe, expect, it } from "vitest";
import { welcomeStep } from "./step";

const profile = { id: "u1", name: "Ana", avatar_url: null };

describe("welcomeStep", () => {
  it.each([
    [{ state: "unavailable" }, null, false, "name"],
    [{ state: "signed_out" }, null, false, "choose"],
    [{ state: "signed_out" }, null, true, "name"],
    [{ state: "waiting" }, null, false, "waiting"],
    [{ state: "signed_in", profile }, null, false, "name"],
    [{ state: "signed_out" }, "Ana", false, "done"],
    [{ state: "waiting" }, "Ana", false, "done"],
  ] as const)("%o nome %s pulou %s -> %s", (account, name, skipped, step) => {
    expect(welcomeStep(account, name, skipped)).toBe(step);
  });
});
