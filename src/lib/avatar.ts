import manifest from "../assets/nextrap/v0/manifest.json";
import type { TerminalState } from "./terminal";

export type AvatarState =
  | TerminalState
  | "thinking"
  | "sleepy"
  | "headpat"
  | "error";

export type MouthLevel = "closed" | "mid" | "open";

/**
 * Sub-frame de micro-animação idle: piscada e direção do olhar.
 * "base" = frame principal do estado (nenhuma variação).
 */
export type IdleVariant =
  | "base"
  | "blink_half"
  | "blink_closed"
  | "look_left"
  | "look_right"
  | "look_up"
  | "look_down";

/**
 * Mapeamento principal: estado da conversa → frame-id do manifesto.
 * Poses de desktop (sit_floor, crouch, sit_edge, dock_left, dock_right,
 * ceiling) são disparadas por lógica contextual em App.tsx via
 * resolveDesktopPose(), não pelo estado da conversa.
 */
const FRAMES: Record<AvatarState, string> = {
  idle:      "idle",
  listening: "attentive",
  speaking:  "idle",
  thinking:  "focused",
  sleepy:    "sleep",
  headpat:   "smirk",
  error:     "concerned",
};

/** Frames a usar para cada variante de micro-animação idle. */
const IDLE_VARIANT_FRAMES: Record<IdleVariant, string> = {
  base:         "idle",
  blink_half:   "blink_half",
  blink_closed: "blink_closed",
  look_left:    "look_left",
  look_right:   "look_right",
  look_up:      "look_up",
  look_down:    "look_down",
};

/**
 * Poses de desktop — posições que o Nextrap pode assumir
 * quando o usuário está idle sem o HUD visível.
 * O App.tsx sorteia uma dessas via pickDesktopPose() em intervalos longos.
 */
export type DesktopPose =
  | "none"
  | "sit_floor"
  | "crouch"
  | "sit_edge"
  | "dock_left"
  | "dock_right"
  | "ceiling";

export const DESKTOP_POSES: DesktopPose[] = [
  "sit_floor",
  "crouch",
  "sit_edge",
  "dock_left",
  "dock_right",
  "ceiling",
];

/** Frame-id para cada pose de desktop. */
const DESKTOP_FRAME: Record<DesktopPose, string> = {
  none:       "idle",
  sit_floor:  "sit_floor",
  crouch:     "crouch",
  sit_edge:   "sit_edge",
  dock_left:  "dock_left",
  dock_right: "dock_right",
  ceiling:    "ceiling",
};

export interface AvatarStateInput {
  failed: boolean;
  headpat: boolean;
  busy: boolean;
  tokens: number;
  focused: boolean;
  sleepy: boolean;
}

export function resolveAvatarState(input: AvatarStateInput): AvatarState {
  if (input.failed) return "error";
  if (input.headpat) return "headpat";
  if (input.busy && input.tokens === 0) return "thinking";
  if (input.busy) return "speaking";
  if (input.focused) return "listening";
  if (input.sleepy) return "sleepy";
  return "idle";
}

export function frameFor(state: AvatarState): string {
  return FRAMES[state];
}

/**
 * Resolve o frame concreto a renderizar.
 * Prioridade: desktopPose (quando idle) > variante de micro-animação > estado base.
 */
export function frameForVariant(
  state: AvatarState,
  variant: IdleVariant,
  desktopPose: DesktopPose = "none",
): string {
  // Poses de desktop só se aplicam quando idle sem HUD
  if (state === "idle" && desktopPose !== "none") {
    return DESKTOP_FRAME[desktopPose];
  }
  // Micro-animações idle e speaking (a boca sobrepõe o idle base)
  if (state === "idle" || state === "speaking") {
    return IDLE_VARIANT_FRAMES[variant];
  }
  return FRAMES[state];
}

export function mouthFor(progress: number): MouthLevel {
  if (!Number.isFinite(progress) || progress < 0) return "closed";
  if (progress >= 1) return "open";
  if (progress < 0.34) return "closed";
  if (progress < 0.67) return "mid";
  return "open";
}

export function frameFile(id: string): string | undefined {
  return manifest.frames.find((f) => f.id === id)?.file;
}

export function mouthFile(id: string): string | undefined {
  return manifest.mouths.find((m) => m.id === id)?.file;
}

export function lastAssistantFor(
  lines: ReadonlyArray<{ role?: string; text: string }>,
): string {
  const last = [...lines]
    .reverse()
    .find((line) => line.role === "assistant" && line.text.trim())
    ?.text.trim();
  return last ?? "";
}

export function previewFor(
  lines: ReadonlyArray<{ role?: string; text: string }>,
): string {
  const last =
    [...lines].reverse().find((line) => line.text.trim())?.text.trim() ?? "";
  return last.length > 64 ? `${last.slice(0, 61)}...` : last;
}

/**
 * Posição vertical da base do rosto como porcentagem da canvas.
 * Usa visibleBounds do primeiro frame do manifesto v0.
 */
export function faceBottomPercent(): number {
  const frame = manifest.frames[0];
  const vb = frame.visibleBounds;
  return Math.round((vb.y + vb.h) * 100);
}

/**
 * Centro da boca como [x%, y%] da canvas (frame idle).
 */
export function mouthCenterPercent(): [number, number] {
  const m = manifest.mouths[0];
  const cx = (m.bounds.x + m.bounds.w / 2) * 100;
  const cy = (m.bounds.y + m.bounds.h / 2) * 100;
  return [Math.round(cx * 10) / 10, Math.round(cy * 10) / 10];
}

/**
 * Sorteia uma pose de desktop aleatória dentre as disponíveis.
 */
export function pickDesktopPose(): DesktopPose {
  return DESKTOP_POSES[Math.floor(Math.random() * DESKTOP_POSES.length)];
}

export function bubbleTextFor(text: string, isError: boolean): string {
  const clean = text.trim();
  if (!clean) return "...";
  if (isError) {
    if (/sem conex[ãa]o|11434|error sending request/i.test(clean)) {
      return "sinal perdido… modelo local offline.";
    }
    return clean.length > 96 ? `${clean.slice(0, 93)}...` : clean;
  }
  return clean;
}
