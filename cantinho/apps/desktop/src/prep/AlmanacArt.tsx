import { useId } from "react";

/** Vinhetas da campanha. Apenas decorativas, sem dados da mesa. */
export function AlmanacArt({ kind }: { kind: "book" | "npc" | "monster" | "letter" }) {
  const id = useId();
  return (
    <svg viewBox="0 0 136 98" width="136" aria-hidden="true" fill="none" strokeLinecap="round" strokeLinejoin="round">
      <defs>
        <linearGradient id={id} x2=".8" y2="1">
          <stop stopColor="#a98bfd" />
          <stop offset="1" stopColor="#403467" />
        </linearGradient>
      </defs>
      <circle cx="68" cy="49" r="40" stroke="#715ba1" strokeDasharray="2 5" />
      <circle cx="68" cy="49" r="35" fill="#291d4b" stroke="#594680" />
      <path d="m14 35 15-13 19 5m49 35 16-12 13 8" stroke="#725a98" />
      <path d="M14 35h.1M29 22h.1M48 27h.1M113 50h.1M126 58h.1M19 76h.1M88 12h.1" stroke="#d5c4ff" strokeWidth="3" />
      <path fill="#ffd997" d="M22 49q1 7 6 8-5 1-6 8-1-7-6-8 5-1 6-8m89-30q1 6 6 7-5 1-6 7-1-6-6-7 5-1 6-7m-7 50 1.5 3 3 1-3 1-1.5 3-1-3-3-1 3-1Z" />
      <g stroke="#d8c8ff" strokeWidth="1.6" fill={`url(#${id})`}>
        {kind === "book" && (
          <>
            <path d="M30 43q23-4 37 5 15-9 37-5v30q-20-3-37 5-14-8-37-5Z" fill="#513f81" />
            <path d="M35 36q19-2 32 7 13-9 32-7v32q-19-2-32 6-13-8-32-6Z" />
            <path d="M67 43v30M42 45q8 0 17 4m-17 3q8 0 17 4m-17 3 9 1M74 63q7-4 17-4" stroke="#ede1ff" opacity=".7" />
            <path d="M101 13Q76 16 75 49l14-8-3-2 7-2 5-8-6 1 7-5Z" fill="#f2b65a" stroke="#ffe4b4" />
            <path d="m73 55 20-31" stroke="#644274" />
          </>
        )}
        {kind === "npc" && (
          <>
            <path d="M34 73q5-9 13-13-7-7-4-18 9-24 25-26 16 2 25 26 3 11-4 18 9 5 13 13-34 19-68 0Z" />
            <path d="M48 52q3-16 20-27 18 12 20 27-20 28-40 0Z" fill="#1a102d" />
            <path d="M48 60q15 2 36 17M88 60 54 79" stroke="#e6d7ff" />
            <path d="M68 64 74 70 68 76 62 70Z" stroke="#ffe2a6" fill="#f2b65a" />
            <path d="m56 46 6 2m18-2-6 2" stroke="#ffdb90" strokeWidth="3" />
          </>
        )}
        {kind === "monster" && (
          <>
            <path d="M53 40Q34 34 32 17q-7 24 17 39m34-16q19-6 21-23 7 24-17 39" fill="#ebaf5a" stroke="#ffd698" />
            <path d="m49 62-11-10 12-1-7-23 16 7 9-18 9 18 16-7-7 23 12 1-11 10-10 14-9 5-9-5Z" />
            <path d="m49 44 14 8-5 3Zm38 0-14 8 5 3Z" fill="#ffcf74" stroke="#ffeab5" />
            <path d="m68 33 4 9-4 5-4-5Z" fill="#f1ddff" />
            <path d="m60 59-4 10 12 4 12-4-4-10m-14 5 1 2m11-2-1 2" stroke="#3a2961" />
          </>
        )}
        {kind === "letter" && (
          <>
            <path d="m34 36 34-20 34 20v36H34Z" fill="#4d397c" />
            <path d="M43 26h50v40H43Z" fill="#d0baf6" />
            <path d="M55 36h26m-26 7h15" stroke="#76529b" />
            <path d="m34 36 34 21 34-21v37H34Z" />
            <path d="m34 72 26-19m42 19L76 53" />
            <circle cx="68" cy="54" r="9" fill="#f2b65a" stroke="#ffe5ae" />
            <path d="m68 49 3 5-3 5-3-5Z" fill="#684a82" stroke="none" />
          </>
        )}
      </g>
    </svg>
  );
}
