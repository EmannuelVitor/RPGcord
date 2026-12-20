import { RefreshCw, ShieldBan, UserPlus } from "lucide-react";
import { useEffect, useState } from "react";
import { core, type Run } from "../core/api";
import type { Blocked, CampaignId } from "../core/types";
import { Button } from "../ui/Button";
import { InviteCode } from "../ui/InviteCode";

/** O convite da mesa pela internet e quem o mestre bloqueou. */
export function Invite({ campaign, members, run }: { campaign: CampaignId; members: number; run: Run }) {
  const [code, setCode] = useState<string>();
  const [blocked, setBlocked] = useState<Blocked[]>([]);
  const [creating, setCreating] = useState(false);
  const show = async (fresh: boolean) => {
    setCreating(true);
    await run(async () => setCode(await core.invite(campaign, fresh)));
    setCreating(false);
  };
  const load = () => core.blocked(campaign).then(setBlocked, () => {});

  // quem entra ou sai da mesa pode ter mudado a lista
  useEffect(() => {
    void load();
  }, [campaign, members]);

  return (
    <>
      {code ? (
        <div className="grid gap-2">
          <InviteCode key={code} label="Convite para esta mesa" code={code} />
          <Button tone="soft" disabled={creating} onClick={() => void show(true)}>
            <RefreshCw size={14} /> {creating ? "Gerando…" : "Gerar novo código"}
          </Button>
          <p className="text-body-sm text-ink-dim">Trocar o código invalida o anterior. Quem já entrou continua na mesa.</p>
        </div>
      ) : (
        <Button tone="primary" disabled={creating} onClick={() => void show(false)}>
          <UserPlus size={16} /> {creating ? "Aguarde…" : "Convidar"}
        </Button>
      )}
      {blocked.length > 0 && (
        <div className="grid gap-1.5">
          <h3 className="section-title"><ShieldBan size={16} /> Bloqueados</h3>
          {blocked.map((who) => (
            <div key={who.account} className="flex items-center gap-2 rounded-control bg-surface-elevated px-2 py-1">
              <span className="min-w-0 flex-1 truncate" title={who.name}>{who.name}</span>
              <Button className="text-body-sm" tone="soft" onClick={() => void run(() => core.unblock(campaign, who.account)).then(load)}>Desbloquear</Button>
            </div>
          ))}
        </div>
      )}
    </>
  );
}
