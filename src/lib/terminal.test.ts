import { describe, expect, it } from "vitest";
import { terminalState } from "./terminal";

describe("terminalState", () => {
  it("idle when nothing is happening", () => {
    expect(terminalState(false, false)).toBe("idle");
  });

  it("listening when the prompt has focus", () => {
    expect(terminalState(false, true)).toBe("listening");
  });

  it("speaking wins when busy even if the prompt has focus", () => {
    expect(terminalState(true, true)).toBe("speaking");
  });
});
