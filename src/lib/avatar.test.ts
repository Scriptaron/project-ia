import { describe, expect, it } from "vitest";
import { faceBottomPercent, frameFile, frameFor, lastAssistantFor, mouthFile, mouthFor, previewFor } from "./avatar";

describe("nextrap manifest", () => {
  it("resolves frame files from the manifest", () => {
    expect(frameFile("idle")).toBe("pose_idle.png");
    expect(frameFile("corrupted")).toBe("pose_corrupted.png");
  });

  it("resolves mouth files from the manifest", () => {
    expect(mouthFile("open")).toBe("mouth-layer-2.png");
  });

  it("exposes the face bottom bound for layout", () => {
    expect(faceBottomPercent()).toBe(68);
  });
});

describe("assistant speech", () => {
  it("uses the last assistant line, ignoring user lines", () => {
    expect(
      lastAssistantFor([
        { role: "assistant", text: "Oi." },
        { role: "user", text: "oi" },
        { role: "assistant", text: "Olá!" },
      ])
    ).toBe("Olá!");
  });

  it("is empty when only the user has spoken", () => {
    expect(lastAssistantFor([{ role: "user", text: "oi" }])).toBe("");
  });
});

describe("glyph preview", () => {
  it("is empty when there are no lines", () => {
    expect(previewFor([])).toBe("");
  });

  it("uses the last non-empty line", () => {
    expect(
      previewFor([
        { role: "assistant", text: "Estou aqui." },
        { role: "user", text: "oi" },
        { role: "assistant", text: "Olá!" },
      ])
    ).toBe("Olá!");
  });

  it("truncates long lines", () => {
    const long = "a".repeat(80);
    expect(previewFor([{ role: "assistant", text: long }])).toBe(
      `${"a".repeat(61)}...`
    );
  });
});

describe("nextrap states", () => {
  it("idle uses the neutral frame", () => {
    expect(frameFor("idle")).toBe("idle");
  });

  it("listening uses the happy frame", () => {
    expect(frameFor("listening")).toBe("happy");
  });

  it("speaking keeps the neutral base for the mouth overlay", () => {
    expect(frameFor("speaking")).toBe("idle");
  });

  it("error uses the corrupted frame", () => {
    expect(frameFor("error")).toBe("corrupted");
  });

  it("mouth level follows token progress", () => {
    expect(mouthFor(0)).toBe("closed");
    expect(mouthFor(0.5)).toBe("mid");
    expect(mouthFor(1)).toBe("open");
  });
});
