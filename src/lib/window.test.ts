import { beforeEach, describe, expect, it, vi } from "vitest";

const { setSize } = vi.hoisted(() => ({
  setSize: vi.fn(() => Promise.resolve()),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ setSize }),
  LogicalSize: class {
    constructor(
      public width: number,
      public height: number,
    ) {}
  },
}));

import { resizeFor } from "./window";

beforeEach(() => setSize.mockClear());

describe("window", () => {
  it("expands to the panel size", async () => {
    await resizeFor("panel");
    expect(setSize).toHaveBeenCalledWith(
      expect.objectContaining({ width: 420, height: 520 }),
    );
  });

  it("shrinks back to the glyph size", async () => {
    await resizeFor("glyph");
    expect(setSize).toHaveBeenCalledWith(
      expect.objectContaining({ width: 220, height: 260 }),
    );
  });
});
