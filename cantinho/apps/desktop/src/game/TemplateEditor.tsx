// O modelo de ficha da campanha. O rascunho vale enquanto o editor está aberto; o Rust limpa o que vier.
import { ArrowDown, ArrowLeft, ArrowUp, BookOpen, ChevronDown, Download, Plus, Save, Trash2 } from "lucide-react";
import { useState } from "react";
import { core, newId, type Run } from "../core/api";
import type { Category, Command, FieldType, SheetField, View } from "../core/types";
import { Button, IconButton } from "../ui/Button";
import { Check } from "../ui/Check";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { Select } from "../ui/Select";
import { CATEGORIES, CATEGORY_ICONS } from "./categories";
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
  const [expanded, setExpanded] = useState<string>();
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
  const add = (category: Category) => {
    const id = newId();
    edit(() => setFields((all) => [...all, { id, category, type: "text", label: "Novo campo" }]));
    setExpanded(id);
  };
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
    <Field label={label} type="number" className="w-full font-mono" value={field[key] ?? ""} onChange={(e) => change(field.id, { [key]: e.target.value === "" ? undefined : Number(e.target.value) })} />
  );

  return (
    <div className="flex flex-col gap-5">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <Button tone="ghost" className="-ml-2" onClick={() => (dirty ? setLeaving(true) : onClose())}>
          <ArrowLeft size={15} /> Voltar
        </Button>
        <h3 className="text-lg">Modelo da ficha</h3>
      </div>
      <details className="group panel-block bg-linear-to-br from-selected/60 to-surface">
        <summary className="flex cursor-pointer items-center gap-3 rounded-control">
          <BookOpen size={21} className="shrink-0 text-accent" />
          <span className="min-w-0 flex-1">
            <span className="block font-display text-base font-semibold">Modelos prontos</span>
            <span className="block truncate text-body-sm text-ink-dim" title={view.template.systemName}>Em uso · {view.template.systemName}</span>
          </span>
          <ChevronDown size={16} className="shrink-0 text-accent group-open:rotate-180" />
        </summary>
        <div className="mt-3 flex flex-col gap-3 border-t border-line pt-3">
          {chosen && (
            <>
              <Select label="Sistema" value={chosen.id} options={Object.fromEntries(presets.map((p) => [p.id, p.name]))} onChange={setPreset} />
              <p className="text-body-sm text-ink-dim">{chosen.description}</p>
              <Button tone="soft" onClick={() => setAsking({ title: `Aplicar “${chosen.name}”?`, command: { type: "apply_preset", preset: chosen.id } })}>Aplicar à campanha</Button>
            </>
          )}
          <Field
            label="Importar modelo (JSON)"
            type="file"
            className="h-auto!"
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
        </div>
      </details>

      <Field label="Nome do modelo" value={name} maxLength={120} onChange={(e) => edit(() => setName(e.target.value))} />
      {(Object.keys(CATEGORIES) as Category[]).map((category) => {
        const Icon = CATEGORY_ICONS[category];
        const group = fields.filter((field) => field.category === category);
        return (
          <section key={category} className="flex flex-col gap-1.5">
            <h3 className="section-title mb-1"><Icon size={17} />{CATEGORIES[category]}</h3>
            {group.map((field, index) => (
              <article key={field.id} className={`scroll-mb-20 rounded-card border bg-surface-elevated/50 ${expanded === field.id ? "border-accent/55" : "border-line/70"}`}>
                <button
                  type="button"
                  className="flex w-full cursor-pointer items-center gap-2 rounded-card px-3 py-2.5 text-left hover:bg-surface-hover"
                  aria-expanded={expanded === field.id}
                  onClick={() => setExpanded(expanded === field.id ? undefined : field.id)}
                >
                  <span className="min-w-0 flex-1 truncate font-medium" title={field.label}>{field.label.trim() || <span className="text-danger">Sem rótulo</span>}</span>
                  <span className="text-xs text-ink-dim">{TYPES[field.type]}</span>
                  <ChevronDown size={15} className={`shrink-0 text-accent ${expanded === field.id ? "rotate-180" : ""}`} />
                </button>
                {expanded === field.id && (
                  <div className="flex flex-col gap-3 border-t border-line p-3">
                    <Field label="Rótulo" value={field.label} maxLength={100} onChange={(e) => change(field.id, { label: e.target.value })} />
                    <Select label="Tipo" value={field.type} options={TYPES} onChange={(type) => change(field.id, { type, defaultValue: undefined, defaultMax: undefined })} />
                    <Field label="Ajuda" value={field.placeholder ?? ""} maxLength={240} onChange={(e) => change(field.id, { placeholder: e.target.value })} />
                    {(field.type === "number" || field.type === "counter" || field.type === "status") && (
                      <div className="grid grid-cols-2 gap-2">
                        <Field label="Inicial" type="number" className="w-full font-mono" value={Number(field.defaultValue ?? 0)} onChange={(e) => change(field.id, { defaultValue: Number(e.target.value) })} />
                        {field.type === "status" && limit(field, "defaultMax", "Máximo inicial")}
                        {limit(field, "min", "Mínimo")}
                        {limit(field, "max", "Máximo")}
                      </div>
                    )}
                    {field.type === "checkbox" && <Check label="Marcada por padrão" checked={field.defaultValue === true} onChange={(on) => change(field.id, { defaultValue: on })} />}
                    {category === "skills" && <Field label="Fórmula" value={field.formula ?? ""} maxLength={500} onChange={(e) => change(field.id, { formula: e.target.value })} />}
                    <div className="flex items-center gap-1">
                      <IconButton label={`Subir ${field.label}`} disabled={!index} onClick={() => move(field.id, -1)}>
                        <ArrowUp size={16} />
                      </IconButton>
                      <IconButton label={`Descer ${field.label}`} disabled={index === group.length - 1} onClick={() => move(field.id, 1)}>
                        <ArrowDown size={16} />
                      </IconButton>
                      <IconButton danger className="ml-auto" label={`Tirar ${field.label}`} onClick={() => edit(() => setFields((all) => all.filter((f) => f.id !== field.id)))}>
                        <Trash2 size={16} />
                      </IconButton>
                    </div>
                  </div>
                )}
              </article>
            ))}
            <Button tone="ghost" aria-label={`Adicionar campo em ${CATEGORIES[category]}`} className="scroll-mb-20 border border-dashed border-line text-accent" onClick={() => add(category)}>
              <Plus size={15} /> Adicionar campo
            </Button>
          </section>
        );
      })}
      <p className="text-body-sm text-ink-faint">O que já foi preenchido continua guardado e volta se o campo voltar.</p>
      <div className="sticky -bottom-4 z-10 -mx-4 -mb-4 flex flex-col gap-2 border-t border-line bg-surface px-4 py-4">
        {fields.some((f) => !f.label.trim()) && <p className="text-danger">Todo campo precisa de um rótulo.</p>}
        <Button
          tone="primary"
          className="justify-center"
          disabled={!dirty || fields.some((f) => !f.label.trim())}
          onClick={() => void send({ type: "set_template", template: { name, fields } }).then((saved) => saved && setDirty(false))}
        >
          <Save size={16} /> Salvar modelo
        </Button>
      </div>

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
