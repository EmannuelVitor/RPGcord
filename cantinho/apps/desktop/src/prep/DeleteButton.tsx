import { Trash2 } from "lucide-react";
import { useState } from "react";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";

export function DeleteButton({ label, name, onConfirm }: { label: string; name: string; onConfirm: () => void }) {
  const [asking, setAsking] = useState(false);
  return (
    <>
      <Button tone="ghost" className="self-start text-danger hover:bg-danger-soft hover:text-danger" onClick={() => setAsking(true)}>
        <Trash2 size={14} /> {label}
      </Button>
      {asking && (
        <Dialog
          title={`Apagar “${name}”?`}
          confirm="Apagar"
          tone="danger"
          onCancel={() => setAsking(false)}
          onConfirm={() => {
            setAsking(false);
            onConfirm();
          }}
        >
          <p>Não dá para desfazer.</p>
        </Dialog>
      )}
    </>
  );
}
