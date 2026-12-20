import { Box, Gem, Trees, TriangleAlert } from "lucide-react";
import type { AssetKind } from "../core/types";

const icons = { scenery: Trees, loot: Gem, trap: TriangleAlert, other: Box };
const colors = { scenery: "text-accent", loot: "text-primary", trap: "text-danger", other: "text-ink-dim" };

export function AssetIcon({ kind, size = 17 }: { kind: AssetKind; size?: number }) {
  const Icon = icons[kind];
  return <Icon aria-hidden size={size} className={`shrink-0 ${colors[kind]}`} />;
}
