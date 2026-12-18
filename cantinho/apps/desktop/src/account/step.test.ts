import { describe, expect, it } from "vitest";
import { welcomeStep } from "./step";

const profile = { id: "u1", name: "Ana", avatar_url: null };
const signed = (allowed: boolean) => ({ state: "signed_in", profile, access: { allowed, can_invite: false, admin: false } }) as const;

describe("welcomeStep", () => {
  it.each([
    // sem servidor compilado não há convite a conferir
    [{ state: "unavailable" }, null, "name"],
    [{ state: "unavailable" }, "Ana", "done"],
    [{ state: "signed_out" }, null, "choose"],
    [{ state: "signed_out" }, "Ana", "choose"],
    [{ state: "waiting" }, "Ana", "waiting"],
    [signed(false), null, "invite"],
    [signed(false), "Ana", "invite"],
    [signed(true), null, "name"],
    [signed(true), "Ana", "done"],
  ] as const)("%o nome %s -> %s", (account, name, step) => {
    expect(welcomeStep(account, name)).toBe(step);
  });
});
