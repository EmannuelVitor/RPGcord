// O que o ponteiro do mestre faz no mapa.
export type Tool = { kind: "move" } | { kind: "reveal" | "hide"; radius: number } | { kind: "light" };

export const MOVE: Tool = { kind: "move" };
