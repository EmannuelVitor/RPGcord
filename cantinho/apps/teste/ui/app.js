"use strict";
// quem está na mesa, pela chave da tela; vem do estado
let NAMES = {};
const invoke = (name, args) => window.__TAURI__.core.invoke(name, args);
const $ = (id) => document.getElementById(id);
const openSheets = new Set();

// Todo texto entra como nó de texto: nada do que se digita vira HTML.
function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key.startsWith("on")) node.addEventListener(key.slice(2), value);
    else node[key] = value;
  }
  node.append(...children.flat().filter((c) => c !== null && c !== undefined && c !== false));
  return node;
}
const row = (...c) => el("div", { className: "row" }, ...c);
const button = (label, onclick) => el("button", { type: "button", onclick }, label);
const newId = () => Array.from(crypto.getRandomValues(new Uint8Array(16)), (b) => b.toString(16).padStart(2, "0")).join("");

async function call(name, args) {
  try {
    render(await invoke(name, args));
    $("error").textContent = "";
  } catch (error) {
    $("error").textContent = "Recusado: " + error;
  }
}
const run = (who, command) => call("execute", { who, command });

function fieldInput(field, value) {
  if (field.type === "checkbox") {
    const input = el("input", { type: "checkbox", checked: value === true });
    return [input, () => input.checked];
  }
  if (field.type === "number" || field.type === "counter") {
    const input = el("input", { type: "number", value: value ?? 0 });
    return [input, () => Number(input.value)];
  }
  if (field.type === "status") {
    const current = el("input", { type: "number", value: value?.current ?? 0 });
    const max = el("input", { type: "number", value: value?.max ?? 0 });
    return [row(current, "/", max), () => ({ current: Number(current.value), max: Number(max.value) })];
  }
  const input = el(field.type === "richtext" ? "textarea" : "input", { value: value ?? "" });
  return [input, () => input.value];
}

function sheet(who, view, character) {
  const key = who + character.id;
  const name = el("input", { value: character.name });
  const readers = {};
  const fields = view.template.fields.map((field) => {
    const [node, read] = fieldInput(field, character.fields[field.id]);
    const before = JSON.stringify(read());
    readers[field.id] = [read, before];
    return el("label", {}, el("span", {}, field.label), node);
  });
  const save = () => {
    const changed = {};
    for (const [id, [read, before]] of Object.entries(readers)) {
      if (JSON.stringify(read()) !== before) changed[id] = read();
    }
    run(who, { type: "update_character", id: character.id, name: name.value, fields: changed });
  };
  const box = el("details", { className: "sheet", open: openSheets.has(key) },
    el("summary", {}, character.name || "(sem nome)", el("span", { className: "muted" }, " de " + (view.members[character.owner]?.name ?? "alguém"))),
    row("Nome", name), ...fields,
    row(button("Salvar ficha", save), button("Apagar", () => run(who, { type: "delete_character", id: character.id }))));
  box.addEventListener("toggle", () => (box.open ? openSheets.add(key) : openSheets.delete(key)));
  return box;
}

function diceSection(who, view) {
  const sides = el("select", {}, [4, 6, 8, 10, 12, 20, 100].map((n) => el("option", { value: n }, "d" + n)));
  sides.value = 20;
  const quantity = el("input", { type: "number", value: 1, min: 1, max: 20, size: 3 });
  const modifier = el("input", { type: "number", value: 0, size: 4 });
  const mode = el("select", {}, [["sum", "soma"], ["highest", "maior"], ["lowest", "menor"]].map(([v, t]) => el("option", { value: v }, t)));
  const roll = () => run(who, { type: "roll", spec: { sides: Number(sides.value), quantity: Number(quantity.value) || 1, modifier: Number(modifier.value) || 0, mode: mode.value } });
  const history = view.rolls.slice(-5).reverse().map((r) =>
    el("div", {}, `${r.player_name}: ${r.spec.quantity}d${r.spec.sides} [${r.outcome.results.join(", ")}] = ${r.outcome.total}`));
  return [el("h3", {}, "Dados"), row(quantity, sides, modifier, mode, button("Rolar", roll)), ...history];
}

function initiativeSection(who, view, gm) {
  const state = view.initiative;
  const list = state.entries.map((e) => el("div", {}, (e.id === state.active ? "▶ " : "· ") + `${e.name} (${e.value})`));
  if (!gm) return [el("h3", {}, `Iniciativa, rodada ${state.round}`), ...list];
  const name = el("input", { placeholder: "Nome" });
  const value = el("input", { type: "number", value: 10, size: 4 });
  const set = (entries) => run(who, { type: "set_initiative", initiative: { ...state, entries } });
  return [el("h3", {}, `Iniciativa, rodada ${state.round}`), ...list,
    row(name, value, button("Adicionar", () => set([...state.entries, { id: newId(), token: null, name: name.value, value: Number(value.value) || 0 }])),
      button("◀", () => run(who, { type: "advance_initiative", forward: false })),
      button("▶", () => run(who, { type: "advance_initiative", forward: true })),
      button("Limpar", () => set([])))];
}

const others = (who) => Object.keys(NAMES).filter((key) => key !== who);

