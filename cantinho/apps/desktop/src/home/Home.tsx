import { ArchiveRestore, ArrowRight, CircleHelp, Cloud, CloudDownload, CloudUpload, Crown, Download, FileWarning, Globe, Image as ImageIcon, Info, LayoutGrid, Library, List, LogOut, Monitor, MoonStar, Pencil, Sun, Plus, Search, SearchX, Ticket, Trash2, Users } from "lucide-react";
import { Cover, CoverPicker, coverOf, saveCover } from "./Cover";
import moon from "../../../../convite/lua.svg";
import "./library.css";
import { useEffect, useRef, useState } from "react";
import { isLight, setLight } from "../ui/theme";
import { Tutorial } from "./Tutorial";
import { AccountMenu } from "../account/AccountMenu";
import type { AccountApi } from "../account/api";
import { core, type Run } from "../core/api";
import type { AppState, CampaignItem } from "../core/types";
import { BrandMark } from "../ui/BrandMark";
import { Button, IconButton } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { isRemoved, networkNote } from "../table/status";
import { badge, inCloud } from "./cloud";

const filters = [["all", "Todas", Library], ["gm", "Como mestre", Crown], ["player", "Como jogador", Users]] as const;
type Filter = typeof filters[number][0];
const normalize = (text: string) => text.trim().normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase("pt-BR");

type Asking =
  | { kind: "new" | "join" | "name" | "restore" }
  | { kind: "remove" | "conflict" | "cover"; item: CampaignItem };

type Props = { account: AccountApi; invited?: string; onInvited: () => void; state: AppState; run: Run; onOpen: (item: CampaignItem) => void; onJoin: (code: string) => void };

const title = (item: CampaignItem, net: AppState["net"]) =>
  item.name ?? (item.damaged ? "Arquivo ilegível" : isRemoved(net, item.campaign) ? "Mesa de que você foi removido" : item.online ? "Mesa pela internet" : "Mesa ainda não recebida");

