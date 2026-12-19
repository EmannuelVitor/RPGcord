import { ArrowLeft, BookOpen, CloudOff, Dices, Library, Map as MapIcon, MessageCircle, NotebookPen, ScrollText, Swords, UserRound, Users, X } from "lucide-react";
import { type PointerEvent, type ReactNode, useEffect, useState } from "react";
import type { Run } from "../core/api";
import { latest, tabs, unread } from "../game/chat";
import { ChatPanel } from "../game/ChatPanel";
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
import { IconButton } from "../ui/Button";
import { netOf } from "./NetworkSection";
import { TablePanel } from "./TablePanel";

type Props = { state: AppState; item: CampaignItem; run: Run; onBack: () => void };

const PANELS = {
  mesa: ["Mesa", Users],
  chat: ["Chat", MessageCircle],
  cena: ["Cena", MapIcon],
  ficha: ["Ficha", ScrollText],
  dados: ["Dados", Dices],
  iniciativa: ["Iniciativa", Swords],
  diario: ["Diário", BookOpen],
  notas: ["Notas", NotebookPen],
  npcs: ["NPCs", UserRound],
  preparar: ["Preparar", Library],
} as const;

type PanelName = keyof typeof PANELS;

const ALL = ["chat", "ficha", "dados", "iniciativa", "diario", "notas"] as const;

const GM_ONLY = ["npcs", "preparar"] as const;

const WIDTH = { start: 340, min: 280, max: 560 };

export function Table({ state, item, run, onBack }: Props) {
  const [panel, setPanel] = useState<PanelName | undefined>("mesa");
  const [tool, setTool] = useState(MOVE);
  const [editing, setEditing] = useState<Light>();
  const [width, setWidth] = useState(WIDTH.start);
  const view = state.snapshot?.view;
  const secrets = state.snapshot?.secrets;
  const pending = state.snapshot?.pending ?? [];
  const scene = view && isGm(view) ? sceneOf(view) : undefined;
  const net = netOf(state.net, item);
  const requests = net?.role === "master" ? net.waiting.length : 0;
  // a conversa aberta, e a última mensagem vista de cada uma
  const [chosen, setTalk] = useState("");
  const talk = view?.members[chosen] ? chosen : "";
  const [seen, setSeen] = useState<Record<string, string>>();
  const last = view?.chat.at(-1)?.id;
  useEffect(() => {
    if (!view) return;
    const newest = latest(view);
    // o que já estava lá ao abrir a mesa conta como visto
    setSeen((now) => (!now ? newest : panel === "chat" && newest[talk] ? { ...now, [talk]: newest[talk] } : now));
  }, [!view, last, panel, talk]);
  const news = view && seen && panel !== "chat" ? tabs(view).reduce((sum, [who]) => sum + unread(view, seen, who), 0) : 0;

  /** Trocar de painel larga o pincel e a luz em edição. */
  const show = (next?: PanelName) => {
    setPanel(next);
    setTool(MOVE);
    setEditing(undefined);
  };
  const toggle = (next: PanelName) => show(panel === next ? undefined : next);
  const tab = (key: PanelName, extra?: Partial<TabProps>) => {
    const [label, Icon] = PANELS[key];
    return <Tab key={key} icon={<Icon size={20} />} label={label} active={panel === key} onClick={() => toggle(key)} {...extra} />;
  };
  const PanelIcon = panel && PANELS[panel][1];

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
      <nav className="flex w-20 shrink-0 flex-col items-center gap-1 overflow-y-auto border-r border-line bg-surface py-3">
        <Tab icon={<ArrowLeft size={20} />} label="Início" onClick={onBack} />
        <span aria-hidden className="my-1 h-px w-10 bg-line" />
        {tab("mesa", { badge: requests })}
        {scene && tab("cena")}
        {[...ALL, ...(secrets ? GM_ONLY : [])].map((key) => tab(key, { disabled: !view, badge: key === "chat" ? news : 0 }))}
      </nav>
      <main className="flex min-w-0 flex-1 flex-col">
        <header className="flex min-h-16 flex-col justify-center border-b border-line px-5 py-2">
          <h1 className="truncate text-lg">{view?.name ?? item.name ?? "Mesa"}</h1>
          {view?.description && <p className="truncate text-body-sm text-ink-dim">{view.description}</p>}
        </header>
        {view ? (
          <Board view={view} run={run} tool={tool} editing={editing} onEdit={(light) => { setEditing(light); if (light) setTool(MOVE); }} />
        ) : (
          <div className="flex flex-1 flex-col items-center justify-center gap-2 bg-bg-deep p-6 text-center text-ink-faint">
            <CloudOff size={34} />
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
          <header className="flex min-h-16 items-center gap-2 border-b border-line py-2 pl-4 pr-3">
            {PanelIcon && <PanelIcon size={18} className="text-accent" />}
            <h2 className="flex-1 text-lg">{PANELS[panel][0]}</h2>
            <IconButton label="Fechar painel" onClick={() => show()}>
              <X size={18} />
            </IconButton>
          </header>
          <div className="panel flex-1 overflow-y-auto p-4">
            {panel === "cena" && view && scene ? (
              <ScenePanel view={view} scene={scene} run={run} tool={tool} onTool={setTool} onEditLight={setEditing} />
            ) : panel === "chat" && view ? (
              <ChatPanel view={view} pending={pending} run={run} talk={talk} onTalk={setTalk} seen={seen ?? {}} />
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
      aria-pressed={active}
      className={`relative flex w-16 cursor-pointer flex-col items-center gap-1 rounded-control py-2 text-meta font-medium hover:bg-surface-hover hover:text-ink disabled:cursor-default disabled:opacity-40 disabled:hover:bg-transparent ${active ? "bg-selected text-accent" : "text-ink-dim"}`}
    >
      {active && <span aria-hidden className="absolute -left-2 inset-y-2 w-1 rounded-r-full bg-accent-deep" />}
      {icon}
      {label}
      {!!badge && <span className="absolute right-2 top-1 rounded-full bg-accent px-1.5 text-micro font-semibold text-bg-deep">{badge}</span>}
    </button>
  );
}
