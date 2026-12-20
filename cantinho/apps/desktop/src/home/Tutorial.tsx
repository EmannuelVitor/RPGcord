import { useState } from "react";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";

const STEPS = [
  ["Comece uma mesa", "Use “Nova campanha” para ser o mestre, ou “Entrar com código” para jogar na mesa de alguém."],
  ["Chame os jogadores", "Na aba Mesa, abra a mesa pela internet ou na rede local e mande o código. O mestre aceita quem chega."],
  ["Monte a cena", "O mestre escolhe o mapa na aba Cena, coloca pinos e controla névoa, luzes e quem fica de fora."],
  ["Faça a sua ficha", "Na aba Ficha, crie a personagem, escolha a imagem e anote vida, atributos e inventário."],
  ["Role e converse", "Os dados somam ou ficam com o maior ou o menor. No chat, use @ para chamar alguém e o olho para esconder um spoiler."],
  ["Combate e memória", "Use Iniciativa para os turnos, Diário para a história do grupo e Notas para o que é só seu."],
] as const;

export function Tutorial({ onClose }: { onClose: () => void }) {
  const [step, setStep] = useState(0);
  const [title, text] = STEPS[step];
  return (
    <Dialog title={title} confirm="Fechar tutorial" dismissOnly onConfirm={onClose} onCancel={onClose}>
      <p className="min-h-20 text-ink-dim" aria-live="polite">{text}</p>
      <div className="flex items-center gap-2 border-t border-line/70 pt-4">
        <span className="flex-1 font-mono text-meta text-ink-faint">{step + 1} de {STEPS.length}</span>
        <Button tone="ghost" disabled={step === 0} onClick={() => setStep(step - 1)}>Voltar</Button>
        <Button tone="primary" onClick={() => (step + 1 < STEPS.length ? setStep(step + 1) : onClose())}>
          {step + 1 < STEPS.length ? "Próximo" : "Começar a jogar"}
        </Button>
      </div>
    </Dialog>
  );
}
