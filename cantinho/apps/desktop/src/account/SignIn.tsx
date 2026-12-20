import { Button } from "../ui/Button";
import type { AccountApi } from "./api";

export function SignIn({ api }: { api: AccountApi }) {
  return (
    <div className="flex flex-col gap-3">
      <Button tone="primary" className="h-12 text-heading" onClick={() => void api.signIn("google")}>
        <svg width="19" height="19" viewBox="0 0 24 24" fill="currentColor" aria-hidden>
          <path d="M22 12.3c0-.8-.1-1.5-.2-2.1H12v4.1h5.6c-.6 2.7-2.7 4.2-5.6 4.2a6.5 6.5 0 1 1 4.4-11.3l3-3A10.7 10.7 0 1 0 12 22.7c6.2 0 10-4.4 10-10.4Z" />
        </svg>
        Entrar com Google
      </Button>
      <Button tone="quiet" className="h-12 border border-line text-heading" onClick={() => void api.signIn("discord")}>
        <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden>
          <path fillRule="evenodd" d="M4.4 5.1A18 18 0 0 1 9 3.6l.6 1.3q2.4-.4 4.8 0l.6-1.3a18 18 0 0 1 4.6 1.5Q23.2 10 23 17a16 16 0 0 1-5.8 3l-1.3-2 1.8-.9-.5-.5q-5.2 2.4-10.4 0l-.5.5 1.8.9-1.3 2A16 16 0 0 1 1 17Q.8 10 4.4 5.1M6.5 12.2a1.9 2.2 0 1 0 3.8 0 1.9 2.2 0 1 0-3.8 0m7.2 0a1.9 2.2 0 1 0 3.8 0 1.9 2.2 0 1 0-3.8 0" />
        </svg>
        Entrar com Discord
      </Button>
    </div>
  );
}
