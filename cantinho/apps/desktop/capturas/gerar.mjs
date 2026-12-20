import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import { checkScene } from "./verificar.mjs";
import { captions, gallery } from "./galeria.mjs";

const scenes = Object.keys(captions);
const only = process.argv.slice(2);
if (only.some((name) => !scenes.includes(name))) throw new Error(`Cenas disponíveis: ${scenes.join(", ")}`);
const destination = resolve("dist-capturas");
await mkdir(destination, { recursive: true });
const server = await createServer({ server: { host: "127.0.0.1", port: 0, hmr: false, watch: null } });
let browser;
try {
  await server.listen();
  const base = server.resolvedUrls.local[0];
  browser = await chromium.launch({ channel: process.env.CANTINHO_NAVEGADOR || (process.platform === "win32" ? "msedge" : "chrome") });
  const page = await browser.newPage({ viewport: { width: 1280, height: 820 }, locale: "pt-BR", reducedMotion: "reduce" });
  page.setDefaultNavigationTimeout(90000);
  const errors = [];
  page.on("response", (response) => {
    if (!response.ok() && response.status() !== 304 && response.request().resourceType() === "image") errors.push(new Error(`Imagem não carregada em ${response.url()}`));
  });
  page.on("pageerror", (error) => errors.push(error));
  for (const name of only.length ? only : scenes) {
    await page.setViewportSize({ width: 1280, height: 820 });
    await page.mouse.move(0, 0);
    if (name === "retorno") {
      await page.route(`${base}callback`, (route) => route.fulfill({ path: resolve("src-tauri/src/callback.html"), contentType: "text/html" }));
      await page.goto(`${base}callback`);
    } else if (name === "link") {
      // A prévia da página estática não pode abrir o app instalado no PC.
      await page.route(`${base}convite/**`, (route) => {
        const file = new URL(route.request().url()).pathname.endsWith("/lua.svg") ? "lua.svg" : "index.html";
        return route.fulfill({ path: resolve("../../convite", file) });
      });
      await page.goto(`${base}convite/index.html?previa#QT7D2V4K8NR6`);
      await page.locator("#open").waitFor();
      await page.locator("img").evaluate((image) => image.decode());
    } else {
      await page.goto(`${base}capturas/?cena=${name === "imagem" ? "chat" : name}`, { waitUntil: "domcontentloaded" });
      await page.waitForSelector("body[data-pronta],body[data-erro]", { state: "attached", timeout: 60000 });
      const error = await page.locator("body").getAttribute("data-erro");
      if (error) throw new Error(error);
      if (name === "imagem") {
        await page.locator("article img").click();
        await page.locator("dialog img").evaluate((image) => image.decode());
        await page.mouse.move(0, 0);
      }
    }
    await page.screenshot({ path: resolve(destination, `pc-${name}.png`), animations: "disabled", caret: "hide" });
    await checkScene(page, name);
    if (errors.length) throw errors[0];
    console.log(`pc-${name}.png`);
  }
  if (!only.length) await gallery(destination);
} finally {
  await browser?.close();
  await server.close();
}
