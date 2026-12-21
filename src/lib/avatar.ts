import manifest from "../assets/nextrap/v1/manifest.json";
import type { TerminalState } from "./terminal";

export type AvatarState = TerminalState | "error";
export type MouthLevel = "closed" | "mid" | "open";

const FRAMES: Record<AvatarState, string> = {
  idle: "idle",
  listening: "happy",
  speaking: "idle",
  error: "corrupted",
};

export function frameFor(state: AvatarState): string {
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
  return manifest.frames.find((frame) => frame.id === id)?.file;
}

export function mouthFile(id: string): string | undefined {
  return manifest.mouths.find((mouth) => mouth.id === id)?.file;
}

export function lastAssistantFor(
  lines: ReadonlyArray<{ role?: string; text: string }>
): string {
  const last = [...lines]
    .reverse()
    .find((line) => line.role === "assistant" && line.text.trim())
    ?.text.trim();
  return last ?? "";
}

export function previewFor(lines: ReadonlyArray<{ role?: string; text: string }>): string {
  const last = [...lines].reverse().find((line) => line.text.trim())?.text.trim() ?? "";
  return last.length > 64 ? `${last.slice(0, 61)}...` : last;
}

export function faceBottomPercent(): number {
  const bounds = manifest.frames[0].bounds;
  return Math.round((bounds.y + bounds.h) * 100);
}
