// O modelo de ficha da campanha. O rascunho vale enquanto o editor está aberto; o Rust limpa o que vier.
import { ArrowDown, ArrowLeft, ArrowUp, Download, Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import { core, newId, type Run } from "../core/api";
import type { Category, Command, FieldType, SheetField, View } from "../core/types";
import { Button } from "../ui/Button";
import { Check } from "../ui/Check";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { Select } from "../ui/Select";
import { CATEGORIES } from "./categories";
import { useCatalog } from "./useCatalog";

const TYPES: Record<FieldType, string> = {
  text: "Texto curto",
  number: "Número",
  status: "Barra de status",
  checkbox: "Caixa de seleção",
  counter: "Contador",
  richtext: "Texto longo",
};

type Asking = { title: string; command: Command };

export function TemplateEditor({ view, run, onClose }: { view: View; run: Run; onClose: () => void }) {
  const presets = useCatalog(run)?.presets ?? [];
  const [name, setName] = useState(view.template.name);
  const [fields, setFields] = useState(view.template.fields);
  const [preset, setPreset] = useState(view.template.systemId);
  const [asking, setAsking] = useState<Asking>();
  const [dirty, setDirty] = useState(false);
  const [leaving, setLeaving] = useState(false);
  const chosen = presets.find((p) => p.id === preset) ?? presets[0];
  const send = (command: Command) => run(() => core.execute(view.campaign, command));

  const edit = (action: () => void) => {
    setDirty(true);
    action();
  };
  const change = (id: string, patch: Partial<SheetField>) => edit(() => setFields((all) => all.map((f) => (f.id === id ? { ...f, ...patch } : f))));
  /** Troca de lugar com o vizinho da mesma categoria. */
  const move = (id: string, by: -1 | 1) =>
    edit(() => setFields((all) => {
      const from = all.findIndex((f) => f.id === id);
      let to = from + by;
      while (all[to] && all[to].category !== all[from].category) to += by;
      if (!all[to]) return all;
      const next = [...all];
      [next[from], next[to]] = [next[to], next[from]];
      return next;
    }));

  const importFile = async (file: File) => {
    let template: unknown;
    const read = await run(async () => {
      try {
        template = JSON.parse(await file.text());
      } catch {
        throw "invalid";
      }
    });
    if (read) setAsking({ title: `Importar “${file.name}”?`, command: { type: "set_template", template } });
  };

  const limit = (field: SheetField, key: "min" | "max" | "defaultMax", label: string) => (
    <Field label={label} type="number" value={field[key] ?? ""} onChange={(e) => change(field.id, { [key]: e.target.value === "" ? undefined : Number(e.target.value) })} />
  );

  return (
    <div className="flex flex-col gap-5">
      <Button className="self-start" onClick={() => (dirty ? setLeaving(true) : onClose())}>
        <ArrowLeft size={14} /> Voltar
      </Button>
      <section className="flex flex-col gap-2">
        <h3 className="text-heading">Modelos prontos</h3>
        <p className="text-ink-faint">Em uso: {view.template.systemName}</p>
        {chosen && (
          <>
            <Select label="Sistema" value={chosen.id} options={Object.fromEntries(presets.map((p) => [p.id, p.name]))} onChange={setPreset} />
            <p className="text-ink-dim">{chosen.description}</p>
            <Button onClick={() => setAsking({ title: `Aplicar “${chosen.name}”?`, command: { type: "apply_preset", preset: chosen.id } })}>Aplicar à campanha</Button>
          </>
        )}
        <Field
          label="Importar modelo (JSON)"
          type="file"
          accept=".json,application/json"
          onChange={(e) => {
            const file = e.target.files?.[0];
            e.target.value = "";
            if (file) void importFile(file);
          }}
        />
        <Button onClick={() => void run(() => core.exportTemplate(view.campaign))}>
          <Download size={14} /> Exportar o modelo salvo
        </Button>
      </section>

      <Field label="Nome do modelo" value={name} maxLength={120} onChange={(e) => edit(() => setName(e.target.value))} />
      {(Object.keys(CATEGORIES) as Category[]).map((category) => (
        <section key={category} className="flex flex-col gap-2">
          <h3 className="text-heading">{CATEGORIES[category]}</h3>
          {fields
            .filter((field) => field.category === category)
            .map((field) => (
              <article key={field.id} className="flex flex-col gap-2 rounded-card border border-line p-3">
                <Field label="Rótulo" value={field.label} maxLength={100} onChange={(e) => change(field.id, { label: e.target.value })} />
                <Select label="Tipo" value={field.type} options={TYPES} onChange={(type) => change(field.id, { type, defaultValue: undefined, defaultMax: undefined })} />
                <Field label="Ajuda" value={field.placeholder ?? ""} maxLength={240} onChange={(e) => change(field.id, { placeholder: e.target.value })} />
                {(field.type === "number" || field.type === "counter" || field.type === "status") && (
                  <div className="grid grid-cols-2 gap-2">
                    <Field label="Inicial" type="number" value={Number(field.defaultValue ?? 0)} onChange={(e) => change(field.id, { defaultValue: Number(e.target.value) })} />
                    {field.type === "status" && limit(field, "defaultMax", "Máximo inicial")}
                    {limit(field, "min", "Mínimo")}
                    {limit(field, "max", "Máximo")}
                  </div>
                )}
                {field.type === "checkbox" && <Check label="Marcada por padrão" checked={field.defaultValue === true} onChange={(on) => change(field.id, { defaultValue: on })} />}
                {category === "skills" && <Field label="Fórmula" value={field.formula ?? ""} maxLength={500} onChange={(e) => change(field.id, { formula: e.target.value })} />}
                <div className="joined self-start">
                  <Button aria-label={`Subir ${field.label}`} onClick={() => move(field.id, -1)}>
                    <ArrowUp size={14} />
                  </Button>
                  <Button aria-label={`Descer ${field.label}`} onClick={() => move(field.id, 1)}>
                    <ArrowDown size={14} />
                  </Button>
                  <Button aria-label={`Tirar ${field.label}`} onClick={() => edit(() => setFields((all) => all.filter((f) => f.id !== field.id)))}>
                    <Trash2 size={14} />
                  </Button>
                </div>
              </article>
            ))}
          <Button className="self-start" onClick={() => edit(() => setFields((all) => [...all, { id: newId(), category, type: "text", label: "Novo campo" }]))}>
            <Plus size={14} /> Campo
          </Button>
        </section>
      ))}
      <p className="text-ink-faint">O que já foi preenchido continua guardado e volta se o campo voltar.</p>
      {fields.some((f) => !f.label.trim()) && <p className="text-danger">Todo campo precisa de um rótulo.</p>}
      <Button
        tone="primary"
        className="justify-center"
        disabled={!dirty || fields.some((f) => !f.label.trim())}
        onClick={() => void send({ type: "set_template", template: { name, fields } }).then((saved) => saved && setDirty(false))}
      >
        Salvar modelo
      </Button>

      {leaving && (
        <Dialog title="Descartar as alterações?" confirm="Descartar" tone="danger" onCancel={() => setLeaving(false)} onConfirm={onClose}>
          <p>O que você mudou no modelo e não salvou será perdido.</p>
        </Dialog>
      )}
      {asking && (
        <Dialog
          title={asking.title}
          confirm="Substituir"
          tone="danger"
          onCancel={() => setAsking(undefined)}
          onConfirm={() => {
            setAsking(undefined);
            void send(asking.command);
          }}
        >
          <p>Os campos atuais da ficha serão substituídos.</p>
        </Dialog>
      )}
    </div>
  );
}
