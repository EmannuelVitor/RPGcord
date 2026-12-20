import { ArrowLeft, BookOpen, CloudOff, Crown, Dices, Library, Map as MapIcon, MessageCircle, NotebookPen, ScrollText, Swords, UserRound, Users, PanelRightClose, Music } from "lucide-react";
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
import { BrandMark } from "../ui/BrandMark";
import { networkNote } from "./status";
import { IconButton } from "../ui/Button";
import { MusicPanel } from "../game/MusicPanel";
import { MusicPlayer } from "../game/MusicPlayer";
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
  musica: ["Música", Music],
} as const;

type PanelName = keyof typeof PANELS;

const ALL = ["chat", "ficha", "dados", "iniciativa", "diario", "notas", "musica"] as const;

const GM_ONLY = ["npcs", "preparar"] as const;

const WIDTH = { start: 380, min: 280, max: 560 };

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
  const connection = networkNote(state.net, item.campaign);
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
    return <Tab key={key} icon={<Icon size={21} />} label={label} active={panel === key} onClick={() => toggle(key)} {...extra} />;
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

  // Além do trilho, a área de jogo sempre conserva pelo menos 344 px.
  const [viewport, setViewport] = useState(window.innerWidth);
  useEffect(() => {
    const resize = () => setViewport(window.innerWidth);
    window.addEventListener("resize", resize);
    return () => window.removeEventListener("resize", resize);
  }, []);
  const maxWidth = Math.max(WIDTH.min, Math.min(WIDTH.max, viewport - 424));
  const shownWidth = Math.min(width, maxWidth);
  const resizePanel = (target: number) => setWidth(Math.min(maxWidth, Math.max(WIDTH.min, target)));
  const drag = (event: PointerEvent<HTMLDivElement>) => {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) resizePanel(window.innerWidth - event.clientX);
  };

  return (
    <div className="flex h-screen overflow-hidden">
      <nav aria-label="Ferramentas da mesa" className="table-rail flex w-20 shrink-0 flex-col items-center overflow-y-auto border-r border-line/60 bg-bg-deep pb-3">
        <button type="button" title="Voltar à biblioteca" aria-label="Início" className="group relative grid h-[68px] w-full shrink-0 cursor-pointer place-items-center" onClick={onBack}>
          <span className="group-hover:opacity-0"><BrandMark size={46} /></span>
          <ArrowLeft className="absolute text-accent opacity-0 group-hover:opacity-100" size={23} />
        </button>
        <span aria-hidden className="mb-2 h-px w-10 shrink-0 bg-line/80" />
        {tab("mesa", { badge: requests })}
        {scene && tab("cena")}
        {ALL.map((key) => tab(key, { disabled: !view, badge: key === "chat" ? news : 0 }))}
        {secrets && <>
          <span aria-hidden className="my-2 h-px w-10 shrink-0 bg-line/80" />
          {GM_ONLY.map((key) => tab(key, { disabled: !view }))}
        </>}
      </nav>
      <main className="relative flex min-w-0 flex-1 flex-col">
        <header className="flex h-[68px] shrink-0 items-center gap-3 border-b border-line/65 bg-surface px-4">
          <IconButton label="Voltar à biblioteca" onClick={onBack} className="bg-surface-elevated"><ArrowLeft size={17} /></IconButton>
          <div className="min-w-0 flex-1">
            <h1 className="truncate text-xl" title={view?.name ?? undefined}>{view?.name ?? item.name ?? "Mesa"}</h1>
            {view?.description && <p className="truncate text-body-sm text-ink-dim" title={view.description}>{view.description}</p>}
          </div>
          <button type="button" onClick={() => show("mesa")} title={connection?.text ?? "Ver conexão da mesa"}
            className={`flex cursor-pointer items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium hover:brightness-125 ${connection?.ok ? "bg-ok-soft text-ok" : connection ? "bg-warn-soft text-warn" : "bg-surface-elevated text-ink-dim"}`}>
            <span className="size-1.5 rounded-full bg-current" />
            {connection?.ok ? net?.online ? "Online" : "Rede local" : connection ? "Conexão" : "Local"}
          </button>
          <span className="hidden max-w-[24%] items-center gap-2 border-l border-line pl-3 text-body-sm text-ink-dim min-[1090px]:flex">
            {item.is_gm ? <Crown size={16} className="shrink-0 text-primary" /> : <UserRound size={16} className="shrink-0 text-accent" />}
            <span className="truncate" title={item.is_gm ? "Mestre" : "Jogador"}>{view?.members[view.you]?.name ?? state.name}</span>
          </span>
        </header>
        {view ? (
          <Board view={view} run={run} tool={tool} editing={editing} onEdit={(light) => { setEditing(light); if (light) setTool(MOVE); }} />
        ) : (
          <div className="flex flex-1 flex-col items-center justify-center gap-2 bg-bg-deep p-6 text-center text-ink-faint">
            <CloudOff size={34} />
            Esta mesa ainda não chegou a este PC ou você foi removido pelo mestre.
          </div>
        )}
        {view?.music?.video && <MusicPlayer music={view.music} />}
      </main>
      {panel && (
        <aside style={{ width: shownWidth }} className="relative flex shrink-0 flex-col border-l border-line bg-surface">
          <div
            role="separator"
            aria-label="Alargar o painel"
            aria-orientation="vertical"
            aria-valuemin={WIDTH.min} aria-valuemax={maxWidth} aria-valuenow={shownWidth} tabIndex={0}
            className="absolute inset-y-0 -left-1 z-10 w-2 touch-none cursor-col-resize after:absolute after:inset-y-0 after:left-[3px] after:w-0.5 hover:after:bg-accent focus-visible:after:bg-accent"
            onDoubleClick={() => resizePanel(WIDTH.start)}
            onKeyDown={(e) => {
              if (e.key === "ArrowLeft") resizePanel(shownWidth + 20);
              if (e.key === "ArrowRight") resizePanel(shownWidth - 20);
            }}
            onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
            onPointerMove={drag}
          />
          <header className="flex h-[68px] shrink-0 items-center gap-3 border-b border-line/65 py-2 pl-4 pr-3">
            {PanelIcon && <span className="grid size-9 place-items-center rounded-control bg-selected text-accent"><PanelIcon size={19} /></span>}
            <h2 className="flex-1 text-xl">{PANELS[panel][0]}</h2>
            <IconButton label="Fechar painel" onClick={() => show()}>
              <PanelRightClose size={18} />
            </IconButton>
          </header>
          <div key={panel} className="panel min-h-0 flex-1 overflow-y-auto p-4">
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
            ) : panel === "musica" && view ? (
              <MusicPanel view={view} run={run} />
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
      aria-label={label}
      aria-pressed={active}
      className={`relative my-[2px] flex h-[clamp(42px,7vh,58px)] w-16 shrink-0 cursor-pointer flex-col items-center justify-center gap-1 rounded-card text-meta font-medium hover:bg-surface-hover disabled:cursor-default disabled:opacity-40 disabled:hover:bg-transparent ${active ? "bg-selected text-accent" : "text-ink-dim"}`}
    >
      {active && <span aria-hidden className="absolute -left-2 inset-y-2 w-1 rounded-r-full bg-accent-deep" />}
      {icon}
      {label}
      {!!badge && <span className="absolute right-2 top-1 rounded-full bg-accent px-1.5 text-micro font-semibold text-bg-deep">{badge}</span>}
    </button>
  );
}
