import { CircleUser, LogIn, LogOut, Trash2 } from "lucide-react";
import { useState } from "react";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import type { AccountApi, Profile } from "./api";
import { Invites } from "./Invites";
import { SignIn } from "./SignIn";

export function AccountMenu({ api }: { api: AccountApi }) {
  const [open, setOpen] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const { account } = api;
  if (!account || account.state === "unavailable") return null;

  if (account.state === "waiting")
    return (
      <Button onClick={() => void api.cancel()} title="Termine o login no navegador">
        Cancelar login
      </Button>
    );

  const close = () => setOpen(false);
  if (account.state === "signed_out")
    return (
      <>
        <Button onClick={() => setOpen(true)}>
          <LogIn size={16} /> Entrar
        </Button>
        {open && (
          <Dialog title="Entrar na sua conta" confirm="Fechar" onCancel={close} onConfirm={close}>
            <SignIn api={api} />
          </Dialog>
        )}
      </>
    );

  return (
    <>
      <Button onClick={() => setOpen(true)} aria-label="Minha conta" title="Minha conta" className="px-1.5">
        <Avatar profile={account.profile} />
      </Button>
      {open && !deleting && (
        <Dialog title={account.profile.name} confirm="Fechar" onCancel={close} onConfirm={close}>
          <div className="flex flex-col gap-2">
            <Invites access={account.access} />
            <Button
              onClick={() => {
                close();
                void api.signOut();
              }}
            >
              <LogOut size={16} /> Sair
            </Button>
            <Button tone="danger" onClick={() => setDeleting(true)}>
              <Trash2 size={16} /> Excluir conta
            </Button>
          </div>
        </Dialog>
      )}
      {deleting && (
        <Dialog
          title="Excluir a conta?"
          confirm="Excluir"
          tone="danger"
          onCancel={() => setDeleting(false)}
          onConfirm={() => {
            setDeleting(false);
            close();
            void api.remove();
          }}
        >
          <p>Sua conta será apagada. As campanhas deste aparelho continuam aqui.</p>
        </Dialog>
      )}
    </>
  );
}

function Avatar({ profile }: { profile: Profile }) {
  const [broken, setBroken] = useState(false);
  if (profile.avatar_url && !broken)
    return <img src={profile.avatar_url} alt="" className="size-6 rounded-full" onError={() => setBroken(true)} />;
  return <CircleUser size={22} className="text-accent" />;
}
