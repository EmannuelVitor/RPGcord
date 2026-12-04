"use strict";
// O mapa na bancada. Usa os ajudantes de app.js (el, row, button, run, newId, invoke).

const imageCache = new Map();
let revealing = false;

/** Põe a imagem como fundo quando o aparelho desta pessoa já a tiver. */
function paint(node, who, image) {
  if (!image) return;
  const key = who + image.hash;
  const apply = (url) => (node.style.backgroundImage = `url("${url}")`);
  if (imageCache.has(key)) return apply(imageCache.get(key));
  invoke("image", { who, hash: image.hash }).then((url) => {
    if (!url) return node.classList.add("missing");
    imageCache.set(key, url);
    apply(url);
  });
}

function svg(tag, attributes, ...children) {
  const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
  node.append(...children);
  return node;
}

function place(node, x, y) {
  node.style.left = x + "%";
  node.style.top = y + "%";
}

const tokenName = (view, token) =>
  token.kind.hero ? view.characters[token.kind.hero.character]?.name || "Herói" : token.kind.monster.name;

function fog(who, view, scene, height) {
  const mask = "fog-" + who;
  const hole = (x, y, radius) => svg("circle", { cx: x, cy: (y * height) / 100, r: radius, fill: "black" });
  const eyes = Object.values(view.tokens).filter((t) => t.kind.hero);
  return svg("svg", { viewBox: `0 0 100 ${height}`, preserveAspectRatio: "none", class: "fog" },
    svg("mask", { id: mask },
      svg("rect", { width: 100, height, fill: "white" }),
      ...scene.revealed.map((a) => hole(a.x, a.y, a.radius)),
      ...eyes.map((t) => hole(t.x, t.y, t.vision ?? scene.vision_radius)),
      ...scene.lights.filter((l) => l.enabled).map((l) => hole(l.x, l.y, l.dim))),
    svg("rect", { width: 100, height, fill: "#000", opacity: who === "mestre" ? 0.5 : 1, mask: `url(#${mask})` }));
}

/** Arrasta `node` pelo mapa e avisa onde foi solto. */
function draggable(node, point, done) {
  node.addEventListener("pointerdown", (event) => {
    event.preventDefault();
    node.setPointerCapture(event.pointerId);
    const move = (e) => place(node, point(e).x, point(e).y);
    node.addEventListener("pointermove", move);
    node.addEventListener("pointerup", (e) => {
      node.removeEventListener("pointermove", move);
      done(point(e));
    }, { once: true });
  });
  node.addEventListener("click", (event) => event.stopPropagation());
}

const changeLight = (who, scene, id, change) =>
  setScene(who, scene, { lights: scene.lights.map((l) => (l.id === id ? { ...l, ...change } : l)) });

/** O brilho colorido de cada luz acesa. */
function glows(who, scene, height) {
  const lit = scene.lights.filter((l) => l.enabled);
  const gradient = (l) => svg("radialGradient", { id: `glow-${who}-${l.id}` },
    svg("stop", { offset: 0, "stop-color": l.color, "stop-opacity": l.intensity * 0.75 }),
    svg("stop", { offset: l.bright / l.dim, "stop-color": l.color, "stop-opacity": l.intensity * 0.35 }),
    svg("stop", { offset: 1, "stop-color": l.color, "stop-opacity": 0 }));
  return svg("svg", { viewBox: `0 0 100 ${height}`, preserveAspectRatio: "none", class: "fog" },
    ...lit.map(gradient),
    ...lit.map((l) => svg("circle", { cx: l.x, cy: (l.y * height) / 100, r: l.dim, fill: `url(#glow-${who}-${l.id})` })));
}

