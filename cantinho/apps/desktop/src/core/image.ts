// As imagens do mapa: reduzidas antes de ir ao Rust, e lidas dele uma vez por conteúdo.
import { useEffect, useState } from "react";
import { core } from "./api";
import { firstThatFits } from "./fit";

/** Da melhor para a menor; quem diz se cabe é o Rust. */
const SIZES = [
  { side: 4096, quality: 0.85 },
  { side: 4096, quality: 0.7 },
  { side: 3072, quality: 0.7 },
  { side: 2048, quality: 0.7 },
];

async function encode(bitmap: ImageBitmap, { side, quality }: (typeof SIZES)[number]) {
  const scale = Math.min(1, side / Math.max(bitmap.width, bitmap.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(bitmap.width * scale));
  canvas.height = Math.max(1, Math.round(bitmap.height * scale));
  canvas.getContext("2d")!.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, "image/webp", quality));
  if (!blob) throw "invalid";
  return { bytes: new Uint8Array(await blob.arrayBuffer()), width: canvas.width, height: canvas.height };
}

/** Reduz o arquivo para WebP, guarda no Rust e devolve a referência para pôr num comando. */
export async function upload(file: File) {
  const bitmap = await createImageBitmap(file).catch(() => Promise.reject("invalid"));
  return firstThatFits(SIZES, async (size) => {
    const { bytes, width, height } = await encode(bitmap, size);
    return core.addImage(bytes, width, height);
  }).finally(() => bitmap.close());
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
