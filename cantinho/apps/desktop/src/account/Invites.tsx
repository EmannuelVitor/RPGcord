import { invoke } from "@tauri-apps/api/core";
import { Copy, UserPlus } from "lucide-react";
import { useEffect, useState } from "react";
import { message } from "../core/errors";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";

export type Grant = { allowed: boolean; can_invite: boolean; admin: boolean };
type Person = { account: string; name: string; can_invite: boolean; admin: boolean };

/** Convites do app: quem pode gera; o super admin também escolhe quem pode. */
export function Invites({ access }: { access: Grant }) {
  const [code, setCode] = useState<string>();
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

  useEffect(() => {
    if (access.admin) load();
  }, [access.admin]);

  if (!access.can_invite) return null;
  return (
    <div className="flex flex-col gap-2">
      <Button onClick={() => void ask<string>("new_app_invite").then(setCode, () => {})}>
        <UserPlus size={16} /> Gerar convite
      </Button>
      {code && (
        <>
          <Field
            label="Convite para uma pessoa"
            className="font-mono"
            readOnly
            value={code}
            onFocus={(e) => e.target.select()}
            after={
              <Button onClick={() => void navigator.clipboard.writeText(code)}>
                <Copy size={14} /> Copiar
              </Button>
            }
          />
          <p className="text-body-sm text-ink-faint">Vale uma vez. Para outra pessoa, gere outro.</p>
        </>
      )}
      {access.admin && people.length > 0 && (
        <fieldset className="flex max-h-48 flex-col gap-1 overflow-y-auto">
          <legend className="text-body-sm text-ink-dim">Quem pode convidar</legend>
          {people.map((who) => (
            <label key={who.account} className="flex items-center gap-2">
              <input
                type="checkbox"
                checked={who.can_invite}
                disabled={who.admin}
                onChange={(e) => void ask("set_can_invite", { accountId: who.account, allow: e.target.checked }).then(load, () => {})}
                className="accent-(--color-accent)"
              />
              <span className="truncate">{who.name}</span>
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
