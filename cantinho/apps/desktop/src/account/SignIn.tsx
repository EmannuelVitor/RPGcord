import { Button } from "../ui/Button";
import type { AccountApi } from "./api";

export function SignIn({ api }: { api: AccountApi }) {
  return (
    <div className="flex flex-col gap-2">
      <Button tone="primary" onClick={() => void api.signIn("google")}>
        Entrar com Google
      </Button>
      <Button tone="soft" onClick={() => void api.signIn("discord")}>
        Entrar com Discord
      </Button>
    </div>
  );
}
