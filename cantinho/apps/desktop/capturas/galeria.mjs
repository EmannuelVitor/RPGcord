import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

export const captions = {
  inicio: "Biblioteca de campanhas",
  criar: "Criar campanha e escolher capa",
  lista: "Campanhas em lista",
  vazio: "Primeira campanha",
  nome: "Nome na mesa",
  semmapa: "Nova cena sem mapa",
  cena: "Cenário e ferramentas",
  chat: "Chat da mesa",
  cores: "Minha cor no chat",
  sussurro: "Sussurro para o mestre",
  imagem: "Imagem ampliada",
  mesa: "Mesa do mestre",
  jogador: "Mesa da jogadora",
  ficha: "Ficha de personagem",
  dados: "Dados e histórico",
  iniciativa: "Ordem de iniciativa",
  diario: "Diário da mesa",
  notas: "Notas pessoais",
  npcs: "Personagens do mestre",
  npc: "Detalhes de um NPC",
  preparar: "Preparar a sessão",
  criatura: "Ficha de criatura",
  modelo: "Modelo de ficha",
  entrar: "Entrar com código",
  aguardar: "Aguardando o mestre",
  link: "Convite no navegador",
  convite: "Gerar convite de acesso",
  acesso: "Liberar acesso",
  login: "Entrar na conta",
  navegador: "Aguardando login",
  retorno: "Retorno ao aplicativo",
};

// Uma galeria portátil, sem depender das pastas do projeto nem de um servidor.
export async function gallery(destination) {
  const template = await readFile(new URL("./galeria.html", import.meta.url), "utf8");
  const pictures = await Promise.all(Object.entries(captions).map(async ([id, label]) => {
    const png = await readFile(resolve(destination, `pc-${id}.png`), "base64");
    return `<button id="${id}" type="button"><img src="data:image/png;base64,${png}" alt="">${label}</button>`;
  }));
  await writeFile(resolve(destination, "index.html"), template.replace("<!-- imagens -->", pictures.join("\n")));
}