export function Home({ account, invited, onInvited, state, run, onOpen, onJoin }: Props) {
  const [light, setLightState] = useState(isLight);
  const [tutorial, setTutorial] = useState(false);
  const [asking, setAsking] = useState<Asking>();
  const [text, setText] = useState("");
  const [description, setDescription] = useState("");

  const [cover, setCover] = useState(0);
  const ask = (next: Asking, start = "") => {
    setCover(next.kind === "cover" ? coverOf(next.item.campaign) : state.campaigns.length % 4);
    setText(start);
    setDescription("");
    setAsking(next);
  };
  const close = () => setAsking(undefined);

  useEffect(() => {
    if (!invited) return;
    ask({ kind: "join" }, invited);
    onInvited();
  }, [invited, onInvited]);
  const done = async (action: () => Promise<unknown>) => {
    if (await run(action)) close();
  };

  const [busy, setBusy] = useState<string>();
  const cloudAction = async (item: CampaignItem) => {
    if (item.cloud === "conflict") return ask({ kind: "conflict", item });
    setBusy(item.campaign);
    await run(() => (item.cloud === "remote_only" ? core.download(item.campaign) : core.sendToCloud(item.campaign)));
    setBusy(undefined);
  };

  const restore = () =>
    run(async () => {
      if ((await core.pickBackup()) === "exists") ask({ kind: "restore" });
    });

  const [filter, setFilter] = useState<Filter>("all");
  const [query, setQuery] = useState("");
  const [list, setList] = useState(false);
  const search = useRef<HTMLInputElement>(null);
  const matches = (item: CampaignItem, role: Filter) => role === "all" || (role === "gm" ? item.is_gm : !item.is_gm);
  const visible = state.campaigns.filter((item) => matches(item, filter) && normalize(title(item, state.net)).includes(normalize(query)));
  const local = account.account?.state === "unavailable";
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key.toLowerCase() === "k" && !document.querySelector("dialog[open]")) {
        event.preventDefault();
        search.current?.focus();
        search.current?.select();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  const create = async () => {
    const id = await core.createCampaign(text, description);
    saveCover(id, cover);
    setFilter("all");
    setQuery("");
  };

  return (
    <div className="flex h-screen">
      <aside className="flex w-[clamp(194px,19vw,248px)] shrink-0 flex-col gap-8 overflow-y-auto border-r border-line/60 bg-bg-deep px-3 py-5">
        <div className="flex items-center gap-1.5 px-1 font-display text-[clamp(16px,1.5vw,20px)] leading-5 font-semibold tracking-tight">
          <BrandMark size={42} /> Cantinho do RPG
        </div>
        <nav className="flex flex-col gap-1" aria-label="Campanhas">
          <p className="eyebrow mb-2 px-3">Biblioteca</p>
          {filters.map(([key, label, Icon]) => (
            <button key={key} type="button" onClick={() => setFilter(key)} aria-pressed={filter === key} aria-label={label}
              className="flex cursor-pointer items-center gap-2.5 rounded-control px-3 py-2.5 text-left text-ink-dim hover:bg-surface-hover aria-pressed:bg-selected aria-pressed:font-medium aria-pressed:text-accent">
              <Icon size={18} /> {label}
              <span className="ml-auto font-mono text-meta">{state.campaigns.filter((item) => matches(item, key)).length}</span>
            </button>
          ))}
          <div className="mx-3 my-3 h-px bg-line/60" />
          <Button tone="ghost" className="justify-start! gap-2.5!" onClick={() => void restore()}>
            <ArchiveRestore size={18} /> Restaurar cópia
          </Button>
        </nav>
        <div className="mt-auto flex flex-col gap-2 border-t border-line/60 pt-3">
          <button type="button" onClick={() => ask({ kind: "name" }, state.name ?? "")} aria-label="Trocar o meu nome"
            className="flex cursor-pointer items-center gap-2.5 rounded-control px-2 py-2 text-left hover:bg-surface">
            <span className="grid size-9 shrink-0 place-content-center rounded-full border border-accent/30 bg-selected font-display text-base font-semibold text-accent">
              {state.name?.slice(0, 1).toUpperCase()}
            </span>
            <span className="min-w-0 flex-1">
              <span className="block truncate font-medium" title={state.name ?? undefined}>{state.name}</span>
              <span className="block text-xs text-ink-faint">{local ? "Perfil local" : "Nome na mesa"}</span>
            </span>
            <Pencil size={14} className="text-ink-faint" />
          </button>
          <Button tone="ghost" className="justify-start! gap-2.5!" aria-pressed={light} onClick={() => { setLight(!light); setLightState(!light); }}>
            {light ? <MoonStar size={18} /> : <Sun size={18} />} {light ? "Modo escuro" : "Modo claro"}
          </Button>
          <Button tone="ghost" className="justify-start! gap-2.5!" onClick={() => setTutorial(true)}>
            <CircleHelp size={18} /> Como jogar
          </Button>
          <AccountMenu api={account} />
          {tutorial && <Tutorial onClose={() => setTutorial(false)} />}
        </div>
      </aside>
      <main className="library-view min-w-0 flex-1 overflow-y-auto">
        <div className="mx-auto flex max-w-[1560px] flex-col gap-7 p-[clamp(20px,2.65vw,44px)]">
          <header className="shelf-hero flex min-h-[clamp(215px,19vw,292px)] flex-col items-start justify-center gap-6 rounded-window p-[clamp(24px,3.1vw,48px)]">
            <img src={moon} alt="" />
            <div className="min-w-0 max-w-[68%]">
              <p className="mb-2 flex items-center gap-2 text-body-sm font-medium text-accent">
                <MoonStar size={16} className="shrink-0" />
                <span className="truncate" title={state.name ?? undefined}>Olá, {state.name}</span>
              </p>
              <h1 className="text-[clamp(32px,3.55vw,54px)] leading-[1.04] tracking-[-.035em]">Minhas campanhas</h1>
            </div>
            <div className="flex flex-wrap gap-2.5">
              <Button tone="primary" className="h-11 px-4" onClick={() => ask({ kind: "new" })}>
                <Plus size={18} /> Nova campanha
              </Button>
              <Button className="h-11 border border-white/15 bg-[#241c3aeb]! px-4 hover:bg-[#382c56]!" onClick={() => ask({ kind: "join" })}>
                <Ticket size={18} /> Entrar com código
              </Button>
            </div>
          </header>
          {state.campaigns.length ? (
            <section className="flex flex-col gap-4">
              <div className="flex flex-wrap items-center gap-3">
                <h2 className="mr-auto text-[22px]">{filter === "all" ? "Todas as mesas" : filter === "gm" ? "Como mestre" : "Como jogador"}</h2>
                <div className="flex h-10 w-[clamp(210px,22vw,320px)] items-center gap-2 rounded-control border border-line/80 bg-surface px-3 text-ink-faint focus-within:border-accent">
                  <Search size={17} className="shrink-0" />
                  <input type="search" ref={search} value={query} onChange={(e) => setQuery(e.target.value)} aria-label="Buscar campanha" placeholder="Buscar campanha" className="min-w-0 flex-1 text-body-sm text-ink outline-none" />
                  {!query && <kbd className="hidden whitespace-nowrap rounded border border-line px-1.5 py-0.5 font-mono text-micro lg:inline">Ctrl K</kbd>}
                </div>
                <div className="flex rounded-control border border-line/80 bg-surface p-[3px]">
                  <IconButton label="Ver em grade" aria-pressed={!list} className="aria-pressed:bg-selected aria-pressed:text-accent" onClick={() => setList(false)}><LayoutGrid size={17} /></IconButton>
                  <IconButton label="Ver em lista" aria-pressed={list} className="aria-pressed:bg-selected aria-pressed:text-accent" onClick={() => setList(true)}><List size={18} /></IconButton>
                </div>
              </div>
              {visible.length ? (
                <ul className={list ? "campaign-list flex flex-col gap-2" : "campaign-grid grid gap-5"}>
                  {visible.map((item) => {
                    const name = title(item, state.net);
                    const remote = item.cloud === "remote_only";
                    const cloud = item.cloud && badge(item.cloud);
                    const note = networkNote(state.net, item.campaign);
                    const Role = item.damaged ? FileWarning : item.is_gm ? Crown : Users;
                    return (
                      <li key={item.campaign} className={`campaign-card flex min-w-0 overflow-hidden rounded-window border border-line/75 bg-surface hover:border-line-strong ${list ? "items-center gap-4 p-3" : "flex-col"}`}>
                        <Cover index={coverOf(item.campaign)}>
                          {!list && (
                            <span className="absolute top-3 left-3 flex items-center gap-1.5 rounded-full border border-white/10 bg-[#0c091ae6] px-2.5 py-1 text-xs font-medium">
                              <Role size={14} className={item.damaged ? "text-danger" : item.is_gm ? "text-primary" : "text-accent"} />
                              {item.damaged ? "Erro" : item.is_gm ? "Mestre" : "Jogador"}
                            </span>
                          )}
                        </Cover>
                        <div className={`flex min-w-0 flex-1 flex-col gap-1.5 ${list ? "" : "px-4 pt-4"}`}>
                          <h3 className="truncate text-[19px] leading-6" title={name}>{name}</h3>
                          <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-ink-faint">
                            {list && <span className="flex items-center gap-1 text-ink-dim"><Role size={14} /> {item.damaged ? "Erro" : item.is_gm ? "Mestre" : "Jogador"}</span>}
                            {note ? <span className={`flex items-center gap-1.5 ${note.ok ? "text-ok" : "text-danger"}`}><span className="size-1.5 rounded-full bg-current" /> {note.ok ? (state.net?.online ? "Online" : "Na rede local") : note.text}</span>
                              : !cloud && <span className="flex items-center gap-1.5">{item.online ? <Globe size={14} /> : <Monitor size={14} />}{item.online ? "Pela internet" : item.has_code ? "Rede local" : "Neste PC"}</span>}
                            {cloud && <span className={`flex items-center gap-1.5 ${item.cloud === "conflict" ? "text-danger" : ""}`}>{item.cloud === "local" ? <Monitor size={14} /> : <Cloud size={14} />}{cloud.label}</span>}
                          </div>
                        </div>
                        <div className={`flex items-center gap-1 ${list ? "" : "p-3 pt-4 pl-4"}`}>
                          {!remote && !item.damaged && (
                            <Button tone="soft" className={list ? "" : "flex-1"} onClick={() => onOpen(item)}>Abrir <ArrowRight size={15} /></Button>
                          )}
                          {cloud?.action && (remote || item.cloud === "conflict"
                            ? <Button tone="soft" disabled={busy === item.campaign} onClick={() => void cloudAction(item)}>{remote && <CloudDownload size={15} />}{busy === item.campaign ? "Aguarde…" : cloud.action}</Button>
                            : <IconButton label={cloud.action} disabled={busy === item.campaign} onClick={() => void cloudAction(item)}><CloudUpload size={17} /></IconButton>)}
                          {!remote && <>
                            {!item.damaged && <IconButton label="Trocar capa" onClick={() => ask({ kind: "cover", item })}><ImageIcon size={17} /></IconButton>}
                            {item.is_gm && <IconButton label="Salvar cópia" onClick={() => void run(() => core.exportBackup(item.campaign))}><Download size={17} /></IconButton>}
                            <IconButton label={item.is_gm || item.damaged ? "Apagar" : "Sair"} className="hover:text-danger" onClick={() => ask({ kind: "remove", item })}>
                              {item.is_gm || item.damaged ? <Trash2 size={16} /> : <LogOut size={16} />}
                            </IconButton>
                          </>}
                        </div>
                      </li>
                    );
                  })}
                </ul>
              ) : (
                <div className="flex flex-col items-center gap-4 py-16 text-ink-dim">
                  <SearchX size={34} className="text-accent" />
                  <p>Nenhuma campanha encontrada.</p>
                  <Button tone="soft" onClick={() => { setQuery(""); setFilter("all"); }}>Limpar filtros</Button>
                </div>
              )}
              {visible.some((c) => c.is_gm) && <p className="flex items-center gap-2 text-xs text-ink-faint"><Info size={14} /> As cópias de segurança ainda não incluem as imagens da mesa.</p>}
            </section>
          ) : (
            <section className="flex min-h-[min(48vh,445px)] flex-col items-center justify-center gap-3 rounded-window border border-dashed border-line bg-[radial-gradient(ellipse_at_center,#21193680,transparent_70%)] p-6 text-center">
              <div aria-hidden className="shelf-sample"><Cover index={1} /><Cover index={0} /><Cover index={2} /></div>
              <h2 className="text-2xl">Sua primeira mesa</h2>
              <p className="max-w-sm text-ink-dim">Crie uma campanha para mestrar ou use o código de um convite para jogar com seu grupo.</p>
              <Button tone="ghost" className="text-accent!" onClick={() => void restore()}><ArchiveRestore size={16} /> Restaurar uma campanha</Button>
            </section>
          )}
        </div>
      </main>

      {asking?.kind === "cover" && (
        <Dialog title="Trocar capa" confirm="Salvar" onCancel={close} onConfirm={() => { saveCover(asking.item.campaign, cover); close(); }}>
          <CoverPicker value={cover} onChange={setCover} />
        </Dialog>
      )}
      {asking?.kind === "new" && (
        <Dialog title="Nova campanha" confirm="Criar" onCancel={close} onConfirm={() => void done(create)}>
          <Field label="Nome" required placeholder="Nome da campanha" value={text} maxLength={80} autoFocus onChange={(e) => setText(e.target.value)} />
          <Field label="Descrição (opcional)" value={description} maxLength={1000} onChange={(e) => setDescription(e.target.value)} />
          <CoverPicker value={cover} onChange={setCover} />
        </Dialog>
      )}
      {asking?.kind === "join" && (
        <Dialog
          title="Entrar em uma mesa"
          confirm="Entrar"
          onCancel={close}
          onConfirm={() => {
            close();
            onJoin(text);
          }}
        >
          <Field label="Código da mesa" placeholder="Cole o código do mestre" className="font-mono" value={text} autoFocus required spellCheck={false} onChange={(e) => setText(e.target.value)} />
          <p className="text-body-sm text-ink-dim">Use o convite do mestre para jogar pela internet ou pela rede local.</p>
        </Dialog>
      )}
      {asking?.kind === "name" && (
        <Dialog title="Seu nome" confirm="Salvar" onCancel={close} onConfirm={() => void done(() => core.setName(text))}>
          <Field label="Nome" value={text} maxLength={80} autoFocus onChange={(e) => setText(e.target.value)} />
          <p className="text-ink-faint">Mesas em que você já está continuam com o nome antigo.</p>
        </Dialog>
      )}
      {asking?.kind === "restore" && (
        <Dialog title="Substituir a campanha?" confirm="Substituir" tone="danger" onCancel={close} onConfirm={() => void done(core.confirmRestore)}>
          <p>Essa campanha já existe neste PC. O que há nela será trocado pelo conteúdo da cópia.</p>
        </Dialog>
      )}
      {asking?.kind === "conflict" && (
        <Conflict item={asking.item} name={title(asking.item, state.net)} onCancel={close} onConfirm={(keep) => void done(() => core.resolve(asking.item.campaign, keep))} />
      )}
      {asking?.kind === "remove" && (
        <Removal item={asking.item} name={title(asking.item, state.net)} onCancel={close} onConfirm={(action) => void done(action)} />
      )}
    </div>
  );
}

