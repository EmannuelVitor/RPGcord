import type { Status } from "../core/types";

export const STATUS_TEXT: Record<Status["state"], string> = {
  connecting: "Conectando...",
  waiting: "Aguardando o mestre aceitar",
  online: "Na mesa",
  offline: "Sem conexão com o mestre; tentando de novo",
  rejected: "Recusado ou removido pelo mestre",
  wrong_master: "Quem respondeu não é o mestre deste código",
};
