import "@fontsource-variable/bricolage-grotesque";
import "@fontsource-variable/inter";
import "@fontsource-variable/jetbrains-mono";
import { StrictMode } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import "./theme.css";
import { loadTheme } from "./ui/theme";
import { flush } from "./ui/saving";

loadTheme();
createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);

// os campos gravam ao perder o foco: antes de fechar, tira o foco e espera a gravação
void getCurrentWindow().onCloseRequested(async () => {
  (document.activeElement as HTMLElement | null)?.blur();
  await flush();
});
