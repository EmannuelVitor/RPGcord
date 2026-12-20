// Outra entrada do Vite, só para as capturas. O executável carrega diretamente src/main.tsx.
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { picture, table } from "./mesa";

const scene = new URLSearchParams(location.search).get("cena") ?? "chat";
const appCode = "F8M2RX7W4K6A";
const tableCode = "QT7D2V4K8NR6";
const panels: Record<string, string> = {
  cena: "Cena", ficha: "Ficha", dados: "Dados", iniciativa: "Iniciativa", diario: "Diário", notas: "Notas",
  npcs: "NPCs", npc: "NPCs", preparar: "Preparar", criatura: "Preparar", modelo: "Preparar",
};
const state = table(!["chat", "sussurro", "cores", "jogador", "ficha", "notas", "aguardar"].includes(scene));
const view = state.snapshot!.view!;

if (["inicio", "lista", "criar", "entrar", "convite"].includes(scene)) {
  const first = state.campaigns[0];
  state.campaigns.push(
    { ...first, campaign: "mata", name: "Bosque dos Ecos", is_gm: false, gm: "ivo", cloud: null },
    { ...first, campaign: "cinzas", name: "A Coroa de Cinzas", online: false, cloud: "local" },
    { ...first, campaign: "aurora", name: "Além do Mar do Norte", online: false, is_gm: false, gm: "nara", has_code: true, cloud: null },
  );
  state.campaigns.forEach(({ campaign }, index) => localStorage.setItem("cantinho:capa:" + campaign, String(index)));
}
if (scene === "nome") state.name = null;
if (scene === "vazio") state.campaigns = [];
if (["convite", "entrar", "aguardar", "semmapa", "vazio", "nome"].includes(scene)) state.net = null;
if (scene === "semmapa" && view.scene !== "away") {
  view.scene.here.image = null;
  view.scene.here.lights = [];
  view.tokens = {};
  view.initiative = { entries: [], active: null, round: 1, running: false };
}
mockWindows("main");
mockIPC((cmd, args) => {
  const data = args as Record<string, unknown>;
  switch (cmd) {
    case "account_state":
      if (scene === "navegador") return { state: "waiting" };
      if (["vazio", "nome"].includes(scene)) return { state: "unavailable" };
      return scene === "login" ? { state: "signed_out" } : {
        state: "signed_in",
        profile: { id: state.me, name: state.name, avatar_url: null },
        access: { allowed: scene !== "acesso", admin: scene === "convite", can_invite: scene === "convite" },
      };
    case "state":
      return { ...state, snapshot: data.selected ? state.snapshot : null };
    case "take_link":
      return scene === "entrar" ? `app.cantinho://entrar#${tableCode}` : null;
    case "people":
      return Object.entries(view.members).map(([account, { name }]) => ({ account, name, admin: account === state.me, can_invite: account !== "ivo" }));
    case "new_app_invite": return appCode;
    case "invite": return tableCode;
    case "join":
      state.net = { role: "player", campaign: null, number: "204 681", online: false, status: { state: "waiting" } };
      return;
    case "catalog": return { dice: [4, 6, 8, 10, 12, 20, 100], presets: [
      { id: "aventura", name: "Aventura", description: "Atributos, perícias, habilidades e inventário" },
    ] };
    case "blocked": return [];
    case "image": return picture(String(data.hash));
    case "execute": {
      const command = data.command as { type: string; color: number };
      if (command.type === "set_chat_color") {
        view.members[view.you] = { ...view.members[view.you], chat_color: command.color };
        return;
      }
    }
  }
  throw new Error(`Comando fora da demonstração: ${cmd}`);
}, { shouldMockEvents: true });

const paint = () => new Promise<void>((resolve) => requestAnimationFrame(() => resolve()));

async function waitFor<T extends Element>(selector: string, match?: (node: T) => boolean) {
  const limit = performance.now() + 12000;
  do {
    await paint();
    const node = Array.from(document.querySelectorAll<T>(selector)).find((element) => !match || match(element));
    if (node) return node;
  } while (performance.now() < limit);
  throw new Error(`A tela "${scene}" não encontrou ${selector}`);
}

