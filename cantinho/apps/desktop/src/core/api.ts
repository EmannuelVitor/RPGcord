// A única ponte com o Rust.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import type { AppState, Blocked, CampaignId, Catalog, Command, FieldValue, Id, ImageRef, Initiative, PlayerId, Scene, Snapshot, Token, View, Creature, Note, Npc } from "./types";

export type Restore = "restored" | "exists" | "cancelled";

export const core = {
  state: (selected: CampaignId | null) => invoke<AppState>("state", { selected }),
  setName: (name: string) => invoke("set_name", { name }),
  createCampaign: (name: string, description: string) => invoke<CampaignId>("create_campaign", { name, description }),
  execute: (campaign: CampaignId, command: Command) => invoke("execute", { campaign, command }),
  addImage: (bytes: Uint8Array, width: number, height: number) =>
    invoke<ImageRef>("add_image", bytes, { headers: { width: String(width), height: String(height) } }),
  image: (hash: string) => invoke<ArrayBuffer>("image", { hash }),
  remove: (campaign: CampaignId) => invoke("delete", { campaign }),
  leave: (campaign: CampaignId) => invoke("leave", { campaign }),
  openNetwork: (campaign: CampaignId) => invoke("open_network", { campaign }),
  forgetPort: (campaign: CampaignId) => invoke("forget_port", { campaign }),
  join: (code: string) => invoke("join", { code }),
  reconnect: (campaign: CampaignId) => invoke("reconnect", { campaign }),
  disconnect: () => invoke("disconnect"),
  accept: (id: PlayerId) => invoke("accept", { id }),
  reject: (id: PlayerId) => invoke("reject", { id }),
  saveNote: (campaign: CampaignId, note: Note) => invoke("save_note", { campaign, note }),
  catalog: () => invoke<Catalog>("catalog"),
  exportTemplate: (campaign: CampaignId) => invoke("export_template", { campaign }),
  exportBackup: (campaign: CampaignId) => invoke("export_backup", { campaign }),
  pickBackup: () => invoke<Restore>("pick_backup"),
  confirmRestore: () => invoke("confirm_restore"),
  sendToCloud: (campaign: CampaignId) => invoke("send_to_cloud", { campaign }),
  download: (campaign: CampaignId) => invoke("download", { campaign }),
  resolve: (campaign: CampaignId, keep: "mine" | "cloud") => invoke("resolve", { campaign, keep }),
  deleteEverywhere: (campaign: CampaignId) => invoke("delete_everywhere", { campaign }),
  openOnline: (campaign: CampaignId) => invoke("open_online", { campaign }),
  invite: (campaign: CampaignId, fresh: boolean) => invoke<string>("invite", { campaign, fresh }),
  joinOnline: (code: string) => invoke("join_online", { code }),
  reconnectOnline: (campaign: CampaignId) => invoke("reconnect_online", { campaign }),
  removeMember: (campaign: CampaignId, player: PlayerId, block: boolean) => invoke("remove_member", { campaign, player, block }),
  blocked: (campaign: CampaignId) => invoke<Blocked[]>("blocked", { campaign }),
  unblock: (campaign: CampaignId, id: string) => invoke("unblock", { campaign, id }),
};

/** O que mudar na cena; as listas se calculam a partir da cena como ela está agora. */
export type SceneChange = Partial<Scene> | ((now: Scene) => Partial<Scene>);

let writing: Promise<unknown> = Promise.resolve();

/** Uma gravação por vez, calculada sobre o que estiver gravado na hora. */
function queued(campaign: CampaignId, write: (now: Snapshot) => Promise<unknown>) {
  const next = writing
    .catch(() => {})
    .then(async () => {
      const now = (await core.state(campaign)).snapshot;
      if (!now) throw "not_found";
      return write(now);
    });
  writing = next;
  return next;
}

/** Para o que o núcleo recebe inteiro. */
const rewrite = (campaign: CampaignId, command: (view: View) => Command) =>
  queued(campaign, async ({ view }) => {
    if (!view) throw "not_found";
    return core.execute(campaign, command(view));
  });

