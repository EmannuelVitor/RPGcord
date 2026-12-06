import { describe, expect, it } from "vitest";
import { clampZoom, distance, farEnough, fitSize, stroke, toPercent } from "./geometry";

const view = { width: 800, height: 600 };

describe("tabuleiro", () => {
  it("ajusta o mapa à janela", () => {
    const image = { width: 1600, height: 800 };
    expect(fitSize(view, image, "contain")).toEqual({ width: 800, height: 400 });
    expect(fitSize(view, image, "cover")).toEqual({ width: 1200, height: 600 });
    expect(fitSize(view, image, "stretch")).toEqual(view);
    expect(fitSize(view, null, "contain")).toEqual(view);
  });

  it("converte o cursor em porcentagem sem sair do mapa", () => {
    expect(toPercent({ x: -10, y: 300 }, { left: 0, top: 0, width: 200, height: 600 })).toEqual({ x: 0, y: 50 });
  });

  it("limita o zoom", () => {
    expect(clampZoom(9)).toBe(3);
    expect(clampZoom(0)).toBe(0.5);
  });

  it("mede distâncias na largura do mapa", () => {
    expect(distance({ x: 0, y: 0 }, { x: 0, y: 10 }, 0.5)).toBe(5);
  });

  it("revela e encobre com o pincel", () => {
    expect(stroke([], { x: 10, y: 10 }, "reveal", 8, 1)).toEqual([{ x: 10, y: 10, radius: 8 }]);
    const near = { x: 10, y: 18, radius: 4 };
    const far = { x: 10, y: 19, radius: 4 };
    expect(stroke([near, far], { x: 10, y: 10 }, "hide", 8, 1)).toEqual([far]);
  });

  it("só marca de novo depois de meio pincel", () => {
    const at = { x: 0, y: 0 };
    expect(farEnough(undefined, at, 10, 1)).toBe(true);
    expect(farEnough(at, { x: 4, y: 0 }, 10, 1)).toBe(false);
    expect(farEnough(at, { x: 6, y: 0 }, 10, 1)).toBe(true);
  });
});