const click = async (name: string) =>
  (await waitFor<HTMLButtonElement>("button:enabled", (button) =>
    (button.getAttribute("aria-label") ?? button.textContent)?.trim() === name)).click();

async function openScene() {
  await import("../src/main");
  if (panels[scene]) {
    await click("Abrir");
    await waitFor("img[alt='Mapa da cena']");
    await click(panels[scene]);
    await waitFor("aside h2", (h) => h.textContent === panels[scene]);
    if (scene === "npc" || scene === "criatura") {
      const title = scene === "npc" ? "Alba Vento" : "Arraia de névoa";
      (await waitFor<HTMLButtonElement>(`button[title='${title}']`)).click();
    }
    if (scene === "modelo") await click("Editar modelo");
    await paint();
    await paint();
    return;
  }
  switch (scene) {
    case "inicio": await waitFor(".campaign-grid .cover"); return;
    case "lista": await click("Ver em lista"); await waitFor(".campaign-list"); return;
    case "vazio": await waitFor(".shelf-hero"); return;
    case "nome": await waitFor("form input"); return;
    case "navegador": await waitFor("main form"); return;
    case "criar": await click("Nova campanha"); await waitFor("dialog[open]"); return;
    case "semmapa": await click("Abrir"); await waitFor("aside h2"); return;
    case "aguardar": {
      await click("Entrar com código");
      const code = await waitFor<HTMLInputElement>("dialog[open] input");
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(code, "ABCDEFGHIJKLM0123456789XYZ");
      code.dispatchEvent(new Event("input", { bubbles: true }));
      await click("Entrar");
      await waitFor("main h1", (h) => h.textContent?.includes("Aguardando") ?? false);
      return;
    }
    case "login":
      await waitFor("button", (b) => b.textContent?.includes("Google") ?? false);
      return;
    case "acesso": {
      const code = await waitFor<HTMLInputElement>("form input");
      // Digitação pelo evento que a tela usa, para também testar o botão de confirmação.
      const grouped = appCode.match(/.{4}/g)!.join("-");
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(code, grouped);
      code.dispatchEvent(new Event("input", { bubbles: true }));
      await waitFor("form button[type=submit]:enabled");
      return;
    }
    case "convite":
      await click("Minha conta");
      await click("Gerar convite");
      await waitFor<HTMLInputElement>("dialog input", (input) => input.value.replace(/[ -]/g, "") === appCode);
      return;
    case "entrar":
      await waitFor<HTMLInputElement>("dialog[open] input", (input) => input.value.replace(/[ -]/g, "") === tableCode);
      return;
    case "mesa":
    case "jogador":
    case "chat":
    case "sussurro":
    case "cores":
      await click("Abrir");
      await waitFor("img[alt='Mapa da cena']");
      break;
    default:
      throw new Error(`Cena desconhecida: ${scene}`);
  }
  if (scene === "jogador") return;
  if (scene === "mesa") {
    await click("Convidar");
    await waitFor<HTMLInputElement>("aside input", (input) => input.value.replace(/[ -]/g, "") === tableCode);
    return;
  }
  await click("Chat");
  if (scene === "sussurro") {
    await click("Mestre");
    await waitFor("article", (bubble) => bubble.textContent?.includes("lombada") ?? false);
    return;
  }
  await waitFor("article img");
  if (scene === "cores") {
    await click("Minha cor no chat");
    await waitFor("dialog[open]");
  }
}

async function ready() {
  await openScene();
  const covers = Array.from(document.querySelectorAll(".cover"), (element) => {
    const css = getComputedStyle(element, "::before").backgroundImage;
    const url = css.match(/^url\(["']?([^"']+?\.svg)["']?\)$/)?.[1];
    if (!url) throw new Error("Capa vetorial ausente: " + css);
    const cover = new Image();
    cover.src = url;
    return cover.decode();
  });
  await Promise.all([...covers, document.fonts.ready, ...Array.from(document.images, (image) => image.decode())]);
  await paint();
  await Promise.all(document.getAnimations().filter((animation) => animation.effect?.getComputedTiming().endTime !== Infinity).map((effect) => effect.finished.catch(() => {})));
  await paint();
  document.body.dataset.pronta = "sim";
}

void ready().catch((error) => {
  document.body.dataset.erro = String(error);
  console.error(error);
});
