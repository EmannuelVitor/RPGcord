import type { Light, Scene } from "../core/types";
import { newId } from "../core/api";
import type { Point } from "./geometry";

export const newLight = (at: Point): Light => ({ id: newId(), name: "Nova luz", ...at, bright: 8, dim: 16, intensity: 0.85, color: "#ffd27a", enabled: true });

export const has = (scene: Scene, light: Light) => scene.lights.some((other) => other.id === light.id);

/** A lista com esta luz no lugar da antiga, ou no fim. */
export const withLight = (scene: Scene, light: Light) =>
  has(scene, light) ? scene.lights.map((other) => (other.id === light.id ? light : other)) : [...scene.lights, light];

export const without = (scene: Scene, id: string) => scene.lights.filter((light) => light.id !== id);
