import { describe, expect, it } from "vitest";
import {
  bubbleTextFor,
  faceBottomPercent,
  frameFile,
  frameFor,
  frameForVariant,
  lastAssistantFor,
  mouthCenterPercent,
  mouthFile,
  mouthFor,
  pickDesktopPose,
  previewFor,
  resolveAvatarState,
  DESKTOP_POSES,
} from "./avatar";

// ── manifesto v0 ─────────────────────────────────────────────────────────────

describe("nextrap manifest (v0)", () => {
  it("resolves frame files from the manifest", () => {
    expect(frameFile("idle")).toBe("pose_idle.png");
    expect(frameFile("concerned")).toBe("pose_concerned.png");
    expect(frameFile("blink_half")).toBe("idle-blink_half.png");
    expect(frameFile("look_left")).toBe("idle-look_left.png");
    expect(frameFile("sit_floor")).toBe("pose_sit_floor.png");
    expect(frameFile("dock_left")).toBe("pose_dock_left.png");
    expect(frameFile("ceiling")).toBe("pose_ceiling.png");
  });

  it("resolves mouth files from the manifest", () => {
    expect(mouthFile("closed")).toBe("mouth-layer-0.png");
    expect(mouthFile("open")).toBe("mouth-layer-2.png");
  });

  it("exposes the face bottom bound from visibleBounds", () => {
    // idle v0: visibleBounds.y=0.0361, h=0.9312 → bottom ≈ 96.73 → 97
    expect(faceBottomPercent()).toBe(97);
  });

  it("exposes mouth center in percent", () => {
    const [cx, cy] = mouthCenterPercent();
    expect(cx).toBeCloseTo(48.8, 0);
    expect(cy).toBeCloseTo(27.8, 0);
  });
});

// ── speech helpers ────────────────────────────────────────────────────────────

describe("assistant speech", () => {
  it("uses the last assistant line, ignoring user lines", () => {
    expect(
      lastAssistantFor([
        { role: "assistant", text: "Oi." },
        { role: "user",      text: "oi" },
        { role: "assistant", text: "Olá!" },
      ]),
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
        { role: "user",      text: "oi" },
        { role: "assistant", text: "Olá!" },
      ]),
    ).toBe("Olá!");
  });

  it("truncates long lines", () => {
    const long = "a".repeat(80);
    expect(previewFor([{ role: "assistant", text: long }])).toBe(`${"a".repeat(61)}...`);
  });
});

// ── estado do avatar ──────────────────────────────────────────────────────────

describe("nextrap states (v0 mapping)", () => {
  it("idle → idle frame",          () => { expect(frameFor("idle")).toBe("idle"); });
  it("listening → attentive",      () => { expect(frameFor("listening")).toBe("attentive"); });
  it("speaking → idle base",       () => { expect(frameFor("speaking")).toBe("idle"); });
  it("thinking → focused",         () => { expect(frameFor("thinking")).toBe("focused"); });
  it("sleepy → sleep",             () => { expect(frameFor("sleepy")).toBe("sleep"); });
  it("headpat → smirk",            () => { expect(frameFor("headpat")).toBe("smirk"); });
  it("error → concerned",          () => { expect(frameFor("error")).toBe("concerned"); });

  it("mouth level follows token progress", () => {
    expect(mouthFor(0)).toBe("closed");
    expect(mouthFor(0.5)).toBe("mid");
    expect(mouthFor(1)).toBe("open");
  });
});

// ── frameForVariant ───────────────────────────────────────────────────────────

