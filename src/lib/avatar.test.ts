import { describe, expect, it } from "vitest";
import { frameFor, mouthFor } from "./avatar";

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
