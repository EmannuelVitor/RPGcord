// A janela do mapa: tamanho, zoom pela roda (no ponto sob o cursor) e arraste do fundo.
import { type PointerEvent, useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { clampZoom, fitSize, type Size } from "./geometry";
import type { Fit } from "../core/types";

export function useViewport(image: Size | null, fit: Fit) {
  const scroller = useRef<HTMLDivElement>(null);
  const map = useRef<HTMLDivElement>(null);
  const [view, setView] = useState<Size>({ width: 900, height: 520 });
  const [zoom, setZoom] = useState(1);
  const anchor = useRef<{ x: number; y: number; mapX: number; mapY: number } | undefined>(undefined);
  const grab = useRef<{ x: number; y: number; left: number; top: number } | undefined>(undefined);

  useEffect(() => {
    const node = scroller.current!;
    const observer = new ResizeObserver(() => setView({ width: Math.max(1, node.clientWidth), height: Math.max(1, node.clientHeight) }));
    observer.observe(node);
    return () => observer.disconnect();
  }, []);

  /** Muda o zoom mantendo no lugar o ponto da tela (ou o centro). */
  const zoomBy = useCallback((factor: number, x?: number, y?: number) => {
    const box = map.current!.getBoundingClientRect();
    const frame = scroller.current!.getBoundingClientRect();
    const px = x ?? frame.left + frame.width / 2;
    const py = y ?? frame.top + frame.height / 2;
    anchor.current = { x: px, y: py, mapX: (px - box.left) / box.width, mapY: (py - box.top) / box.height };
    setZoom((now) => clampZoom(now * factor));
  }, []);

  useLayoutEffect(() => {
    const at = anchor.current;
    if (!at) return;
    anchor.current = undefined;
    const box = map.current!.getBoundingClientRect();
    scroller.current!.scrollLeft += box.left + box.width * at.mapX - at.x;
    scroller.current!.scrollTop += box.top + box.height * at.mapY - at.y;
  }, [zoom]);

  // a escuta do React é passiva e não deixaria impedir a rolagem
  useEffect(() => {
    const node = scroller.current!;
    const wheel = (event: WheelEvent) => {
      event.preventDefault();
      zoomBy(Math.exp(-event.deltaY * 0.0015), event.clientX, event.clientY);
    };
    node.addEventListener("wheel", wheel, { passive: false });
    return () => node.removeEventListener("wheel", wheel);
  }, [zoomBy]);

  const base = fitSize(view, image, fit);
  const size = { width: base.width * zoom, height: base.height * zoom };

  const pan = {
    onPointerDown: (event: PointerEvent<HTMLDivElement>) => {
      const node = event.currentTarget;
      node.setPointerCapture(event.pointerId);
      grab.current = { x: event.clientX, y: event.clientY, left: node.scrollLeft, top: node.scrollTop };
    },
    onPointerMove: (event: PointerEvent<HTMLDivElement>) => {
      const start = grab.current;
      if (!start) return;
      event.currentTarget.scrollLeft = start.left - (event.clientX - start.x);
      event.currentTarget.scrollTop = start.top - (event.clientY - start.y);
    },
    onPointerUp: () => (grab.current = undefined),
    onPointerCancel: () => (grab.current = undefined),
  };

  return {
    scroller,
    map,
    size,
    zoom,
    zoomBy,
    reset: () => setZoom(1),
    stage: { width: Math.max(view.width, size.width), height: Math.max(view.height, size.height) },
    pan,
  };
}
