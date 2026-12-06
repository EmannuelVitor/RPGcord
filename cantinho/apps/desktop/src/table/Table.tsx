import { ArrowLeft, BookOpen, Dices, Library, Map as MapIcon, NotebookPen, ScrollText, Swords, UserRound, Users, X } from "lucide-react";
import { type PointerEvent, type ReactNode, useEffect, useState } from "react";
import type { Run } from "../core/api";
import { DicePanel } from "../game/DicePanel";
import { InitiativePanel } from "../game/InitiativePanel";
import { SheetPanel } from "../game/SheetPanel";
import type { AppState, CampaignItem, Light } from "../core/types";
import { JournalPanel } from "../prep/JournalPanel";
import { NotesPanel } from "../prep/NotesPanel";
import { NpcPanel } from "../prep/NpcPanel";
import { PreparePanel } from "../prep/PreparePanel";
import { Board } from "../map/Board";
import { isGm, sceneOf } from "../map/pieces";
import { ScenePanel } from "../map/ScenePanel";
import { MOVE } from "../map/tool";
import { netOf } from "./NetworkSection";
import { TablePanel } from "./TablePanel";

type Props = { state: AppState; item: CampaignItem; run: Run; onBack: () => void };

const ALL = [
  ["ficha", ScrollText],
  ["dados", Dices],
  ["iniciativa", Swords],
  ["diario", BookOpen],
  ["notas", NotebookPen],
] as const;

const GM_ONLY = [
  ["npcs", UserRound],
  ["preparar", Library],
] as const;

const TITLE = { mesa: "Mesa", cena: "Cena", ficha: "Ficha", dados: "Dados", iniciativa: "Iniciativa", diario: "Diário", notas: "Notas", npcs: "NPCs", preparar: "Preparar" };

const WIDTH = { start: 340, min: 280, max: 560 };

export function Table({ state, item, run, onBack }: Props) {
  const [panel, setPanel] = useState<keyof typeof TITLE | undefined>("mesa");
  const [tool, setTool] = useState(MOVE);
  const [editing, setEditing] = useState<Light>();
  const [width, setWidth] = useState(WIDTH.start);
  const view = state.snapshot?.view;
  const secrets = state.snapshot?.secrets;
  const pending = state.snapshot?.pending ?? [];
  const scene = view && isGm(view) ? sceneOf(view) : undefined;
  const net = netOf(state.net, item);
  const requests = net?.role === "master" ? net.waiting.length : 0;

  /** Trocar de painel larga o pincel e a luz em edição. */
  const show = (next?: keyof typeof TITLE) => {
    setPanel(next);
    setTool(MOVE);
    setEditing(undefined);
  };
  const toggle = (next: keyof typeof TITLE) => show(panel === next ? undefined : next);

  useEffect(() => {
    const escape = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      setTool(MOVE);
      setEditing(undefined);
    };
    window.addEventListener("keydown", escape);
    return () => window.removeEventListener("keydown", escape);
  }, []);

  const drag = (event: PointerEvent<HTMLDivElement>) => {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    setWidth(Math.min(WIDTH.max, Math.max(WIDTH.min, window.innerWidth - event.clientX)));
  };

  return (
    <div className="flex h-screen">
      <nav className="flex w-20 shrink-0 flex-col items-center gap-1 border-r border-line bg-surface py-3 overflow-y-auto">
        <Tab icon={<ArrowLeft size={20} />} label="Início" onClick={onBack} />
        <Tab icon={<Users size={20} />} label="Mesa" active={panel === "mesa"} badge={requests} onClick={() => toggle("mesa")} />
        {scene && <Tab icon={<MapIcon size={20} />} label="Cena" active={panel === "cena"} onClick={() => toggle("cena")} />}
        {[...ALL, ...(secrets ? GM_ONLY : [])].map(([key, Icon]) => (
          <Tab key={key} icon={<Icon size={20} />} label={TITLE[key]} active={panel === key} disabled={!view} onClick={() => toggle(key)} />
        ))}
      </nav>
      <main className="flex min-w-0 flex-1 flex-col">
        <header className="border-b border-line px-5 py-3">
          <h1 className="truncate text-lg">{view?.name ?? item.name ?? "Mesa"}</h1>
          {view?.description && <p className="truncate text-ink-dim">{view.description}</p>}
        </header>
        {view ? (
          <Board view={view} run={run} tool={tool} editing={editing} onEdit={(light) => { setEditing(light); if (light) setTool(MOVE); }} />
        ) : (
          <div className="flex flex-1 items-center justify-center bg-bg-deep p-6 text-center text-ink-faint">
            Esta mesa não está disponível neste PC: ainda não chegou ou você foi removido.
          </div>
        )}
      </main>
      {panel && (
        <aside style={{ width }} className="relative flex shrink-0 flex-col border-l border-line bg-surface">
          <div
            role="separator"
            aria-label="Alargar o painel"
            className="absolute inset-y-0 -left-1 w-2 cursor-col-resize"
            onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
            onPointerMove={drag}
          />
          <header className="flex items-center justify-between border-b border-line px-4 py-3">
            <h2 className="text-lg">{TITLE[panel]}</h2>
            <button type="button" aria-label="Fechar painel" className="cursor-pointer" onClick={() => show()}>
              <X size={18} />
            </button>
          </header>
          <div className="flex-1 overflow-y-auto p-4">
            {panel === "cena" && view && scene ? (
              <ScenePanel view={view} scene={scene} run={run} tool={tool} onTool={setTool} onEditLight={setEditing} />
            ) : panel === "ficha" && view ? (
              <SheetPanel view={view} pending={pending} run={run} />
            ) : panel === "dados" && view ? (
              <DicePanel view={view} pending={pending} run={run} />
            ) : panel === "iniciativa" && view ? (
              <InitiativePanel view={view} run={run} />
            ) : panel === "diario" && view ? (
              <JournalPanel view={view} run={run} />
            ) : panel === "notas" && view ? (
              <NotesPanel view={view} snapshot={state.snapshot!} run={run} />
            ) : panel === "npcs" && view && secrets ? (
              <NpcPanel view={view} npcs={secrets.npcs} run={run} />
            ) : panel === "preparar" && view && secrets ? (
              <PreparePanel view={view} creatures={secrets.creatures} run={run} />
            ) : (
              <TablePanel state={state} item={item} run={run} />
            )}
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
      title={disabled ? "A mesa ainda não chegou" : undefined}
      onClick={onClick}
      className={`relative flex w-16 cursor-pointer flex-col items-center gap-1 rounded-control py-2 text-meta hover:bg-surface-hover disabled:cursor-default disabled:opacity-40 disabled:hover:bg-transparent ${active ? "bg-selected text-accent" : "text-ink-dim"}`}
    >
      {icon}
      {label}
      {!!badge && <span className="absolute right-2 top-1 rounded-full bg-primary px-1.5 text-micro text-on-primary">{badge}</span>}
    </button>
  );
}
