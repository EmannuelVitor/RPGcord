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

export type Character = { id: Id; owner: PlayerId; controllers: PlayerId[]; name: string };

export type TokenKind =
  | { hero: { character: Id } }
  | { monster: { name: string; image: ImageRef | null; sheet?: unknown; revealed?: string[] } };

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
  | { type: "set_scene"; scene: Scene }
  | { type: "save_token"; token: Token }
  | { type: "move_token"; id: Id; x: number; y: number }
  | { type: "lock_token"; id: Id; locked: boolean }
  | { type: "delete_token"; id: Id }
  | { type: "save_asset"; asset: Asset }
  | { type: "delete_asset"; id: Id };

export type View = {
  campaign: CampaignId;
  name: string;
  description: string;
  gm: PlayerId;
  you: PlayerId;
  members: Record<PlayerId, { name: string }>;
  characters: Record<Id, Character>;
  scene: "away" | { here: Scene };
  tokens: Record<Id, Token>;
  assets: Record<Id, Asset>;
};

export type Snapshot = {
  view: View | null;
  /** O que foi feito e o mestre ainda não confirmou. */
  pending: unknown[];
};

export type Status =
  | { state: "connecting" | "waiting" | "offline" | "rejected" | "wrong_master" }
  | { state: "online"; campaign: CampaignId };

export type Waiting = { id: PlayerId; name: string; number: string };

export type NetState =
  | { role: "master"; campaign: CampaignId; code: string; waiting: Waiting[]; connected: PlayerId[] }
  | { role: "player"; campaign: CampaignId | null; status: Status; number: string };

export type AppState = {
  me: PlayerId;
  name: string | null;
  campaigns: CampaignItem[];
  snapshot: Snapshot | null;
  net: NetState | null;
};