function board(who, view, scene) {
  const image = scene.image;
  const height = image ? (100 * image.height) / image.width : 56.25;
  const map = el("div", { className: "map" + (scene.grid ? " grid" : "") });
  map.style.aspectRatio = `100 / ${height}`;
  paint(map, who, image);
  const point = (event) => {
    const box = map.getBoundingClientRect();
    return { x: ((event.clientX - box.left) / box.width) * 100, y: ((event.clientY - box.top) / box.height) * 100 };
  };
  map.addEventListener("click", (event) => {
    if (who === "mestre" && revealing) setScene(who, scene, { revealed: [...scene.revealed, { ...point(event), radius: 10 }] });
  });

  const assets = Object.values(view.assets).sort((a, b) => a.layer - b.layer);
  const draw = (asset) => {
    const node = el("div", { className: "asset" + (asset.hidden ? " hidden" : ""), title: asset.name }, asset.image ? "" : asset.name);
    place(node, asset.x, asset.y);
    node.style.width = asset.width + "%";
    node.style.transform = `translate(-50%, -50%) rotate(${asset.rotation}deg)`;
    paint(node, who, asset.image);
    return node;
  };
  const drawToken = (token) => {
    const name = tokenName(view, token);
    const node = el("div", { className: "token" + (token.hidden ? " hidden" : ""), title: name }, name.slice(0, 2).toUpperCase());
    place(node, token.x, token.y);
    node.style.background = token.color;
    draggable(node, point, (at) => run(who, { type: "move_token", id: token.id, ...at }));
    return node;
  };

  const lamp = (light) => {
    const node = el("div", { className: "lamp" + (light.enabled ? "" : " hidden"), title: light.name }, "☼");
    place(node, light.x, light.y);
    draggable(node, point, (at) => changeLight(who, scene, light.id, at));
    return node;
  };

  // a névoa cobre criaturas e cenários; heróis ficam sempre por cima
  const tokens = Object.values(view.tokens);
  map.append(
    ...assets.filter((a) => a.fog_affected).map(draw),
    ...tokens.filter((t) => !t.kind.hero).map(drawToken),
    ...(scene.fog ? [fog(who, view, scene, height)] : []),
    ...assets.filter((a) => !a.fog_affected).map(draw),
    glows(who, scene, height),
    ...(who === "mestre" ? scene.lights.map(lamp) : []),
    ...tokens.filter((t) => t.kind.hero).map(drawToken));
  return map;
}

const setScene = (who, scene, change) => run(who, { type: "set_scene", scene: { ...scene, ...change } });

/** Reduz para WebP de no máximo 4096 px, como a tela final terá de fazer. */
async function shrink(file) {
  const bitmap = await createImageBitmap(file);
  const scale = Math.min(1, 4096 / Math.max(bitmap.width, bitmap.height));
  const canvas = el("canvas", { width: Math.round(bitmap.width * scale), height: Math.round(bitmap.height * scale) });
  canvas.getContext("2d").drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  const blob = await new Promise((resolve) => canvas.toBlob(resolve, "image/webp", 0.85));
  const url = await new Promise((resolve) => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result);
    reader.readAsDataURL(blob);
  });
  return { data: url.slice(url.indexOf(",") + 1), width: canvas.width, height: canvas.height };
}

function filePicker(label, use) {
  const input = el("input", { type: "file", accept: "image/*" });
  input.addEventListener("change", async () => {
    if (!input.files[0]) return;
    try {
      use(await invoke("add_image", await shrink(input.files[0])));
    } catch (error) {
      $("error").textContent = "Imagem recusada: " + error;
    }
  });
  return el("label", {}, label + " ", input);
}

function check(label, checked, onchange) {
  return el("label", {}, el("input", { type: "checkbox", checked, onchange: (e) => onchange(e.target.checked) }), " " + label);
}

function lightTools(who, scene) {
  const add = () => setScene(who, scene, { lights: [...scene.lights,
    { id: newId(), name: "Luz " + (scene.lights.length + 1), x: 50, y: 50, bright: 8, dim: 16, intensity: 0.85, color: "#ffd27a", enabled: true }] });
  const radius = (light) => el("input", { type: "range", min: 3, max: 45, value: light.dim, title: "alcance",
    onchange: (e) => changeLight(who, scene, light.id, { dim: Number(e.target.value), bright: Number(e.target.value) / 2 }) });
  const color = (light) => el("input", { type: "color", value: light.color,
    onchange: (e) => changeLight(who, scene, light.id, { color: e.target.value }) });
  return [row(button("Adicionar luz", add)),
    ...scene.lights.map((l) => row(check(l.name, l.enabled, (enabled) => changeLight(who, scene, l.id, { enabled })), radius(l), color(l),
      button("Apagar", () => setScene(who, scene, { lights: scene.lights.filter((other) => other.id !== l.id) }))))];
}

