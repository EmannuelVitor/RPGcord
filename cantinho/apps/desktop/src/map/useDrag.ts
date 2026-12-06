// Arrastar coisas sobre o mapa. A posição solta fica na tela até a visão mudar.
import { type PointerEvent, type RefObject, useRef, useState } from "react";
import { type Point, toPercent } from "./geometry";

type Thing = { id: string; x: number; y: number };
type Held = Thing & { from: Point; dropped: boolean };

/** Quanto segurar a posição solta se nada mudar (sem conexão, por exemplo). */
const HOLD = 1000;

export function useDrag(map: RefObject<HTMLDivElement | null>, drop: (id: string, at: Point) => Promise<unknown>) {
  const [held, setHeld] = useState<Held>();
  const start = useRef<{ thing: Thing; x: number; y: number; moved: boolean } | undefined>(undefined);
  const point = (event: PointerEvent) => toPercent({ x: event.clientX, y: event.clientY }, map.current!.getBoundingClientRect());

  /** Onde desenhar a coisa agora. */
  const at = <T extends Thing>(thing: T): Point => {
    const waiting = held && held.id === thing.id && (!held.dropped || (thing.x === held.from.x && thing.y === held.from.y));
    return waiting ? held : thing;
  };

  /** `tap` é o clique sem arrastar; sem `movable`, só ele funciona. */
  const bind = (thing: Thing, movable: boolean, tap?: () => void) => ({
    onPointerDown: (event: PointerEvent<HTMLElement>) => {
      event.stopPropagation();
      if (event.button !== 0) return;
      event.currentTarget.setPointerCapture(event.pointerId);
      start.current = { thing, x: event.clientX, y: event.clientY, moved: false };
    },
    onPointerMove: (event: PointerEvent) => {
      const from = start.current;
      if (!from || from.thing.id !== thing.id || !movable) return;
      if (!from.moved && Math.hypot(event.clientX - from.x, event.clientY - from.y) < 4) return;
      from.moved = true;
      setHeld({ id: thing.id, ...point(event), from: from.thing, dropped: false });
    },
    onPointerUp: (event: PointerEvent) => {
      const from = start.current;
      start.current = undefined;
      if (!from || from.thing.id !== thing.id) return;
      if (!from.moved) return tap?.();
      const to = point(event);
      const dropped = { id: thing.id, ...to, from: from.thing, dropped: true };
      setHeld(dropped);
      void drop(thing.id, to).then(() => setTimeout(() => setHeld((now) => (now === dropped ? undefined : now)), HOLD));
    },
    onPointerCancel: () => {
      start.current = undefined;
      setHeld(undefined);
    },
  });

  return { at, bind };
}
