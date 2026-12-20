import assert from "node:assert/strict";

// Os cliques usam a ponte de demonstração. Nem o servidor nem a área de transferência real são usados.
export async function checkScene(page, name) {
  const dialog = page.getByRole("dialog");
  const button = (name) => page.getByRole("button", { name, exact: true });
  const tab = (name) => page.getByRole("tab", { name, exact: true });

  if (name === "inicio") {
    const campaigns = page.locator(".campaign-card");
    assert.equal(await campaigns.count(), 4);
    await button("Como mestre").click();
    assert.equal(await campaigns.count(), 2);
    await button("Como jogador").click();
    assert.equal(await campaigns.count(), 2);
    await button("Todas").click();
    await page.keyboard.press("Control+k");
    await page.keyboard.type("mares");
    assert.equal(await campaigns.count(), 1);
    await button("Ver em lista").click();
    await page.locator(".campaign-list").waitFor();
    await button("Trocar capa").click();
    await dialog.getByTitle("Reino do dragão").click();
    await button("Salvar").click();
    assert.equal(await campaigns.locator(".cover").getAttribute("data-cover"), "2");
    await button("Ver em grade").click();
    await page.getByLabel("Buscar campanha").fill("inexistente");
    await button("Limpar filtros").click();
    assert.equal(await campaigns.count(), 4);
  }
  if (name === "cores") {
    const chosen = dialog.locator("input:checked");
    assert.equal(await chosen.getAttribute("aria-label"), "Lilás");
    assert.ok(await dialog.getByRole("radio", { name: /Dourado/ }).isDisabled());
    await dialog.getByTitle("Rosa", { exact: true }).click();
    await button("Salvar cor").click();
    await dialog.waitFor({ state: "hidden" });
    await button("Minha cor no chat").click();
    assert.equal(await chosen.getAttribute("aria-label"), "Rosa");
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "hidden" });
  }
  if (name === "sussurro") {
    const draft = page.getByRole("textbox", { name: "Mensagem" });
    await draft.fill("Segredo da personagem");
    await tab("Mesa").click();
    assert.equal(await draft.inputValue(), "");
    await tab("Mestre").click();
    assert.equal(await draft.inputValue(), "Segredo da personagem");
  }
  if (name === "imagem") {
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "hidden" });
  }
  await page.setViewportSize(name === "link" ? { width: 320, height: 568 } : { width: 880, height: 560 });
  if (await page.getByRole("separator").count()) {
    const grip = await page.getByRole("separator").boundingBox();
    await page.mouse.move(grip.x + 4, grip.y + 60);
    await page.mouse.down();
    await page.mouse.move(850, 60);
    await page.mouse.up();
    assert.equal(await page.locator("aside").evaluate((panel) => panel.offsetWidth), 280);
    const overflow = await page.locator(".panel, .panel section").evaluateAll((nodes) => nodes.filter((el) => el.scrollWidth > el.clientWidth).map((el) => el.className + " " + el.scrollWidth + "/" + el.clientWidth));
    assert.deepEqual(overflow, [], `Conteúdo cortado em ${name} ${overflow.join(", ")}`);
    await page.getByRole("separator").press("ArrowLeft");
    assert.equal(await page.locator("aside").evaluate((panel) => panel.offsetWidth), 300);
    await page.getByRole("separator").press("ArrowRight");
  }
  if (name === "link" || name === "convite" || name === "mesa") {
    const code = name === "convite" ? "F8M2RX7W4K6A" : "QT7D2V4K8NR6";
    if (name === "link") {
      assert.equal(await page.locator("#open").getAttribute("href"), "app.cantinho://entrar#" + code);
    } else {
      assert.ok(await page.locator("input[readonly]").evaluate((field) => field.scrollWidth <= field.clientWidth), "Código cortado");
    }
    await page.evaluate(() => {
      Object.defineProperty(navigator, "clipboard", {
        value: { writeText: async (text) => { window.copied = text; } },
      });
    });
    await button("Copiar código").click();
    await button("Código copiado").waitFor();
    assert.equal(await page.evaluate(() => window.copied), code);
    await page.evaluate(() => { navigator.clipboard.writeText = () => Promise.reject(new Error()); });
    await button("Código copiado").click();
    await page.getByText(/Não foi possível copiar/).waitFor();
  }
  assert.ok(await page.evaluate(() => !/yoru|kuro/i.test(document.title + document.body.innerText)), `Marca incorreta em ${name}`);
  assert.ok(await page.evaluate(() => document.body.scrollWidth <= innerWidth), `Rolagem horizontal em ${name}`);
}
