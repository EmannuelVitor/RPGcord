import type { AppState, Character, Creature, ImageRef, Message, Npc, Roll, Template, Token, View } from "../src/core/types";

// Uma partida fictícia. Datas em horário local mantêm o relógio igual em qualquer PC.
const map = { hash: "torre", width: 1200, height: 960 };
const clue = { hash: "bilhete", width: 720, height: 400 };
const campaign = "torre";
const gm = "lia";
const members = {
  lia: { name: "Lia", character: null, chat_color: 15 },
  ivo: { name: "Ivo", character: "milo", chat_color: 0 },
  nara: { name: "Nara", character: "luz", chat_color: 3 },
};

type Person = keyof typeof members;

function say(minute: number, from: Person, text: string, to: Person | null = null, image: ImageRef | null = null): Message {
  return { id: String(minute), created_at: new Date(2026, 11, 19, 20, minute).getTime(), from, from_name: members[from].name, to, text, image };
}

const chat = [
  say(14, "lia", "Um bilhete cai do livro.", null, clue),
  say(15, "ivo", "Olha a lua no chão!"),
  say(16, "nara", "Giro o disco para o norte."),
  say(17, "lia", "Só você ouviu o clique.", "nara"),
  say(18, "nara", "Veio de qual lado?", "lia"),
  say(19, "lia", "Da estante a leste. Um dos livros começou a brilhar.", "nara"),
  say(20, "nara", "Vou espiar a lombada sem tirar o livro do lugar.", "lia"),
];

const template: Template = {
  name: "Aventureiros da Costa", version: 1, systemId: "aventura", systemName: "Aventura",
  fields: [
    { id: "vida", category: "attributes", type: "status", label: "Vida", defaultMax: 24 },
    { id: "foco", category: "attributes", type: "status", label: "Foco", defaultMax: 12 },
    { id: "oficio", category: "attributes", type: "text", label: "Ofício" },
    { id: "nivel", category: "attributes", type: "counter", label: "Nível", min: 1, defaultValue: 1 },
    { id: "atencao", category: "skills", type: "number", label: "Percepção" },
    { id: "destreza", category: "skills", type: "number", label: "Destreza" },
    { id: "mar", category: "skills", type: "checkbox", label: "Sabe navegar à noite" },
    { id: "dom", category: "abilities", type: "richtext", label: "Dom da maré" },
    { id: "bolsa", category: "inventory", type: "richtext", label: "Na mochila" },
    { id: "prata", category: "inventory", type: "counter", label: "Moedas de prata", min: 0 },
  ],
};

function hero(id: string, name: string, owner: Person, fields: Character["fields"]): Character {
  return { id, name, owner, controllers: [owner], fields };
}

function roll(minute: number, player: Person, sides: number, results: number[], modifier = 0, mode: Roll["spec"]["mode"] = "sum"): Roll {
  const value = mode === "highest" ? Math.max(...results) : mode === "lowest" ? Math.min(...results) : results.reduce((a, b) => a + b, 0);
  return {
    id: `rolagem-${minute}`, player, player_name: members[player].name, created_at: new Date(2026, 11, 19, 20, minute).getTime(),
    spec: { sides, quantity: results.length, modifier, mode },
    outcome: { results, value, total: value + modifier },
  };
}

function pin(id: string, x: number, y: number, color: string, kind: Token["kind"]): Token {
  return { id, x, y, color, kind, vision: null, locked_by: null, hidden: false };
}

