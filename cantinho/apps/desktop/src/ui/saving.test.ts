import { afterEach, describe, expect, it, vi } from "vitest";
import { flush, save } from "./saving";

afterEach(() => vi.useRealTimers());

describe("a gravação dos campos", () => {
  it("avisa quando não gravou, para o rascunho ficar", async () => {
    expect(await save(async () => false)).toBe(false);
    expect(await save(async () => true)).toBe(true);
    expect(await save(() => undefined)).toBe(true);
  });

  it("ao fechar, espera o que está sendo gravado, mesmo que falhe", async () => {
    let written = false;
    void save(() => new Promise((done) => setTimeout(done, 20)).then(() => (written = true)));
    void save(() => Promise.reject("storage")).catch(() => {});
    await flush();
    expect(written).toBe(true);
  });

  it("não fica preso numa gravação que não termina", async () => {
    vi.useFakeTimers();
    void save(() => new Promise(() => {}));
    let closed = false;
    void flush(3000).then(() => (closed = true));
    await vi.advanceTimersByTimeAsync(2999);
    expect(closed).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(closed).toBe(true);
  });
});
