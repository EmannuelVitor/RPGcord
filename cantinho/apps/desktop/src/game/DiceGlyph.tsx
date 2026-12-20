/** Silhueta e arestas de cada dado do catálogo. */
const DICE: Record<number, [string, string]> = {
  4: ["M20 3 38 34H2Z", "M20 3V23L2 34M20 23 38 34"],
  6: ["M20 2 36 10V30L20 38 4 30V10Z", "M4 10 20 18 36 10M20 18V38"],
  8: ["M20 2 37 24 20 38 3 24Z", "M3 24H37L20 11 3 24M20 11V2"],
  10: ["M20 2 38 19 20 38 2 19Z", "M20 2 10 23 20 28 30 23 20 2M2 19 10 23 20 38 30 23 38 19"],
  12: ["M20 2 31 6 38 16 36 26 27 36 13 36 4 26 2 16 9 6Z", "M20 9 31 17 27 29H13L9 17ZM20 9V2M31 17 38 16M27 29V36M13 29V36M9 17 2 16"],
  20: ["M20 2 36 11V29L20 38 4 29V11Z", "M20 2V11H4L11 26 4 29M20 11H36L29 26 36 29M20 11 11 26H29ZM11 26 20 38 29 26"],
  100: ["M20 2 32 7 38 20 32 33 20 38 8 33 2 20 8 7Z", "M20 2 11 12 2 20 11 28 20 38 29 28 38 20 29 12ZM8 7 11 12 8 33 11 28H29L32 33 29 12 32 7M11 12H29"],
};

export function DiceGlyph({ sides, size = 28 }: { sides: number; size?: number }) {
  const [shape, edges] = DICE[sides] ?? DICE[20];
  return (
    <svg width={size} height={size} viewBox="0 0 40 40" aria-hidden fill="none" stroke="currentColor" strokeLinejoin="round" strokeLinecap="round">
      <path d={shape} fill="currentColor" fillOpacity=".1" strokeWidth="2" />
      <path d={edges} strokeWidth="1.5" />
    </svg>
  );
}
