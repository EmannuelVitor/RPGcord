import { describe, expect, it } from "vitest";
import { GM_COLOR, memberColor } from "../lib/chat-colors";
import type { CampaignMember } from "../lib/types";

const member = (userId: string, role: "gm" | "player", chatColor?: string): CampaignMember => ({ userId, name: userId, role, chatColor });

describe("cor do chat", () => {
  const members = [member("m", "gm"), member("b", "player"), member("a", "player", "#8ee68a"), member("c", "player", GM_COLOR)];
  it("usa a escolhida, guarda o dourado para o mestre e dá uma cor a quem não escolheu", () => {
    expect(memberColor(members, "a")).toBe("#8ee68a");
    expect(memberColor(members, "m")).toBe(GM_COLOR);
    expect(memberColor(members, "c")).not.toBe(GM_COLOR);
    expect(memberColor(members, "b")).not.toBe(memberColor(members, "c"));
  });
});
