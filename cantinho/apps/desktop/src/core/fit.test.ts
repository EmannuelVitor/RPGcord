import { describe, expect, it } from "vitest";
import { firstThatFits } from "./fit";

describe("imagem grande demais", () => {
  it("tenta menor até o Rust aceitar", async () => {
    const tried: number[] = [];
    const result = await firstThatFits([3, 2, 1], async (n) => {
      tried.push(n);
      if (n > 2) throw "full";
      return n;
    });
    expect([result, tried]).toEqual([2, [3, 2]]);
  });

  it("avisa quando nem a menor cabe, e não insiste em outro erro", async () => {
    await expect(firstThatFits([2, 1], () => Promise.reject("full"))).rejects.toBe("image_full");
    await expect(firstThatFits([2, 1], () => Promise.reject("storage"))).rejects.toBe("storage");
  });
});
