export type TerminalState = "idle" | "listening" | "speaking";

export function terminalState(busy: boolean, focused: boolean): TerminalState {
  if (busy) return "speaking";
  if (focused) return "listening";
  return "idle";
}
