import { fireEvent, render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { CharacterSheet } from "../components/CharacterSheet";
import { DEFAULT_SHEET_TEMPLATE } from "../lib/sheet-template";
import type { Character } from "../lib/types";

vi.mock("../lib/firebase", () => ({ auth: undefined }));

const blank = () => ({ id: "u", ownerId: "u", name: "", ancestry: "", characterClass: "", level: 1, hp: 10, maxHp: 10, armorClass: 10, attributes: { forca: 10, destreza: 10, constituicao: 10, inteligencia: 10, sabedoria: 10, carisma: 10 }, skills: [], inventory: "" }) as Character;

describe("ficha em preenchimento", () => {
  it("mantém o texto quando a mesma ficha chega de novo, e aceita a que mudou de fato", () => {
    const sheet = (character: Character) => <CharacterSheet campaignId="c" character={character} template={DEFAULT_SHEET_TEMPLATE} onSave={async () => {}} onClose={() => {}} />;
    const { container, rerender } = render(sheet(blank()));
    const input = () => container.querySelector<HTMLInputElement>('input:not([type="file"]):not([type="checkbox"])')!;
    fireEvent.change(input(), { target: { value: "Luz" } });
    rerender(sheet(blank()));
    expect(input().value).toBe("Luz");
    rerender(sheet({ ...blank(), name: "Milo" }));
    expect(input().value).toBe("Milo");
  });
});
