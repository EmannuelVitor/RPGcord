import type { DetailList } from "../core/types";

/** As listas da ficha de criatura; `prefix` é como o núcleo nomeia o que é revelado. */
export const LISTS: { key: DetailList; prefix: string; title: string; one: string }[] = [
  { key: "attributes", prefix: "attribute", title: "Atributos", one: "Novo atributo" },
  { key: "weaknesses", prefix: "weakness", title: "Fraquezas", one: "Nova fraqueza" },
  { key: "abilities", prefix: "ability", title: "Habilidades", one: "Nova habilidade" },
];
