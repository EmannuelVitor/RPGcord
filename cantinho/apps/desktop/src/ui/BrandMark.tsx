import { useId } from "react";

/** O selo do RPGcord original (components/BrandMark.tsx): losango violeta com um d20 de frente. */
export function BrandMark({ size = 40 }: { size?: number }) {
  const id = useId();
  return (
    <svg width={size} height={size} viewBox="0 0 64 64" aria-hidden className="shrink-0">
      <defs>
        <linearGradient id={`${id}seal`} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#45376d" />
          <stop offset="1" stopColor="#8b73d8" />
        </linearGradient>
      </defs>
      <g transform="rotate(45 32 32)">
        <rect x="12" y="12" width="40" height="40" rx="10" fill={`url(#${id}seal)`} stroke="#d5c9f4" strokeOpacity=".5" strokeWidth="1.5" />
      </g>
      <g fill="none" stroke="#f4eeff" strokeWidth="2.1" strokeLinejoin="round" strokeLinecap="round">
        <path d="M32 19 L43.25 25.5 L43.25 38.5 L32 45 L20.75 38.5 L20.75 25.5 Z" />
        <path d="M32 25.5 L37.63 35.25 L26.37 35.25 Z" fill="#fff" fillOpacity=".2" />
        <path d="M32 25.5 L32 19 M26.37 35.25 L20.75 38.5 M37.63 35.25 L43.25 38.5 M32 25.5 L43.25 25.5 M37.63 35.25 L32 45 M26.37 35.25 L20.75 25.5" />
      </g>
      <path d="M48.77 10.24 Q49.98 14.53 54.27 15.74 Q49.98 16.96 48.77 21.25 Q47.56 16.96 43.26 15.74 Q47.56 14.53 48.77 10.24 Z" fill="#f0d9a6" />
    </svg>
  );
}
