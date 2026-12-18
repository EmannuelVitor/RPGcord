import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import type { Run } from "../core/api";
import type { Grant } from "./Invites";

export type Provider = "google" | "discord";
export type Profile = { id: string; name: string; avatar_url: string | null };
export type AccountState =
  | { state: "unavailable" }
  | { state: "signed_out" }
  | { state: "waiting" }
  | { state: "signed_in"; profile: Profile; access: Grant };

export function useAccount(run: Run) {
  const [account, setAccount] = useState<AccountState>();
  const [failure, setFailure] = useState<string>();

  const refresh = useCallback(() => void invoke<AccountState>("account_state").then(setAccount), []);

  useEffect(() => {
    refresh();
    const stops = [listen("account-changed", refresh), listen<string>("account-error", (event) => setFailure(event.payload))];
    return () => stops.forEach((stop) => void stop.then((unlisten) => unlisten()));
  }, [refresh]);

  const act = useCallback(
    async (command: string, args?: Record<string, unknown>) => {
      setFailure(undefined);
      await run(() => invoke(command, args));
      refresh();
    },
    [run, refresh],
  );

  return {
    account,
    failure,
    signIn: (provider: Provider) => act("sign_in", { provider }),
    cancel: () => act("cancel_sign_in"),
    signOut: () => act("sign_out"),
    redeem: (code: string) => act("redeem_invite", { code }),
    remove: () => act("delete_account"),
  };
}

export type AccountApi = ReturnType<typeof useAccount>;
