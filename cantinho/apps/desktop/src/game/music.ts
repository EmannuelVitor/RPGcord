import type { View } from "../core/types";

type Music = NonNullable<View["music"]>;

/** O código de 11 caracteres de um link do YouTube, ou nada. */
export function videoId(link: string) {
  try {
    const url = new URL(/^https?:\/\//i.test(link.trim()) ? link.trim() : `https://${link.trim()}`);
    const host = url.hostname.replace(/^(www|m|music)\./, "");
    const [first, second] = url.pathname.split("/").filter(Boolean);
    const found =
      host === "youtu.be" ? first
      : host === "youtube.com" || host === "youtube-nocookie.com"
        ? (url.searchParams.get("v") ?? (["embed", "shorts", "live"].includes(first) ? second : undefined))
        : undefined;
    return found && /^[\w-]{11}$/.test(found) ? found : undefined;
  } catch {
    return undefined;
  }
}

/** O endereço do tocador, já no ponto em que a mesa está. */
export function embedUrl({ video, playing, position, since }: Music, now = Date.now()) {
  const start = position + (playing ? Math.max(0, Math.floor((now - since) / 1000)) : 0);
  return `https://www.youtube-nocookie.com/embed/${video}?start=${start}&autoplay=${playing ? 1 : 0}&playsinline=1&rel=0`;
}
