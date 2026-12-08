// Os cenários sobre o mapa: baús, armadilhas, móveis.
import { Eye, EyeOff, Lock, Pencil, Plus, Trash2, Unlock } from "lucide-react";
import { useState } from "react";
import { core, newId, type Run } from "../core/api";
import { upload } from "../core/image";
import type { Asset, AssetKind, View } from "../core/types";
import { Button } from "../ui/Button";
import { Check } from "../ui/Check";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { Select } from "../ui/Select";

const KINDS: Record<AssetKind, string> = { scenery: "Cenário", loot: "Tesouro", trap: "Armadilha", other: "Outro" };

const blank = (): Asset => ({ id: newId(), name: "", image: null, kind: "scenery", x: 50, y: 50, width: 12, rotation: 0, layer: 1, hidden: false, fog_affected: true, locked: false });

export function AssetsSection({ view, run }: { view: View; run: Run }) {
  const [editing, setEditing] = useState<Asset>();
  const [removing, setRemoving] = useState<Asset>();
  const [file, setFile] = useState<File>();
  const assets = Object.values(view.assets).sort((a, b) => a.layer - b.layer);
  const save = (asset: Asset) => run(() => core.execute(view.campaign, { type: "save_asset", asset }));
  const set = (change: Partial<Asset>) => setEditing((now) => now && { ...now, ...change });
  const edit = (asset: Asset) => {
    setFile(undefined);
    setEditing(asset);
  };
  const confirm = async (asset: Asset) => {
    const done = await run(async () => {
      const image = file ? await upload(file) : asset.image;
      await core.execute(view.campaign, { type: "save_asset", asset: { ...asset, image } });
    });
    if (done) setEditing(undefined);
  };

  return (
    <section className="flex flex-col gap-2">
      <h3 className="text-heading">Cenários</h3>
      {assets.map((asset) => (
        <div key={asset.id} className="flex items-center gap-1">
          <span className="min-w-0 flex-1 truncate">{asset.name}</span>
          <div className="joined">
            <Button aria-label={`${asset.hidden ? "Mostrar" : "Ocultar"} ${asset.name}`} onClick={() => void save({ ...asset, hidden: !asset.hidden })}>
              {asset.hidden ? <EyeOff size={14} /> : <Eye size={14} />}
            </Button>
            <Button aria-label={`${asset.locked ? "Destravar" : "Travar"} ${asset.name}`} onClick={() => void save({ ...asset, locked: !asset.locked })}>
              {asset.locked ? <Lock size={14} /> : <Unlock size={14} />}
            </Button>
            <Button aria-label={`Editar ${asset.name}`} onClick={() => edit(asset)}>
              <Pencil size={14} />
            </Button>
            <Button aria-label={`Apagar ${asset.name}`} onClick={() => setRemoving(asset)}>
              <Trash2 size={14} />
            </Button>
          </div>
        </div>
      ))}
      <Button onClick={() => edit(blank())}>
        <Plus size={14} /> Novo cenário
      </Button>
      {editing && (
        <Dialog title={view.assets[editing.id] ? "Editar cenário" : "Novo cenário"} confirm="Salvar" onCancel={() => setEditing(undefined)} onConfirm={() => void confirm(editing)}>
          <Field label="Nome" value={editing.name} maxLength={100} required autoFocus onChange={(e) => set({ name: e.target.value })} />
          <Select label="Tipo" value={editing.kind} options={KINDS} onChange={(kind) => set({ kind })} />
          <Field label={editing.image ? "Trocar a imagem" : "Imagem (opcional)"} type="file" accept="image/*" onChange={(e) => setFile(e.target.files?.[0])} />
          <div className="grid grid-cols-3 gap-2">
            <Field label="Largura (%)" type="number" min={2} max={60} value={editing.width} onChange={(e) => set({ width: +e.target.value })} />
            <Field label="Rotação" type="number" min={-180} max={180} value={editing.rotation} onChange={(e) => set({ rotation: +e.target.value })} />
            <Field label="Camada" type="number" min={0} max={20} step={1} value={editing.layer} onChange={(e) => set({ layer: Math.round(+e.target.value) })} />
          </div>
          <Check label="Ocultar sob a névoa" checked={editing.fog_affected} onChange={(fog_affected) => set({ fog_affected })} />
        </Dialog>
      )}
      {removing && (
        <Dialog
          title={`Apagar “${removing.name}”?`}
          confirm="Apagar"
          tone="danger"
          onCancel={() => setRemoving(undefined)}
          onConfirm={() => {
            setRemoving(undefined);
            void run(() => core.execute(view.campaign, { type: "delete_asset", id: removing.id }));
          }}
        >
          <p>O cenário sai do mapa.</p>
        </Dialog>
      )}
    </section>
  );
}
