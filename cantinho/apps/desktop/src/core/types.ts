import type { CloudState } from "../home/cloud";
// O que o Rust manda para a tela. Espelha `cantinho-app`; as regras ficam lá.

export type PlayerId = string;
export type CampaignId = string;

export type CampaignItem = {
  campaign: CampaignId;
  name: string | null;
  gm: PlayerId | null;
  is_gm: boolean;
  damaged: boolean;
  has_code: boolean;
  online: boolean;
  /** `null` sem conta, e nas mesas em que sou jogador. */
  cloud: CloudState | null;
};

export type Id = string;

export type ImageRef = { hash: string; width: number; height: number };

export type Area = { x: number; y: number; radius: number };

export type Light = {
  id: Id;
  name: string;
  x: number;
  y: number;
  bright: number;
  dim: number;
  intensity: number;
  color: string;
  enabled: boolean;
};

export type Fit = "contain" | "cover" | "stretch";

export type Scene = {
  name: string;
  image: ImageRef | null;
  grid: boolean;
  grid_size: number;
  fit: Fit;
  fog: boolean;
  vision: "shared" | "individual";
  vision_radius: number;
  ambient_light: number;
  bounds: { enabled: boolean; left: number; top: number; right: number; bottom: number };
  revealed: Area[];
  lights: Light[];
  excluded: PlayerId[];
};

export type FieldValue = boolean | number | string | { current: number; max: number };

export type Character = { id: Id; owner: PlayerId; controllers: PlayerId[]; name: string; fields: Record<string, FieldValue>; image?: ImageRef | null };

export type Category = "attributes" | "skills" | "abilities" | "inventory";
export type FieldType = "text" | "number" | "status" | "checkbox" | "counter" | "richtext";

export type SheetField = {
  id: string;
  category: Category;
  type: FieldType;
  label: string;
  placeholder?: string;
  formula?: string;
  defaultValue?: FieldValue;
  defaultMax?: number;
  min?: number;
  max?: number;
};

export type Template = { name: string; version: number; systemId: string; systemName: string; fields: SheetField[] };

export type RollMode = "sum" | "highest" | "lowest";

export type RollSpec = { sides: number; quantity: number; modifier: number; mode: RollMode };

export type Roll = {
  id: Id;
  player: PlayerId;
  player_name: string;
  spec: RollSpec;
  outcome: { results: number[]; value: number; total: number };
  created_at: number;
};

export type Message = { id: Id; from: PlayerId; from_name: string; to: PlayerId | null; text: string; image: ImageRef | null; spoiler?: boolean; created_at: number };

export type Initiative = {
  entries: { id: Id; token: Id | null; name: string; value: number }[];
  active: Id | null;
  round: number;
  running: boolean;
};

export type Catalog = { dice: number[]; presets: { id: string; name: string; description: string }[] };

export type Detail = { id: string; label: string; value: string };

export type DetailList = "attributes" | "weaknesses" | "abilities";

export type MonsterSheet = { level: number; hp: number; maxHp: number } & Record<DetailList, Detail[]>;

export type Creature = { id: Id; name: string; initials: string; color: string; image: ImageRef | null; sheet: MonsterSheet };

export type Npc = {
  id: Id;
  name: string;
  role: string;
  location: string;
  description: string;
  appearance: string;
  personality: string;
  goals: string;
  notes: string;
  tags: string[];
};

export type Note = { content: string; with_gm: boolean; with: PlayerId[] };

export type TokenKind =
  | { hero: { character: Id } }
  | { monster: { name: string; image: ImageRef | null; sheet?: MonsterSheet; revealed?: string[] } };

export type Token = {
  id: Id;
  x: number;
  y: number;
  color: string;
  hidden: boolean;
  locked_by: PlayerId | null;
  vision: number | null;
  kind: TokenKind;
};

export type AssetKind = "scenery" | "loot" | "trap" | "other";

