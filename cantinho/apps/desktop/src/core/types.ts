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

export type View = {
  campaign: CampaignId;
  name: string;
  description: string;
  gm: PlayerId;
  you: PlayerId;
  members: Record<PlayerId, { name: string }>;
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
