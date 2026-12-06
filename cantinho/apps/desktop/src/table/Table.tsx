import { ArrowLeft, BookOpen, Dices, NotebookPen, ScrollText, Swords, Users, X } from "lucide-react";
import { type PointerEvent, type ReactNode, useState } from "react";
import type { Run } from "../core/api";
import type { AppState, CampaignItem } from "../core/types";
import { Board } from "../map/Board";
import { netOf } from "./NetworkSection";
import { TablePanel } from "./TablePanel";

type Props = { state: AppState; item: CampaignItem; run: Run; onBack: () => void };

const LATER = [
  [ScrollText, "Ficha"],
  [Dices, "Dados"],
  [Swords, "Iniciativa"],
  [BookOpen, "Diário"],
  [NotebookPen, "Notas"],
] as const;

const WIDTH = { start: 340, min: 280, max: 560 };

export function Table({ state, item, run, onBack }: Props) {
  const [open, setOpen] = useState(true);
  const [width, setWidth] = useState(WIDTH.start);
  const view = state.snapshot?.view;
  const net = netOf(state.net, item);
  const requests = net?.role === "master" ? net.waiting.length : 0;

  const drag = (event: PointerEvent<HTMLDivElement>) => {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    setWidth(Math.min(WIDTH.max, Math.max(WIDTH.min, window.innerWidth - event.clientX)));
  };

  return (
    <div className="flex h-screen">
      <nav className="flex w-20 shrink-0 flex-col items-center gap-1 border-r border-line bg-surface py-3">
        <Tab icon={<ArrowLeft size={20} />} label="Início" onClick={onBack} />
        <Tab icon={<Users size={20} />} label="Mesa" active={open} badge={requests} onClick={() => setOpen(!open)} />
        {LATER.map(([Icon, label]) => (
          <Tab key={label} icon={<Icon size={20} />} label={label} disabled />
        ))}
      </nav>
      <main className="flex min-w-0 flex-1 flex-col">
        <header className="border-b border-line px-5 py-3">
          <h1 className="truncate text-lg">{view?.name ?? item.name ?? "Mesa"}</h1>
          {view?.description && <p className="truncate text-ink-dim">{view.description}</p>}
        </header>
        {view ? (
          <Board view={view} run={run} />
        ) : (
          <div className="flex flex-1 items-center justify-center bg-bg-deep p-6 text-center text-ink-faint">
            Esta mesa não está disponível neste PC: ainda não chegou ou você foi removido.
          </div>
        )}
      </main>
      {open && (
        <aside style={{ width }} className="relative flex shrink-0 flex-col border-l border-line bg-surface">
          <div
            role="separator"
            aria-label="Alargar o painel"
            className="absolute inset-y-0 -left-1 w-2 cursor-col-resize"
            onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
            onPointerMove={drag}
          />
          <header className="flex items-center justify-between border-b border-line px-4 py-3">
            <h2 className="text-lg">Mesa</h2>
            <button type="button" aria-label="Fechar painel" className="cursor-pointer" onClick={() => setOpen(false)}>
              <X size={18} />
            </button>
          </header>
          <div className="flex-1 overflow-y-auto p-4">
            <TablePanel state={state} item={item} run={run} />
          </div>
        </aside>
      )}
    </div>
  );
}

type TabProps = { icon: ReactNode; label: string; active?: boolean; badge?: number; disabled?: boolean; onClick?: () => void };

function Tab({ icon, label, active, badge, disabled, onClick }: TabProps) {
  return (
    <button
      type="button"
      disabled={disabled}
      title={disabled ? "Chega numa próxima entrega" : undefined}
      onClick={onClick}
      className={`relative flex w-16 cursor-pointer flex-col items-center gap-1 rounded-control py-2 text-meta hover:bg-surface-hover disabled:cursor-default disabled:opacity-40 disabled:hover:bg-transparent ${active ? "bg-selected text-accent" : "text-ink-dim"}`}
    >
      {icon}
      {label}
      {!!badge && <span className="absolute right-2 top-1 rounded-full bg-primary px-1.5 text-micro text-on-primary">{badge}</span>}
    </button>
  );
}
