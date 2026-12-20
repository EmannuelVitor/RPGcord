import type { CampaignMember } from "@/lib/types";

/** A mesma paleta do app de PC. O dourado é reservado ao mestre. */
export const CHAT_COLORS = ["#6fd3ff", "#ff8fa3", "#8ee68a", "#c9a6ff", "#ff9f5a", "#4fe0c8", "#f48ce0", "#e6e265", "#8fb0ff", "#ff7a7a", "#b7e36b", "#67c7a0", "#d7a58a", "#a9c4d6", "#e2b8ff", "#f5b85c", "#b7f6dc", "#ffccb1", "#a398ff", "#f3f0ff"];
export const GM_COLOR = "#f5b85c";

export function memberColor(members: CampaignMember[], userId: string) {
  const member = members.find((item) => item.userId === userId);
  if (member?.role === "gm") return member.chatColor && CHAT_COLORS.includes(member.chatColor) ? member.chatColor : GM_COLOR;
  if (member?.chatColor && member.chatColor !== GM_COLOR && CHAT_COLORS.includes(member.chatColor)) return member.chatColor;
  const others = CHAT_COLORS.filter((color) => color !== GM_COLOR);
  const index = members.filter((item) => item.role !== "gm").map((item) => item.userId).sort().indexOf(userId);
  return others[Math.max(0, index) % others.length];
}
