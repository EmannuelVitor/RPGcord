import type { ReactNode } from "react";
import { BrandMark } from "./BrandMark";
import moon from "../../../../convite/lua.svg";

/** Entrada, autenticação e espera por uma mesa. */
export function Portal({ children }: { children: ReactNode }) {
  return (
    <main className="relative isolate flex min-h-screen flex-col overflow-hidden bg-bg-deep px-[7vw] py-[5vh]">
      <img className="absolute inset-0 -z-20 h-full w-full object-cover object-[64%_50%]" src={moon} alt="" />
      <div className="absolute inset-0 -z-10 bg-[linear-gradient(90deg,#0a0714_0%,#0d091bf7_20%,#0f0a20cf_36%,#0e0a1a33_54%,transparent_69%)]" />
      <div className="flex items-center gap-2 font-display text-[21px] font-semibold tracking-tight">
        <BrandMark size={48} /> Cantinho do RPG
      </div>
      <div className="my-auto w-[37vw] max-w-[378px] py-9">{children}</div>
      <div aria-hidden className="h-8" />
    </main>
  );
}

export function PortalTitle({ children, hint }: { children: ReactNode; hint: string }) {
  return (
    <div className="mb-2 flex flex-col gap-4">
      <h1 className="text-[clamp(36px,3.8vw,52px)] leading-[1.03] text-balance" aria-live="polite">{children}</h1>
      <p className="text-[15px] leading-6 text-ink-dim">{hint}</p>
    </div>
  );
}