describe("frameForVariant", () => {
  it("applies idle variant when state is idle", () => {
    expect(frameForVariant("idle", "blink_half")).toBe("blink_half");
    expect(frameForVariant("idle", "look_left")).toBe("look_left");
    expect(frameForVariant("idle", "base")).toBe("idle");
  });

  it("applies idle variant when speaking (mouth overlay base)", () => {
    expect(frameForVariant("speaking", "blink_closed")).toBe("blink_closed");
  });

  it("ignores variant for non-idle states", () => {
    expect(frameForVariant("thinking", "look_up")).toBe("focused");
    expect(frameForVariant("error", "blink_half")).toBe("concerned");
  });

  it("desktop pose overrides idle base", () => {
    expect(frameForVariant("idle", "base", "sit_floor")).toBe("sit_floor");
    expect(frameForVariant("idle", "base", "ceiling")).toBe("ceiling");
    expect(frameForVariant("idle", "base", "dock_left")).toBe("dock_left");
  });

  it("desktop pose is ignored for non-idle states", () => {
    expect(frameForVariant("thinking", "base", "sit_floor")).toBe("focused");
    expect(frameForVariant("headpat",  "base", "ceiling")).toBe("smirk");
  });

  it("none pose leaves idle as idle", () => {
    expect(frameForVariant("idle", "base", "none")).toBe("idle");
  });
});

// ── poses de desktop ──────────────────────────────────────────────────────────

describe("desktop poses", () => {
  it("DESKTOP_POSES contains the six expected poses", () => {
    expect(DESKTOP_POSES).toContain("sit_floor");
    expect(DESKTOP_POSES).toContain("crouch");
    expect(DESKTOP_POSES).toContain("sit_edge");
    expect(DESKTOP_POSES).toContain("dock_left");
    expect(DESKTOP_POSES).toContain("dock_right");
    expect(DESKTOP_POSES).toContain("ceiling");
    expect(DESKTOP_POSES).toHaveLength(6);
  });

  it("pickDesktopPose always returns a value from DESKTOP_POSES", () => {
    for (let i = 0; i < 20; i++) {
      expect(DESKTOP_POSES).toContain(pickDesktopPose());
    }
  });
});

// ── bolha de fala ─────────────────────────────────────────────────────────────

describe("bubble text formatting", () => {
  it("shortens local connection errors", () => {
    expect(
      bubbleTextFor(
        "erro: Sem conexão com o modelo local: error sending request for url (http://127.0.0.1:11434/api/chat)",
        true,
      ),
    ).toBe("sinal perdido… modelo local offline.");
  });

  it("keeps normal assistant speech intact", () => {
    expect(bubbleTextFor("Estou aqui. Pode falar.", false)).toBe(
      "Estou aqui. Pode falar.",
    );
  });

  it("shows ellipsis for empty text", () => {
    expect(bubbleTextFor("   ", false)).toBe("...");
  });
});

// ── prioridade de estados ─────────────────────────────────────────────────────

describe("avatar state priority", () => {
  it("maps thinking, sleepy and headpat to their own frames", () => {
    expect(frameFor("thinking")).toBe("focused");
    expect(frameFor("sleepy")).toBe("sleep");
    expect(frameFor("headpat")).toBe("smirk");
  });

  it("prioritizes error over every other state", () => {
    expect(
      resolveAvatarState({ failed: true, headpat: true, busy: true, tokens: 3, focused: true, sleepy: true }),
    ).toBe("error");
  });

  it("shows thinking before first token and speaking after", () => {
    expect(
      resolveAvatarState({ failed: false, headpat: false, busy: true, tokens: 0, focused: false, sleepy: false }),
    ).toBe("thinking");
    expect(
      resolveAvatarState({ failed: false, headpat: false, busy: true, tokens: 2, focused: false, sleepy: false }),
    ).toBe("speaking");
  });

  it("headpat beats listening and sleepy", () => {
    expect(
      resolveAvatarState({ failed: false, headpat: true, busy: false, tokens: 0, focused: true, sleepy: true }),
    ).toBe("headpat");
  });

  it("falls back to sleepy when idle long enough", () => {
    expect(
      resolveAvatarState({ failed: false, headpat: false, busy: false, tokens: 0, focused: false, sleepy: true }),
    ).toBe("sleepy");
  });
});
