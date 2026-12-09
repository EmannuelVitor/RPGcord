import { useState } from "react";
import { core, type Run } from "../core/api";
import { BrandMark } from "../ui/BrandMark";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";

export function Welcome({ run }: { run: Run }) {
  const [name, setName] = useState("");
  return (
    <main className="flex min-h-screen items-center justify-center p-6">
      <form
        className="flex w-full max-w-sm flex-col gap-4 rounded-window border border-line bg-surface p-6"
        onSubmit={(event) => {
          event.preventDefault();
          void run(() => core.setName(name));
        }}
      >
        <div className="flex flex-col items-center gap-2 text-center">
          <BrandMark size={56} />
          <h1 className="text-2xl">Cantinho do RPG da Yoru</h1>
        </div>
        <Field label="Como você quer ser chamado na mesa?" value={name} maxLength={80} autoFocus onChange={(e) => setName(e.target.value)} />
        <Button type="submit" tone="primary" disabled={!name.trim()}>
          Começar
        </Button>
      </form>
    </main>
  );
}