const npcs: Record<string, Npc> = {
  alba: {
    id: "alba", name: "Alba Vento", role: "Cartógrafa", location: "Cais das Velas", tags: ["Aliada", "Expedição"],
    description: "Desenhou a rota até a torre no verso de um mapa de pesca. Pediu que trouxessem de volta o diário do irmão.",
    appearance: "Capa de lona azul, dedos manchados de tinta e uma bússola de cobre presa ao cinto.",
    personality: "Fala baixo. Quando precisa pensar, desenha costas e ilhas com o dedo na mesa.",
    goals: "Descobrir o que aconteceu com Tomé na última noite do farol.",
    notes: "Reconhece a letra de Tomé no bilhete com o selo da lua.",
  },
  bento: {
    id: "bento", name: "Bento Sal", role: "Barqueiro", location: "Porto Velho", tags: ["Travessia", "Rumores"],
    description: "Atravessou o canal com Milo e Luz e prometeu esperar até a maré virar.",
    appearance: "Um brinco de vidro verde e um casaco grande demais para ele.",
    personality: "Responde a perguntas com histórias de pescador. Ri antes do fim.",
    goals: "Recuperar o sino do porto, levado pelo mar no último temporal.",
    notes: "Sabe que a praia debaixo da torre desaparece à meia-noite.",
  },
  celeste: {
    id: "celeste", name: "Celeste", role: "Arquivista", location: "Salão da Lua", tags: ["Torre", "Ordem lunar"],
    description: "Cuida dos livros do observatório. O grupo ouviu sua voz atrás da estante a leste.",
    appearance: "Óculos redondos, cabelos brancos e um pequeno astrolábio de prata.",
    personality: "Conta os passos e exige silêncio enquanto o relógio da torre toca.",
    goals: "Impedir que o Vigia alcance o livro das correntes.",
    notes: "O Vigia obedece à sua voz. Ela só vai chamá-lo se alguém devolver o selo intacto.",
  },
  tome: {
    id: "tome", name: "Tomé Vento", role: "Faroleiro", location: "Observatório", tags: ["Desaparecido", "Torre"],
    description: "Irmão de Alba e o último a acender o farol antes de a torre sumir na névoa.",
    appearance: "Colete de lã e uma tatuagem de lua crescente no pulso esquerdo.",
    personality: "Anota tudo o que ouve. Assobia a mesma melodia quando está nervoso.",
    goals: "Encontrar a lente que aponta o caminho de volta ao cais.",
    notes: "Está preso na sala das lentes desde que o Vigia despertou.",
  },
};

const creatures: Record<string, Creature> = {
  arraia: {
    id: "arraia", name: "Arraia de névoa", initials: "AN", color: "#87accb", image: null,
    sheet: {
      level: 2, hp: 16, maxHp: 16,
      attributes: [{ id: "voo", label: "Voo silencioso", value: "Cruza até 6 casas por turno sem tocar o chão." }],
      weaknesses: [{ id: "vento", label: "Vento forte", value: "Uma rajada dispersa seu disfarce por uma rodada." }],
      abilities: [{ id: "veu", label: "Véu de bruma", value: "Encobre três casas ao redor até o próximo turno." }],
    },
  },
  leviata: {
    id: "leviata", name: "Leviatã do canal", initials: "LC", color: "#50c1b1", image: null,
    sheet: {
      level: 7, hp: 72, maxHp: 72,
      attributes: [{ id: "escamas", label: "Escamas de jade", value: "Defesa 17 sob a água e 14 na superfície." }],
      weaknesses: [{ id: "sino", label: "Sino do porto", value: "Ao ouvir o sino, recua para as águas profundas." }],
      abilities: [{ id: "onda", label: "Ressaca", value: "Uma onda arrasta os barcos duas casas em direção ao canal." }],
    },
  },
  traca: {
    id: "traca", name: "Traça de âmbar", initials: "TA", color: "#df9c48", image: null,
    sheet: {
      level: 1, hp: 8, maxHp: 8,
      attributes: [{ id: "tamanho", label: "Minúscula", value: "Passa pelas frestas das estantes." }],
      weaknesses: [{ id: "chama", label: "Luz de vela", value: "Segue a chama mais próxima, mesmo que precise abandonar a presa." }],
      abilities: [{ id: "po", label: "Pó dourado", value: "Deixa um rastro luminoso sobre as inscrições ocultas." }],
    },
  },
  vigia: {
    id: "vigia", name: "Vigia", initials: "V", color: "#aa495c", image: null,
    sheet: {
      level: 4, hp: 32, maxHp: 32,
      attributes: [{ id: "bronze", label: "Armadura de bronze", value: "Defesa 15 enquanto o selo estiver fechado." }],
      weaknesses: [{ id: "lua", label: "Luar", value: "Perde 3 pontos de defesa sob a luz da lua." }],
      abilities: [{ id: "pulso", label: "Pulso da torre", value: "Empurra quem estiver a duas casas de distância e causa 1d6 de dano." }],
    },
  },
};

const journal = `Capítulo 3 · O segredo do observatório

Ao cair da tarde, Bento nos deixou na praia da torre. A maré já cobria os primeiros degraus da escada.

No Salão da Lua, Milo encontrou um bilhete entre as páginas de um atlas. O lacre tinha a mesma lua gravada na bússola de Alba.

“Ao norte da lua, o selo se abre.”

Luz girou o disco de pedra para o norte. O Vigia abriu os olhos e, pela primeira vez em sete anos, o farol se acendeu.

Antes da próxima maré
• Encontrar o diário de Tomé.
• Voltar ao barco de Bento antes da meia-noite.`;

const notes = {
  lia: "Se o grupo abrir o atlas, revelar a escada atrás da estante. Celeste sabe como deter o Vigia. Guardar a voz de Tomé para a próxima sessão.",
  ivo: "O desenho no lacre é igual ao da bússola de Alba. Perguntar a ela quem escreveu o bilhete.",
  nara: "O clique veio da estante a leste. Examinar o livro que brilhou antes de mexer no disco outra vez.",
};

