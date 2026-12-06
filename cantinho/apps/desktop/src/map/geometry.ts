// As contas do tabuleiro. Posições são porcentagens do mapa; raios e distâncias, da largura.
import type { Area, Fit } from "../core/types";

export type Point = { x: number; y: number };
export type Size = { width: number; height: number };

const percent = (value: number) => Math.min(100, Math.max(0, value));

/** O tamanho do mapa a 100% de zoom. */
export function fitSize(view: Size, image: Size | null, fit: Fit): Size {
  if (!image || fit === "stretch") return view;
  const pick = fit === "cover" ? Math.max : Math.min;
  const scale = pick(view.width / image.width, view.height / image.height);
  return { width: image.width * scale, height: image.height * scale };
}

export function toPercent(client: Point, box: { left: number; top: number } & Size): Point {
  return { x: percent(((client.x - box.left) / box.width) * 100), y: percent(((client.y - box.top) / box.height) * 100) };
}

export const clampZoom = (zoom: number) => Math.min(3, Math.max(0.5, zoom));

/** `aspect` é a altura do mapa dividida pela largura. */
export const distance = (a: Point, b: Point, aspect: number) => Math.hypot(a.x - b.x, (a.y - b.y) * aspect);

export function stroke(areas: Area[], at: Point, mode: "reveal" | "hide", radius: number, aspect: number): Area[] {
  if (mode === "hide") return areas.filter((area) => distance(area, at, aspect) > radius);
  return [...areas, { x: at.x, y: at.y, radius }];
}

/** Sem isto um arraste curto geraria centenas de círculos quase iguais. */
export const farEnough = (last: Point | undefined, at: Point, radius: number, aspect: number) =>
  !last || distance(last, at, aspect) >= radius / 2;
