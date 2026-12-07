// O pincel da névoa: o traço fica na tela e é gravado uma vez, ao soltar.
import { type PointerEvent, type RefObject, useEffect, useRef, useState } from "react";
import type { Area } from "../core/types";
import { farEnough, type Point, stroke, toPercent } from "./geometry";
import type { Tool } from "./tool";

export function useBrush(map: RefObject<HTMLDivElement | null>, tool: Tool, revealed: Area[], commit: (areas: Area[]) => Promise<unknown>) {
  const [areas, setAreas] = useState<Area[]>();
  const painting = useRef<{ areas: Area[]; last?: Point } | undefined>(undefined);

  // largar o pincel (Esc, outro painel) no meio do traço joga o traço fora
  useEffect(() => {
    if (tool.kind === "reveal" || tool.kind === "hide") return;
    painting.current = undefined;
    setAreas(undefined);
  }, [tool.kind]);

  const paint = (event: PointerEvent) => {
    const now = painting.current;
    if (!now || (tool.kind !== "reveal" && tool.kind !== "hide")) return;
    const box = map.current!.getBoundingClientRect();
    const at = toPercent({ x: event.clientX, y: event.clientY }, box);
    const aspect = box.height / box.width;
    if (!farEnough(now.last, at, tool.radius, aspect)) return;
    now.areas = stroke(now.areas, at, tool.kind, tool.radius, aspect);
    now.last = at;
    setAreas(now.areas);
  };

  const end = () => {
    const done = painting.current;
    if (!done) return;
    painting.current = undefined;
    void commit(done.areas).then(() => painting.current || setAreas(undefined));
  };

  return {
    /** A névoa como está sendo pintada. */
    areas: areas ?? revealed,
    handlers: {
      onPointerDown: (event: PointerEvent<HTMLElement>) => {
        if (event.button !== 0) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        painting.current = { areas: areas ?? revealed };
        paint(event);
      },
      onPointerMove: paint,
      onPointerUp: end,
      onPointerCancel: end,
    },
  };
}