export type Asset = {
  id: Id;
  name: string;
  image: ImageRef | null;
  kind: AssetKind;
  x: number;
  y: number;
  width: number;
  rotation: number;
  layer: number;
  hidden: boolean;
  fog_affected: boolean;
  locked: boolean;
};

/** Os comandos do núcleo que a tela já usa. */
export type Command =
  | { type: "rename_campaign"; name: string; description: string }
  | { type: "remove_member"; player: PlayerId }
  | { type: "create_character"; id: Id; owner: PlayerId | null; name: string; fields: Record<string, never> }
  | { type: "update_character"; id: Id; name: string | null; fields: Record<string, FieldValue> }
  | { type: "delete_character"; id: Id }
  | { type: "link_character"; player: PlayerId; character: Id | null }
  | { type: "set_template"; template: unknown }
  | { type: "apply_preset"; preset: string }
  | { type: "roll"; spec: RollSpec }
  | { type: "delete_roll"; id: Id }
  | { type: "set_chat_color"; color: number }
  | { type: "say"; text: string; to: PlayerId | null; image: ImageRef | null; spoiler?: boolean }
  | { type: "set_portrait"; id: Id; image: ImageRef | null }
  | { type: "set_music"; video: string; playing: boolean }
  | { type: "set_initiative"; initiative: Initiative }
  | { type: "advance_initiative"; forward: boolean }
  | { type: "roll_initiative" }
  | { type: "set_scene"; scene: Scene }
  | { type: "save_token"; token: Token }
  | { type: "move_token"; id: Id; x: number; y: number }
  | { type: "lock_token"; id: Id; locked: boolean }
  | { type: "delete_token"; id: Id }
  | { type: "save_asset"; asset: Asset }
  | { type: "delete_asset"; id: Id }
  | { type: "set_journal"; content: string }
  | { type: "save_creature"; creature: Pick<Creature, "id" | "name"> & Partial<Creature> }
  | { type: "delete_creature"; id: Id }
  | { type: "save_npc"; npc: Pick<Npc, "id" | "name"> & Partial<Npc> }
  | { type: "delete_npc"; id: Id };

export type View = {
  campaign: CampaignId;
  name: string;
  description: string;
  gm: PlayerId;
  you: PlayerId;
  members: Record<PlayerId, { name: string; character: Id | null; chat_color?: number | null }>;
  template: Template;
  rolls: Roll[];
  /** As mensagens que posso ler. */
  chat: Message[];
  initiative: Initiative;
  characters: Record<Id, Character>;
  music?: { video: string; playing: boolean; position: number; since: number };
  scene: "away" | { here: Scene };
  tokens: Record<Id, Token>;
  assets: Record<Id, Asset>;
  journal: string;
  /** Notas de outras pessoas compartilhadas comigo. */
  notes: Record<PlayerId, string>;
};

export type Snapshot = {
  view: View | null;
  /** O que foi feito e o mestre ainda não confirmou. */
  pending: { command: Command | { type: "publish_note" } }[];
  /** A minha nota, compartilhada ou não. */
  note: Note;
  /** Bestiário e NPCs: só no PC do mestre. */
  secrets: { creatures: Record<Id, Creature>; npcs: Record<Id, Npc> } | null;
};

export type Status =
  | { state: "connecting" | "waiting" | "offline" | "rejected" | "wrong_master" | "elsewhere" }
  | { state: "online"; campaign: CampaignId };

export type Waiting = { id: PlayerId; name: string; number: string };

export type NetState =
  | { role: "master"; online: boolean; campaign: CampaignId; code: string; local_only: boolean; waiting: Waiting[]; connected: PlayerId[] }
  | { role: "player"; campaign: CampaignId | null; status: Status; online: boolean; number: string };

export type AppState = {
  me: PlayerId;
  name: string | null;
  campaigns: CampaignItem[];
  snapshot: Snapshot | null;
  net: NetState | null;
};

export type Blocked = { account: string; name: string };
