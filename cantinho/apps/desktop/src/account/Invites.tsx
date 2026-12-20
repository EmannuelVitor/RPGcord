import { invoke } from "@tauri-apps/api/core";
import { UserPlus } from "lucide-react";
import { useEffect, useState } from "react";
import { message } from "../core/errors";
import { Button } from "../ui/Button";
import { InviteCode } from "../ui/InviteCode";

export type Grant = { allowed: boolean; can_invite: boolean; admin: boolean };
type Person = { account: string; name: string; can_invite: boolean; admin: boolean };

/** Convites do app: quem pode gera; o super admin também escolhe quem pode. */
export function Invites({ access }: { access: Grant }) {
  const [code, setCode] = useState<string>();
  const [creating, setCreating] = useState(false);
  const [people, setPeople] = useState<Person[]>([]);
  const [failure, setFailure] = useState<string>();
  const ask = <T,>(command: string, args?: Record<string, unknown>) => {
    setFailure(undefined);
    return invoke<T>(command, args).catch((code) => {
      setFailure(String(code));
      throw code;
    });
  };
  const load = () => void ask<Person[]>("people").then(setPeople, () => {});
  const create = async () => {
    setCreating(true);
    await ask<string>("new_app_invite").then(setCode, () => {});
    setCreating(false);
  };

  useEffect(() => {
    if (access.admin) load();
  }, [access.admin]);

  if (!access.can_invite) return null;
  return (
    <div className="flex flex-col gap-4">
      <section className="panel-block flex flex-col gap-3">
        <h3 className="section-title"><UserPlus size={17} /> Acesso ao Cantinho</h3>
        <p className="text-body-sm text-ink-dim">Cada convite libera uma conta. Para jogar, a pessoa também precisa do código da mesa.</p>
        {code && <InviteCode key={code} label="Código de acesso" code={code} />}
        <Button tone={code ? "soft" : "primary"} disabled={creating} onClick={() => void create()}>
          {creating ? "Gerando…" : code ? "Gerar outro convite" : "Gerar convite"}
        </Button>
      </section>
      {access.admin && people.length > 0 && (
        <fieldset className="flex max-h-44 min-w-0 flex-col overflow-y-auto">
          <legend className="mb-1 text-body-sm font-medium text-ink-dim">Quem pode convidar</legend>
          {people.map((who) => (
            <label key={who.account} className="flex cursor-pointer items-center gap-2.5 rounded-control px-2 py-2 hover:bg-surface-elevated">
              <span aria-hidden className="grid size-7 place-content-center rounded-full bg-accent-soft text-xs font-semibold text-accent">{who.name.slice(0, 1).toUpperCase()}</span>
              <input
                type="checkbox"
                checked={who.can_invite}
                disabled={who.admin}
                onChange={(e) => void ask("set_can_invite", { accountId: who.account, allow: e.target.checked }).then(load, () => {})}
                role="switch" className="order-last h-5! w-9! shrink-0 appearance-none rounded-full bg-surface-hover p-[3px] transition before:block before:size-3.5 before:rounded-full before:bg-white before:transition-transform checked:bg-accent-deep checked:before:translate-x-4 disabled:cursor-default disabled:opacity-50"
              />
              <span className="min-w-0 flex-1 truncate" title={who.name}>{who.name}</span>
              {who.admin && <span className="text-body-sm text-accent">Admin</span>}
            </label>
          ))}
        </fieldset>
      )}
      {failure && (
        <p role="alert" className="text-body-sm text-danger">
          {message(failure)}
        </p>
      )}
    </div>
  );
}
