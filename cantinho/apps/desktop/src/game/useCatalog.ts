import { useEffect, useState } from "react";
import { core, type Run } from "../core/api";
import type { Catalog } from "../core/types";

let known: Catalog | undefined;

/** Os dados e os modelos prontos, pedidos ao Rust uma vez. */
export function useCatalog(run: Run) {
  const [catalog, setCatalog] = useState(known);
  useEffect(() => {
    if (!known) void run(async () => setCatalog((known = await core.catalog())));
  }, [run]);
  return catalog;
}
