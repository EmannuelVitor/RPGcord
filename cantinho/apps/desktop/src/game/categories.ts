import { Backpack, ChartNoAxesColumn, Sparkles, Swords } from "lucide-react";
import type { Category } from "../core/types";

export const CATEGORIES: Record<Category, string> = {
  attributes: "Atributos",
  skills: "Perícias",
  abilities: "Habilidades / Magias",
  inventory: "Inventário / Equipamentos",
};

export const CATEGORY_ICONS = { attributes: ChartNoAxesColumn, skills: Swords, abilities: Sparkles, inventory: Backpack };
