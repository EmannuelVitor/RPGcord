/** Claro ou escuro, guardado neste PC. O padrão é a noite. */
export const isLight = () => document.documentElement.dataset.theme === "light";

export function setLight(light: boolean) {
  document.documentElement.dataset.theme = light ? "light" : "dark";
  localStorage.setItem("tema", light ? "light" : "dark");
}

export const loadTheme = () => setLight(localStorage.getItem("tema") === "light");
