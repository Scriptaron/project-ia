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
  if (progress < 0.34) return "closed";
  if (progress < 0.67) return "mid";
  return "open";
}
