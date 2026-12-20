import { Pause, Play, Square } from "lucide-react";
import { type FormEvent, useState } from "react";
import { core, type Run } from "../core/api";
import type { View } from "../core/types";
import { isGm } from "../map/pieces";
import { Button } from "../ui/Button";
import { Empty } from "../ui/Empty";
import { Field } from "../ui/Field";
import { videoId } from "./music";

export function MusicPanel({ view, run }: { view: View; run: Run }) {
  const [link, setLink] = useState("");
  const { video = "", playing = false } = view.music ?? {};
  const found = videoId(link);
  const set = (next: string, play: boolean) => run(() => core.execute(view.campaign, { type: "set_music", video: next, playing: play }));

  if (!isGm(view)) {
    return <Empty>{video ? "O mestre escolhe a trilha. O volume e a pausa do seu lado ficam no tocador." : "O mestre ainda não pôs música."}</Empty>;
  }

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (found && (await set(found, true))) setLink("");
  };

  return (
    <div className="flex flex-col gap-4">
      <form onSubmit={(e) => void submit(e)} className="flex flex-col gap-2">
        <Field label="Link do YouTube" value={link} placeholder="https://youtu.be/…" onChange={(e) => setLink(e.target.value)} />
        {link && !found && <p className="text-body-sm text-warn">Cole o link de um vídeo do YouTube.</p>}
        <Button type="submit" tone="primary" disabled={!found}><Play size={16} /> Tocar para a mesa</Button>
      </form>
      {video && (
        <div className="flex gap-2">
          <Button className="grow" onClick={() => void set(video, !playing)}>
            {playing ? <><Pause size={16} /> Pausar</> : <><Play size={16} /> Continuar</>}
          </Button>
          <Button tone="ghost" onClick={() => void set("", false)}><Square size={16} /> Parar</Button>
        </div>
      )}
    </div>
  );
}
