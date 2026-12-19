import { useState } from "react";
import type { AccountApi } from "../account/api";
import { SignIn } from "../account/SignIn";
import type { Step } from "../account/step";
import { core, type Run } from "../core/api";
import { message } from "../core/errors";
import { BrandMark } from "../ui/BrandMark";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";

type Props = { run: Run; step: Step; api: AccountApi };

export function Welcome({ run, step, api }: Props) {
  const [invite, setInvite] = useState("");
  // null até a pessoa digitar: assim o nome da conta aparece mesmo se chegar depois
  const [typed, setTyped] = useState<string | null>(null);
  const name = typed ?? (api.account?.state === "signed_in" ? api.account.profile.name : "");
  return (
    <main className="flex min-h-screen items-center justify-center p-6">
      <form
        className="flex w-full max-w-sm flex-col gap-4 rounded-window border border-line bg-surface p-6"
        onSubmit={(event) => {
          event.preventDefault();
          if (step === "name") void run(() => core.setName(name));
          if (step === "invite") void api.redeem(invite.replace(/[\s-]/g, "").toUpperCase());
        }}
      >
        <div className="flex flex-col items-center gap-2 text-center">
          <BrandMark size={56} />
          <h1 className="text-2xl">Cantinho do RPG da Yoru</h1>
        </div>
        {step === "choose" && (
          <>
            <p className="text-center text-ink-dim">O Cantinho é só para convidados. Entre para continuar.</p>
            <SignIn api={api} />
          </>
        )}
        {step === "invite" && (
          <>
            <Field label="Código de convite" className="font-mono" value={invite} autoFocus onChange={(e) => setInvite(e.target.value)} />
            <Button type="submit" tone="primary" disabled={!invite.trim()}>
              Liberar acesso
            </Button>
            <Button onClick={() => void api.signOut()}>Sair da conta</Button>
          </>
        )}
        {step === "waiting" && (
          <>
            <p className="text-center text-ink-dim">Termine o login no navegador.</p>
            <Button onClick={() => void api.cancel()}>Cancelar</Button>
          </>
        )}
        {step === "name" && (
          <>
            <Field label="Como você quer ser chamado na mesa?" value={name} maxLength={80} autoFocus onChange={(e) => setTyped(e.target.value)} />
            <Button type="submit" tone="primary" disabled={!name.trim()}>
              Começar
            </Button>
          </>
        )}
        {api.failure && (
          <p role="alert" className="text-center text-body-sm text-danger">
            {message(api.failure)}
          </p>
        )}
      </form>
    </main>
  );
}
