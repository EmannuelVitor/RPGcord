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
          <Dialog title="Entrar na sua conta" dismissOnly confirm="Fechar" onCancel={close} onConfirm={close}>
            <SignIn api={api} />
          </Dialog>
        )}
      </>
    );

  return (
    <>
      <Button onClick={() => setOpen(true)} aria-label="Minha conta" title="Minha conta" className="justify-start! gap-2.5! px-3">
        <Avatar profile={account.profile} /> Minha conta
      </Button>
      {open && !deleting && (
        <Dialog title="Minha conta" dismissOnly confirm="Fechar" onCancel={close} onConfirm={close}>
          <div className="flex flex-col gap-4">
            <div className="flex items-center gap-3">
              <div className="grid size-10 shrink-0 place-content-center rounded-full bg-selected"><Avatar profile={account.profile} /></div>
              <div className="min-w-0"><p className="truncate font-semibold">{account.profile.name}</p>
                <p className="text-xs text-ink-faint">{account.access.admin ? "Administrador" : "Conta conectada"}</p>
              </div>
            </div>
            <Invites access={account.access} />
            <div className="flex flex-wrap items-center justify-between gap-2 border-t border-line pt-3">
              <Button
                onClick={() => {
                  close();
                  void api.signOut();
                }}
              >
                <LogOut size={16} /> Sair
              </Button>
              <Button tone="ghost" className="text-danger!" onClick={() => setDeleting(true)}>
                <Trash2 size={16} /> Excluir conta
              </Button>
            </div>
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
