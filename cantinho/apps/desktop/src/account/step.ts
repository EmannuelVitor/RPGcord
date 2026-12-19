import type { AccountState } from "./api";

export type Step = "choose" | "waiting" | "invite" | "name" | "done";

/** O que a entrada mostra. Com servidor, o app só abre para conta com acesso. */
export function welcomeStep(account: AccountState, name: string | null): Step {
  if (account.state === "waiting") return "waiting";
  if (account.state === "signed_out") return "choose";
  if (account.state === "signed_in" && !account.access.allowed) return "invite";
  return name === null ? "name" : "done";
}