const found = <T>(value: T | undefined) => {
  if (value === undefined) throw "not_found";
  return value;
};

export const setScene = (campaign: CampaignId, change: SceneChange) =>
  rewrite(campaign, (view) => {
    if (view.scene === "away") throw "forbidden";
    const now = view.scene.here;
    return { type: "set_scene", scene: { ...now, ...(typeof change === "function" ? change(now) : change) } };
  });

export const editToken = (campaign: CampaignId, id: Id, change: (now: Token) => Token) =>
  rewrite(campaign, (view) => ({ type: "save_token", token: change(found(view.tokens[id])) }));

export const editNote = (campaign: CampaignId, change: (now: Note) => Note) =>
  queued(campaign, ({ note }) => core.saveNote(campaign, change(note)));

export const editCreature = (campaign: CampaignId, id: Id, change: (now: Creature) => Creature) =>
  queued(campaign, ({ secrets }) => core.execute(campaign, { type: "save_creature", creature: change(found(secrets?.creatures[id])) }));

export const editNpc = (campaign: CampaignId, id: Id, change: (now: Npc) => Npc) =>
  queued(campaign, ({ secrets }) => core.execute(campaign, { type: "save_npc", npc: change(found(secrets?.npcs[id])) }));

/** Comando que depende da criatura como está gravada agora, e não como a tela a desenhou. */
export const withCreature = (campaign: CampaignId, id: Id, command: (now: Creature) => Command) =>
  queued(campaign, ({ secrets }) => core.execute(campaign, command(found(secrets?.creatures[id]))));

/** Para o que não lê a visão, mas não pode passar na frente de uma edição que ainda vai ser gravada. */
export const enqueue = (campaign: CampaignId, command: Command) => queued(campaign, () => core.execute(campaign, command));

// as exclusões entram na mesma fila, para uma edição atrasada não recriar o que foi apagado
export const deleteCreature = (campaign: CampaignId, id: Id) => queued(campaign, () => core.execute(campaign, { type: "delete_creature", id }));

export const deleteNpc = (campaign: CampaignId, id: Id) => queued(campaign, () => core.execute(campaign, { type: "delete_npc", id }));

/** Manda só o campo mudado, para não desfazer o que mudou nos outros. */
export const editSheet = (campaign: CampaignId, id: Id, field: string, change: (now: FieldValue) => FieldValue) =>
  rewrite(campaign, (view) => {
    const character = view.characters[id];
    if (!character) throw "not_found";
    return { type: "update_character", id, name: null, fields: { [field]: change(character.fields[field]) } };
  });

export const setInitiative = (campaign: CampaignId, change: (now: Initiative) => Initiative) =>
  rewrite(campaign, (view) => ({ type: "set_initiative", initiative: change(view.initiative) }));

export const newId = () => Array.from(crypto.getRandomValues(new Uint8Array(16)), (b) => b.toString(16).padStart(2, "0")).join("");

export type Run = (action: () => Promise<unknown>) => Promise<boolean>;

/** O estado inteiro, refeito depois de cada ação e quando a rede avisa. */
export function useApp(selected: CampaignId | null) {
  const [state, setState] = useState<AppState>();
  const [error, setError] = useState<string>();
  const asked = useRef(0);

  const refresh = useCallback(async () => {
    const turn = ++asked.current;
    try {
      const next = await core.state(selected);
      // uma resposta atrasada não volta a tela no tempo
      if (turn === asked.current) setState(next);
    } catch (code) {
      setError(String(code));
    }
  }, [selected]);

  useEffect(() => {
    void refresh();
    const stop = listen("changed", () => void refresh());
    // o que mudou antes de a escuta começar
    void stop.then(refresh);
    return () => void stop.then((unlisten) => unlisten());
  }, [refresh]);

  const run: Run = useCallback(
    async (action) => {
      setError(undefined);
      try {
        await action();
        return true;
      } catch (code) {
        setError(String(code));
        return false;
      } finally {
        await refresh();
      }
    },
    [refresh],
  );

  return { state, error, run, clearError: () => setError(undefined) };
}
