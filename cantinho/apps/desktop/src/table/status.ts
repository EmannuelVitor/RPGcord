import type { NetState, Status } from "../core/types";

export const STATUS_TEXT: Record<Status["state"], string> = {
  connecting: "Conectando...",
  waiting: "Aguardando o mestre aceitar",
  online: "Na mesa",
  offline: "Sem conexão com o mestre; tentando de novo",
  rejected: "Recusado ou removido pelo mestre",
  wrong_master: "Quem respondeu não é o mestre deste código",
};

/** O que a conexão atual diz de uma campanha; nada, se ela não é a da conexão. */
export function networkNote(net: NetState | null, campaign: string) {
  if (net?.campaign !== campaign) return null;
  if (net.role === "master") return { text: "na rede", ok: true };
  return { text: net.status.state === "online" ? "na rede" : STATUS_TEXT[net.status.state], ok: net.status.state === "online" };
}

export const isRemoved = (net: NetState | null, campaign: string) =>
  net?.role === "player" && net.campaign === campaign && net.status.state === "rejected";
