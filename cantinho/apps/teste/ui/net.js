"use strict";
// Os modos de rede da bancada: abrir a mesa, entrar com código e aceitar quem pede.

const STATUS = {
  connecting: "Conectando...",
  waiting: "Aguardando o mestre aceitar",
  online: "Na mesa",
  offline: "Sem conexão com o mestre; tentando de novo",
  rejected: "Recusado ou removido pelo mestre",
  wrong_master: "Quem respondeu não é o mestre deste código",
};

function netSection(net) {
  if (!net) return [];
  if (net.role === "jogador") {
    return [el("h2", {}, STATUS[net.status.state] ?? net.status.state),
      el("div", {}, "Seu número de conferência: " + net.number)];
  }
  const code = el("input", { value: net.code, readOnly: true, size: 36, onclick: (e) => e.target.select() });
  const waiting = net.waiting.map((w) => row(`${w.name} quer entrar (número ${w.number})`,
    button("Aceitar", () => call("accept", { id: w.id })),
    button("Recusar", () => call("reject", { id: w.id }))));
  return [el("h2", {}, "Mesa aberta na rede"), row("Código de entrada:", code),
    el("div", { className: "muted" }, `${net.connected.length} jogador(es) conectado(s)`), ...waiting];
}

const myName = (fallback) => $("myname").value.trim() || fallback;
$("simulate").onclick = () => call("simulate");
$("open").onclick = () => call("open_master", { name: myName("Mestre") });
$("join").onclick = () => call("join", { name: myName("Jogador"), code: $("invite").value });

// Pela rede as mudanças chegam sozinhas: consulta várias vezes por segundo, sem atropelar quem digita.
setInterval(async () => {
  const typing = document.activeElement?.matches("textarea, select, input:not([type=checkbox]):not([readonly])");
  if (!window.networked || typing) return;
  const state = await invoke("state");
  if (JSON.stringify(state) !== window.shown) render(state);
}, 150);
