import { useState } from "react";
import { core, type Run } from "../core/api";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";

export function Welcome({ run }: { run: Run }) {
  const [name, setName] = useState("");
  return (
    <main className="mx-auto flex min-h-screen max-w-sm flex-col justify-center gap-4 p-6">
      <h1 className="text-2xl">Cantinho do RPG da Yoru</h1>
      <form
        className="flex flex-col gap-3"
        onSubmit={(event) => {
          event.preventDefault();
          void run(() => core.setName(name));
        }}
      >
        <Field label="Como você quer ser chamado na mesa?" value={name} maxLength={80} autoFocus onChange={(e) => setName(e.target.value)} />
        <Button type="submit" tone="primary" disabled={!name.trim()}>
          Começar
        </Button>
      </form>
    </main>
  );
}