function Choice<T extends string>({ options, value, onChange }: { options: [T, string][]; value: T; onChange: (value: T) => void }) {
  return (
    <fieldset className="flex flex-col gap-2">
      {options.map(([option, label]) => (
        <label key={option} className="flex cursor-pointer items-center gap-2 rounded-control border border-line p-3 has-checked:bg-selected has-checked:text-accent">
          <input type="radio" checked={value === option} onChange={() => onChange(option)} className="accent-(--color-accent)" />
          {label}
        </label>
      ))}
    </fieldset>
  );
}

function Conflict({ item, name, onCancel, onConfirm }: { item: CampaignItem; name: string; onCancel: () => void; onConfirm: (keep: "mine" | "cloud") => void }) {
  const [keep, setKeep] = useState<"mine" | "cloud">("mine");
  return (
    <Dialog title={`“${name}” mudou em dois aparelhos`} confirm="Manter esta" onCancel={onCancel} onConfirm={() => onConfirm(keep)} key={item.campaign}>
      <p>Escolha qual versão continua. A outra fica na lista como “(cópia)”.</p>
      <Choice value={keep} onChange={setKeep} options={[["mine", "A deste PC"], ["cloud", "A da nuvem"]]} />
    </Dialog>
  );
}

function Removal({ item, name, onCancel, onConfirm }: { item: CampaignItem; name: string; onCancel: () => void; onConfirm: (action: () => Promise<unknown>) => void }) {
  const owner = item.is_gm || item.damaged;
  const [where, setWhere] = useState<"here" | "everywhere">("here");
  const remove = where === "everywhere" ? core.deleteEverywhere : owner ? core.remove : core.leave;
  return (
    <Dialog
      title={`${owner ? "Apagar" : "Sair de"} “${name}”?`}
      confirm={owner ? "Apagar" : "Sair"}
      tone="danger"
      onCancel={onCancel}
      onConfirm={() => onConfirm(() => remove(item.campaign))}
    >
      {inCloud(item.cloud) ? (
        <>
          <Choice value={where} onChange={setWhere} options={[["here", "Só deste PC"], ["everywhere", "Deste PC e da nuvem"]]} />
          <p className="text-ink-faint">{where === "here" ? "Ela continua na sua conta e dá para baixar de novo." : "A campanha some deste PC e da sua conta. Não dá para desfazer."}</p>
        </>
      ) : (
        <p>
          {owner
            ? "A campanha é apagada deste PC e não dá para desfazer."
            : "A mesa é apagada deste PC. O mestre só é avisado se você estiver conectado a ela agora."}
        </p>
      )}
    </Dialog>
  );
}
