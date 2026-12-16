import type { AccountState } from "./api";

export type Step = "choose" | "waiting" | "name" | "done";

/** O que as boas-vindas mostram. Quem já tem nome neste PC vai direto para o início. */
export function welcomeStep(account: AccountState, name: string | null, skipped: boolean): Step {
  if (name !== null) return "done";
  if (account.state === "waiting") return "waiting";
  if (account.state === "signed_out" && !skipped) return "choose";
  return "name";
}