function noteSection(who, snapshot, view) {
  const note = snapshot.note;
  const content = el("textarea", { value: note.content });
  const gmBox = el("input", { type: "checkbox", checked: note.with_gm });
  // o mestre tem a sua própria caixa
  const boxes = others(who).filter((n) => n !== "mestre").map((n) => [n, el("input", { type: "checkbox", checked: note.with.includes(window.ids[n]) })]);
  const save = () => call("save_note", { who, content: content.value, with_gm: gmBox.checked, people: boxes.filter(([, b]) => b.checked).map(([n]) => n) });
  const received = Object.entries(view?.notes ?? {}).map(([id, text]) => el("div", {}, `${view.members[id]?.name ?? "alguém"} compartilhou: ${text}`));
  return [el("h3", {}, "Minha nota"), content,
    row("Compartilhar com:", who !== "mestre" && el("label", {}, gmBox, " Mestre"), boxes.map(([n, b]) => el("label", {}, b, " " + NAMES[n])), button("Salvar nota", save)),
    ...received];
}

function gmSection(who, view, secrets, presets) {
  const preset = el("select", {}, presets.map((p) => el("option", { value: p.id }, p.name)));
  preset.value = view.template.systemId;
  const journal = el("textarea", { value: view.journal });
  const creature = el("input", { placeholder: "Criatura" });
  const npc = el("input", { placeholder: "NPC" });
  const members = Object.values(view.members).map((m) => m.name);
  const player = (key) => members.includes(NAMES[key])
    ? button("Remover " + NAMES[key], () => run(who, { type: "remove_member", player: window.ids[key] }))
    : button("Readicionar " + NAMES[key], () => run(who, { type: "add_member", player: window.ids[key], name: NAMES[key] }));
  return [el("h3", {}, "Mesa"), row(preset, button("Aplicar modelo", () => run(who, { type: "apply_preset", preset: preset.value }))),
    row(...others(who).map(player)),
    el("h3", {}, "Diário"), journal, button("Salvar diário", () => run(who, { type: "set_journal", content: journal.value })),
    el("h3", {}, "Segredos do mestre"),
    row(creature, button("Criar criatura", () => run(who, { type: "save_creature", creature: { id: newId(), name: creature.value } }))),
    ...Object.values(secrets.creatures).map((c) => row(c.name, button("Apagar", () => run(who, { type: "delete_creature", id: c.id })))),
    row(npc, button("Criar NPC", () => run(who, { type: "save_npc", npc: { id: newId(), name: npc.value } }))),
    ...Object.values(secrets.npcs).map((n) => row(n.name, button("Apagar", () => run(who, { type: "delete_npc", id: n.id }))))];
}

function actor(who, data, presets) {
  const gm = who === "mestre";
  const snapshot = data.snapshot;
  const view = snapshot?.view;
  const online = el("input", { type: "checkbox", checked: data.online, onchange: (e) => call("set_online", { who, online: e.target.checked }) });
  const box = el("article", { className: "actor" + (data.online ? "" : " off") },
    el("h2", {}, NAMES[who] ?? "Eu"), !window.networked && row(el("label", {}, online, " na rede")));
  if (snapshot?.pending.length) box.append(el("p", { className: "pending" }, `${snapshot.pending.length} comando(s) aguardando o mestre: ${snapshot.pending.map((p) => p.command.type).join(", ")}`));
  if (!view) {
    box.append(el("p", { className: "muted" }, "Sem a visão da mesa."));
    return box;
  }
  const journal = gm ? [] : [el("h3", {}, "Diário"), el("div", {}, view.journal || "(vazio)")];
  box.append(
    el("div", { className: "muted" }, `${view.name} · revisão ${view.revision} · ${view.template.systemName}`),
    ...(gm ? gmSection(who, view, snapshot.secrets, presets) : journal),
    ...mapSection(who, view),
    el("h3", {}, "Personagens"),
    ...Object.values(view.characters).map((c) => sheet(who, view, c)),
    button("Criar personagem", () => run(who, { type: "create_character", id: "new", owner: null, name: "Personagem de " + NAMES[who], fields: {} })),
    ...diceSection(who, view), ...initiativeSection(who, view, gm), ...noteSection(who, snapshot, view));
  return box;
}

function render(state) {
  window.shown = JSON.stringify(state);
  window.networked = Boolean(state.net);
  NAMES = Object.fromEntries(Object.entries(state.people).map(([key, p]) => [key, p.label]));
  window.ids = Object.fromEntries(Object.entries(state.people).map(([key, p]) => [key, p.id]));
  for (const id of ["backup", "restore", "reset", "traffic"]) $(id).hidden = window.networked;
  $("net").replaceChildren(...netSection(state.net));
  $("table").replaceChildren(...Object.entries(state.actors).map(([who, data]) => actor(who, data, state.presets)));
  $("log").textContent = state.log.join("\n") || "(nada ainda)";
  $("traffic").textContent = `${state.traffic.messages} mensagens, ${(state.traffic.bytes / 1024).toFixed(1)} KB`;
  $("restore").disabled = !state.has_backup;
  $("raw").textContent = JSON.stringify(state.actors, null, 2);
}

$("backup").onclick = () => call("backup");
$("restore").onclick = () => call("restore");
$("reset").onclick = () => call("reset");
call("state");
