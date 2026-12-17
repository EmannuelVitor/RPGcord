// O que a tela diz de cada campanha em relação à conta.
export type CloudState = "local" | "synced" | "pending" | "conflict" | "remote_only" | "gone";

export type Badge = { label: string; action: string | null };

const BADGES: Record<CloudState, Badge> = {
  local: { label: "Só neste PC", action: "Enviar para minha conta" },
  synced: { label: "Na nuvem", action: null },
  pending: { label: "Enviando…", action: null },
  conflict: { label: "Mudou em dois aparelhos", action: "Escolher" },
  remote_only: { label: "Na sua conta", action: "Baixar" },
  gone: { label: "Apagada da nuvem", action: "Enviar de novo" },
};

export const badge = (state: CloudState): Badge => BADGES[state];

/** Há uma cópia na conta que apagar pode levar junto. */
export const inCloud = (state: CloudState | null) => state === "synced" || state === "pending" || state === "conflict";
