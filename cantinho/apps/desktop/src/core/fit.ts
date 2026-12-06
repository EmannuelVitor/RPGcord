/** Tenta cada opção em ordem enquanto o Rust responder que não cabe. */
export async function firstThatFits<Option, Result>(options: readonly Option[], attempt: (option: Option) => Promise<Result>) {
  for (const option of options) {
    try {
      return await attempt(option);
    } catch (code) {
      if (code !== "full") throw code;
    }
  }
  throw "image_full";
}
