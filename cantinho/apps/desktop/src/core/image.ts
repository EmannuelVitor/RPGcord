// As imagens do mapa: reduzidas antes de ir ao Rust, e lidas dele uma vez por conteúdo.
import { useEffect, useState } from "react";
import { core } from "./api";

const MAX_SIDE = 4096;

/** Converte o arquivo escolhido em WebP de lado limitado; quem recusa o resto é o Rust. */
export async function shrink(file: File) {
  const bitmap = await createImageBitmap(file).catch(() => Promise.reject("invalid"));
  const scale = Math.min(1, MAX_SIDE / Math.max(bitmap.width, bitmap.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(bitmap.width * scale));
  canvas.height = Math.max(1, Math.round(bitmap.height * scale));
  canvas.getContext("2d")!.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, "image/webp", 0.85));
  if (!blob) throw "invalid";
  return { bytes: new Uint8Array(await blob.arrayBuffer()), width: canvas.width, height: canvas.height };
}

/** Reduz, guarda no Rust e devolve a referência para pôr num comando. */
export async function upload(file: File) {
  const { bytes, width, height } = await shrink(file);
  return core.addImage(bytes, width, height);
}

const urls = new Map<string, string>();
const loading = new Map<string, Promise<string | undefined>>();

function load(hash: string) {
  let pending = loading.get(hash);
  if (!pending) {
    pending = core
      .image(hash)
      .then((bytes) => {
        if (!bytes.byteLength) return undefined;
        const url = URL.createObjectURL(new Blob([bytes], { type: "image/webp" }));
        urls.set(hash, url);
        return url;
      })
      .finally(() => loading.delete(hash));
    loading.set(hash, pending);
  }
  return pending;
}

/** A URL da imagem, quando este aparelho já a tiver. Enquanto faltar, tenta de novo a cada desenho. */
export function useImage(hash: string | undefined) {
  const [, redraw] = useState<string>();
  useEffect(() => {
    if (hash && !urls.has(hash)) void load(hash).then((url) => url && redraw(url));
  });
  return hash ? urls.get(hash) : undefined;
}