function masterTools(who, view, scene) {
  const monster = el("input", { placeholder: "Nome da criatura" });
  const away = (name, label) => check(label + " fora da cena", scene.excluded.includes(window.ids[name]), (out) => {
    const others = scene.excluded.filter((id) => id !== window.ids[name]);
    setScene(who, scene, { excluded: out ? [...others, window.ids[name]] : others });
  });
  const addAsset = (image) => run(who, { type: "save_asset", asset: { id: newId(), name: "Cenário", image, x: 30, y: 30, width: 18 } });
  const addMonster = () => run(who, { type: "save_token", token: { id: newId(), x: 60, y: 40, color: "#b75252",
    kind: { monster: { name: monster.value, sheet: { hp: 20, maxHp: 20 } } } } });
  const flip = (token) => run(who, { type: "save_token", token: { ...token, hidden: !token.hidden } });
  const reveal = (token) => {
    const m = token.kind.monster;
    const revealed = m.revealed.includes("health") ? [] : ["health"];
    run(who, { type: "save_token", token: { ...token, kind: { monster: { ...m, revealed } } } });
  };
  return [
    row(filePicker("Imagem do mapa:", (image) => setScene(who, scene, { image }))),
    row(filePicker("Novo cenário com imagem:", addAsset), button("Cenário sem imagem", () => addAsset(null))),
    row(check("névoa", scene.fog, (fog) => setScene(who, scene, { fog })),
      check("grade", scene.grid, (grid) => setScene(who, scene, { grid })),
      check("limitar movimento", scene.bounds.enabled, (enabled) => setScene(who, scene, { bounds: { ...scene.bounds, enabled } })),
      check("clicar revela", revealing, (on) => (revealing = on)),
      button("Cobrir tudo", () => setScene(who, scene, { revealed: [] }))),
    row(away("ana", "Ana"), away("beto", "Beto")),
    ...lightTools(who, scene),
    row(monster, button("Pino de criatura", addMonster)),
    ...Object.values(view.tokens).map((t) => row(tokenName(view, t),
      button(t.hidden ? "Mostrar" : "Ocultar", () => flip(t)),
      t.kind.monster && button(t.kind.monster.revealed.length ? "Esconder vida" : "Revelar vida", () => reveal(t)),
      button(t.locked_by ? "Destravar" : "Travar", () => run(who, { type: "lock_token", id: t.id, locked: !t.locked_by })),
      button("Apagar", () => run(who, { type: "delete_token", id: t.id })))),
    ...Object.values(view.assets).map((a) => row(a.name,
      button(a.hidden ? "Mostrar" : "Ocultar", () => run(who, { type: "save_asset", asset: { ...a, hidden: !a.hidden } })),
      button("Apagar", () => run(who, { type: "delete_asset", id: a.id })))),
  ];
}

function playerTools(who, view) {
  const me = window.ids[who];
  const mine = Object.values(view.characters).filter((c) => c.owner === me || c.controllers.includes(me));
  return mine.map((character) => {
    const token = Object.values(view.tokens).find((t) => t.kind.hero?.character === character.id);
    if (!token) {
      return button("Colocar pino de " + (character.name || "personagem"), () =>
        run(who, { type: "save_token", token: { id: newId(), x: 20, y: 60, kind: { hero: { character: character.id } } } }));
    }
    return row("Meu pino",
      button(token.locked_by ? "Destravar" : "Travar", () => run(who, { type: "lock_token", id: token.id, locked: !token.locked_by })),
      button("Tirar", () => run(who, { type: "delete_token", id: token.id })));
  });
}

function mapSection(who, view) {
  const scene = view.scene.here;
  if (!scene) return [el("h3", {}, "Mapa"), el("p", { className: "muted" }, "Você está fora desta cena.")];
  const health = Object.values(view.tokens)
    .filter((t) => who !== "mestre" && t.kind.monster?.revealed.includes("health"))
    .map((t) => el("div", {}, `${t.kind.monster.name}: ${t.kind.monster.sheet.hp}/${t.kind.monster.sheet.maxHp} de vida`));
  return [el("h3", {}, "Mapa"), board(who, view, scene), ...health,
    ...(who === "mestre" ? masterTools(who, view, scene) : playerTools(who, view))];
}
