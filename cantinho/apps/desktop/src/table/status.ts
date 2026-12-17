import type { NetState, Status } from "../core/types";

export const STATUS_TEXT: Record<Status["state"], string> = {
  connecting: "Conectando...",
  waiting: "Aguardando o mestre aceitar",
  online: "Na mesa",
  offline: "Sem conexão com o mestre; tentando de novo",
  rejected: "Recusado ou removido pelo mestre",
  wrong_master: "Quem respondeu não é o mestre deste código",
  elsewhere: "Aberta em outro aparelho",
};

export const statusText = (status: Status, online: boolean) =>
  online && status.state === "offline" ? "O mestre não está online" : STATUS_TEXT[status.state];

/** O código de um `app.cantinho://entrar#CÓDIGO`; nada, se o link traz qualquer outra coisa. */
export const inviteFromLink = (link: string) =>
  /^app\.cantinho:\/\/entrar\/?#([0-9A-HJKMNP-TV-Z]{12})$/i.exec(link)?.[1].toUpperCase() ?? null;

/** O convite pela internet tem 12 símbolos; o código da rede local, 26. */
export function kindOfCode(code: string): "internet" | "lan" | null {
  const length = code.replace(/[\s-]/g, "").length;
  return length === 12 ? "internet" : length === 26 ? "lan" : null;
}

/** O que a conexão atual diz de uma campanha; nada, se ela não é a da conexão. */
export function networkNote(net: NetState | null, campaign: string) {
  if (net?.campaign !== campaign) return null;
  const on = net.online ? "pela internet" : "na rede";
  if (net.role === "master") return { text: on, ok: true };
  const ok = net.status.state === "online";
  return { text: ok ? on : statusText(net.status, net.online), ok };
}

export const isRemoved = (net: NetState | null, campaign: string) =>
  net?.role === "player" && net.campaign === campaign && net.status.state === "rejected";
