import { describe, expect, it } from "vitest";
import { embedUrl, videoId } from "./music";

describe("música", () => {
  it("aceita só links do YouTube", () => {
    for (const link of ["https://youtu.be/dQw4w9WgXcQ", "youtube.com/watch?v=dQw4w9WgXcQ&t=3", "https://music.youtube.com/watch?v=dQw4w9WgXcQ", "https://www.youtube.com/shorts/dQw4w9WgXcQ"])
      expect(videoId(link)).toBe("dQw4w9WgXcQ");
    for (const link of ["", "https://exemplo.com/watch?v=dQw4w9WgXcQ", "youtube.com/watch?v=curto", "nada disso"]) expect(videoId(link)).toBeUndefined();
  });
  it("entra no ponto em que a mesa está", () => {
    const music = { video: "dQw4w9WgXcQ", playing: true, position: 10, since: 1000 };
    expect(embedUrl(music, 6000)).toContain("start=15&autoplay=1");
    expect(embedUrl({ ...music, playing: false }, 6000)).toContain("start=10&autoplay=0");
  });
});
