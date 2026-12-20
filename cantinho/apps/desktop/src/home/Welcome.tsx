import { useState } from "react";
import type { AccountApi } from "../account/api";
import { SignIn } from "../account/SignIn";
import type { Step } from "../account/step";
import { core, type Run } from "../core/api";
import { message } from "../core/errors";
import { ArrowRight, LoaderCircle } from "lucide-react";
import { Portal, PortalTitle } from "../ui/Portal";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";

type Props = { run: Run; step: Step; api: AccountApi };

export function Welcome({ run, step, api }: Props) {
  const [invite, setInvite] = useState("");
  // null até a pessoa digitar: assim o nome da conta aparece mesmo se chegar depois
  const [typed, setTyped] = useState<string | null>(null);
  const name = typed ?? (api.account?.state === "signed_in" ? api.account.profile.name : "");
  return (
    <Portal>
      <form className="flex flex-col gap-4" onSubmit={(event) => {
          event.preventDefault();
          if (step === "name") void run(() => core.setName(name));
          if (step === "invite") void api.redeem(invite.replace(/[\s-]/g, "").toUpperCase());
        }}
      >
        {step === "choose" && (
          <>
            <PortalTitle hint="Entre com sua conta para acessar suas campanhas. No primeiro acesso, tenha o convite do Cantinho em mãos.">
              Sua próxima aventura
            </PortalTitle>
            <SignIn api={api} />
          </>
        )}
        {step === "invite" && (
          <>
            <PortalTitle hint="Use o convite de acesso que você recebeu. Você poderá entrar em uma mesa depois.">Ative sua conta</PortalTitle>
            <Field label="Código de acesso" placeholder="XXXX-XXXX-XXXX" spellCheck={false} autoComplete="off" className="h-12 text-center font-mono text-base tracking-widest uppercase" value={invite} autoFocus onChange={(e) => setInvite(e.target.value)} />
            <Button type="submit" className="h-12" tone="primary" disabled={!invite.trim()}>Liberar acesso <ArrowRight size={18} /></Button>
            <Button tone="ghost" onClick={() => void api.signOut()}>Sair da conta</Button>
          </>
        )}
        {step === "waiting" && (
          <>
            <LoaderCircle size={30} className="animate-spin text-accent" />
            <PortalTitle hint="Conclua o login na aba que abriu no seu navegador e volte ao Cantinho.">Aguardando o login</PortalTitle>
            <Button onClick={() => void api.cancel()}>Cancelar</Button>
          </>
        )}
        {step === "name" && (
          <>
            <PortalTitle hint="Os outros jogadores vão ver esse nome quando você entrar em uma campanha.">Como quer ser chamado?</PortalTitle>
            <Field label="Seu nome na mesa" placeholder="Nome ou apelido" className="h-12" value={name} maxLength={80} autoFocus onChange={(e) => setTyped(e.target.value)} />
            <Button type="submit" className="h-12" tone="primary" disabled={!name.trim()}>Começar <ArrowRight size={18} /></Button>
          </>
        )}
        {api.failure && (
          <p role="alert" className="text-center text-body-sm text-danger">
            {message(api.failure)}
          </p>
        )}
      </form>
    </Portal>
  );
}