export function table(master: boolean): AppState {
  const you = master ? gm : "nara";
  const vigia = structuredClone(creatures.vigia.sheet);
  vigia.hp = 21;
  if (!master) {
    vigia.weaknesses = [];
    vigia.abilities = [];
  }
  const view: View = {
    campaign, name: "A Torre das Marés", description: "Capítulo 3 · O segredo do observatório", gm, you,
    members: structuredClone(members),
    chat, assets: {}, journal, notes: master ? { ivo: notes.ivo, nara: notes.nara } : { ivo: notes.ivo },
    rolls: [
      roll(10, "ivo", 20, [12], 2),
      roll(13, "lia", 8, [3, 5], 1),
      roll(16, "nara", 20, [9, 16], 2, "highest"),
      roll(19, "ivo", 6, [4, 5], 2),
      roll(21, "lia", 20, [13]),
      roll(22, "nara", 20, [17], 3),
    ],
    template: structuredClone(template),
    initiative: {
      entries: [
        { id: "turno-milo", token: "milo", name: "Milo", value: 18 },
        { id: "turno-luz", token: "luz", name: "Luz", value: 15 },
        { id: "turno-vigia", token: "vigia", name: "Vigia", value: 11 },
      ],
      active: "turno-luz", round: 2, running: true,
    },
    characters: {
      milo: hero("milo", "Milo", "ivo", {
        vida: { current: 23, max: 32 }, foco: { current: 7, max: 12 }, oficio: "Guardião do cais", nivel: 4,
        atencao: 3, destreza: 2, mar: true, prata: 14,
        dom: "Passo de espuma. Gaste 2 de foco para cruzar a água sem afundar por um turno.",
        bolsa: "Lanterna de cobre, mapa de Alba, corda de 10 metros e o bilhete do atlas.",
      }),
      luz: hero("luz", "Luz", "nara", {
        vida: { current: 19, max: 24 }, foco: { current: 11, max: 16 }, oficio: "Leitora de estrelas", nivel: 4,
        atencao: 4, destreza: 3, mar: false, prata: 9,
        dom: "Reflexo lunar. Gaste 3 de foco para revelar inscrições escondidas sob a luz da lua.",
        bolsa: "Astrolábio de bolso, giz branco e duas velas de cera azul.",
      }),
    },
    tokens: {
      milo: pin("milo", 27, 47, "#266990", { hero: { character: "milo" } }),
      luz: pin("luz", 38, 54, "#7547ae", { hero: { character: "luz" } }),
      vigia: pin("vigia", 73, 47, creatures.vigia.color, { monster: {
        name: "Vigia", image: null, sheet: vigia, revealed: ["level", "health", "attribute:bronze"],
      } }),
    },
    scene: { here: {
      name: "Salão da Lua", image: map, fit: "contain", grid: false, grid_size: 40,
      fog: false, vision: "shared", vision_radius: 20, ambient_light: 1,
      bounds: { enabled: false, left: 0, top: 0, right: 100, bottom: 100 },
      revealed: [], excluded: [],
      lights: [
        { id: "leste", name: "Estante", x: 88, y: 47, bright: 2, dim: 13, enabled: true, intensity: 0.8, color: "#efa742" },
        { id: "oeste", name: "Lanterna", x: 12, y: 47, bright: 2, dim: 13, enabled: true, intensity: 0.7, color: "#efa742" },
      ],
    } },
  };
  return {
    me: you, name: members[you].name,
    campaigns: [
      { campaign, name: view.name, gm, is_gm: master, damaged: false, has_code: false, online: true, cloud: master ? "synced" : null },
    ],
    snapshot: {
      view, pending: [], note: { content: notes[you], with: [], with_gm: !master },
      secrets: master ? structuredClone({ creatures, npcs }) : null,
    },
    net: master
      ? { role: "master", online: true, campaign, code: "", local_only: false, waiting: [], connected: ["ivo", "nara"] }
      : { role: "player", online: true, campaign, number: "", status: { state: "online", campaign } },
  };
}

// O mesmo caminho de leitura e decodificação de imagens do app, sem disco ou servidor.
export async function picture(hash: string) {
  const image = new Image();
  image.src = hash === map.hash ? new URL("./torre.svg", import.meta.url).href : new URL("./bilhete.svg", import.meta.url).href;
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = image.naturalWidth;
  canvas.height = image.naturalHeight;
  canvas.getContext("2d")!.drawImage(image, 0, 0);
  const webp = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/webp", 0.95));
  if (!webp) throw new Error("Não foi possível preparar a imagem de demonstração.");
  return webp.arrayBuffer();
}
