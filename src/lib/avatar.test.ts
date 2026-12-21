import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const manifestUrl = new URL("../assets/nextrap/v1/manifest.json", import.meta.url);
const assetDir = new URL("../assets/nextrap/v1/", import.meta.url);

describe("nextrap manifest", () => {
  it("has a hash matching every asset file", () => {
    const manifest = JSON.parse(readFileSync(fileURLToPath(manifestUrl), "utf8"));
    const entries = [...manifest.frames, ...manifest.mouths];

    for (const entry of entries) {
      const bytes = readFileSync(fileURLToPath(new URL(entry.file, assetDir)));
      const hash = createHash("sha256").update(bytes).digest("hex");
      expect(hash).toBe(entry.sha256);
    }
  });
});
