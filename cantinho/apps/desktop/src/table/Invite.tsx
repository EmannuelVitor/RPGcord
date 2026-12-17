import { Copy, RefreshCw, UserPlus } from "lucide-react";
import { useEffect, useState } from "react";
import { core, type Run } from "../core/api";
import type { Blocked, CampaignId } from "../core/types";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";

/** O convite da mesa pela internet e quem o mestre bloqueou. */
export function Invite({ campaign, members, run }: { campaign: CampaignId; members: number; run: Run }) {
  const [code, setCode] = useState<string>();
  const [blocked, setBlocked] = useState<Blocked[]>([]);
  const show = (fresh: boolean) => void run(async () => setCode(await core.invite(campaign, fresh)));
  const load = () => core.blocked(campaign).then(setBlocked, () => {});

  // quem entra ou sai da mesa pode ter mudado a lista
  useEffect(() => {
    void load();
  }, [campaign, members]);

  return (
    <>
      {code ? (
        <>
          <Field
            label="Código de convite"
            className="font-mono"
            readOnly
            value={code}
            onFocus={(e) => e.target.select()}
            after={
              <Button onClick={() => void run(() => navigator.clipboard.writeText(code))}>
                <Copy size={14} /> Copiar
              </Button>
            }
          />
          <Button className="self-start" onClick={() => show(true)}>
            <RefreshCw size={14} /> Gerar novo
          </Button>
          <p className="text-body-sm text-ink-faint">Ao gerar um novo, este para de valer. Quem já entrou continua.</p>
        </>
      ) : (
        <Button className="self-start" tone="primary" onClick={() => show(false)}>
          <UserPlus size={14} /> Convidar
        </Button>
      )}
      {blocked.length > 0 && (
        <div className="flex flex-col gap-1">
          <p className="text-body-sm text-ink-dim">Bloqueados</p>
          {blocked.map((who) => (
            <div key={who.account} className="flex items-center gap-2 rounded-control bg-surface-elevated px-2 py-1">
              <span className="min-w-0 flex-1 truncate">{who.name}</span>
              <Button onClick={() => void run(() => core.unblock(campaign, who.account)).then(load)}>Desbloquear</Button>
            </div>
          ))}
        </div>
      )}
    </>
  );
}
