// A névoa e os brilhos. O viewBox segue a proporção do mapa: assim os raios continuam redondos.
import { useId } from "react";
import type { Scene, View } from "../core/types";
import { isGm, mine } from "./pieces";

type Props = { view: View; scene: Scene; aspect: number };

const svg = "pointer-events-none absolute inset-0 size-full";

const gray = (intensity: number) => {
  const value = Math.round(255 * (1 - intensity));
  return `rgb(${value},${value},${value})`;
};

export function Fog({ view, scene, aspect }: Props) {
  const id = useId().replace(/:/g, "");
  const gm = isGm(view);
  const eyes = Object.values(view.tokens).filter(
    (token) => "hero" in token.kind && (gm || scene.vision === "shared" || mine(view, token)),
  );
  const lights = scene.lights.filter((light) => light.enabled);
  const blend = { mixBlendMode: "multiply" } as const;
  return (
    <svg className={svg} viewBox={`0 0 100 ${100 * aspect}`} preserveAspectRatio="none">
      <defs>
        <radialGradient id={`eye${id}`}>
          <stop offset="58%" stopColor="#000" />
          <stop offset="82%" stopColor="#777" />
          <stop offset="100%" stopColor="#fff" />
        </radialGradient>
        {lights.map((light) => (
          <radialGradient key={light.id} id={`lit${id}${light.id}`}>
            <stop offset="0%" stopColor={gray(light.intensity)} />
            <stop offset={light.bright / light.dim} stopColor={gray(light.intensity)} />
            <stop offset="100%" stopColor="#fff" />
          </radialGradient>
        ))}
        <mask id={`fog${id}`}>
          <rect width="100" height={100 * aspect} fill="#fff" />
          <g style={{ isolation: "isolate" }}>
            {eyes.map((token) => (
              <circle key={token.id} cx={token.x} cy={token.y * aspect} r={token.vision ?? scene.vision_radius} fill={`url(#eye${id})`} style={blend} />
            ))}
            {lights.map((light) => (
              <circle key={light.id} cx={light.x} cy={light.y * aspect} r={light.dim} fill={`url(#lit${id}${light.id})`} style={blend} />
            ))}
            {scene.revealed.map((area, index) => (
              <circle key={index} cx={area.x} cy={area.y * aspect} r={area.radius} fill="#000" style={blend} />
            ))}
          </g>
        </mask>
      </defs>
      <rect width="100" height={100 * aspect} fill="#000" opacity={gm ? 0.5 : 1} mask={`url(#fog${id})`} />
    </svg>
  );
}

export function Glows({ scene, aspect }: Omit<Props, "view">) {
  const id = useId().replace(/:/g, "");
  const lights = scene.lights.filter((light) => light.enabled);
  return (
    <svg className={svg} viewBox={`0 0 100 ${100 * aspect}`} preserveAspectRatio="none">
      {lights.map((light) => (
        <g key={light.id}>
          <radialGradient id={`glow${id}${light.id}`}>
            <stop offset="0%" stopColor={light.color} stopOpacity={light.intensity * 0.6} />
            <stop offset={light.bright / light.dim} stopColor={light.color} stopOpacity={light.intensity * 0.35} />
            <stop offset="100%" stopColor={light.color} stopOpacity="0" />
          </radialGradient>
          <circle cx={light.x} cy={light.y * aspect} r={light.dim} fill={`url(#glow${id}${light.id})`} />
        </g>
      ))}
    </svg>
  );
}
