import { expect, test } from "vitest";
import { message } from "./errors";

const codes = ["not_member", "forbidden", "not_found", "invalid", "full", "protocol", "storage",
  "io", "busy", "handshake", "wrong_master", "rejected", "exists"];

test("cada código tem um texto próprio", () => {
  const texts = codes.map(message);
  expect(texts).not.toContain("Algo deu errado.");
  expect(new Set(texts).size).toBe(codes.length);
});

test("um código desconhecido não aparece cru", () => {
  expect(message("xyz")).toBe("Algo deu errado.");
  expect(message("constructor")).toBe("Algo deu errado.");
});
