import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

export type PanelMode = "glyph" | "panel";

const SIZES: Record<PanelMode, { width: number; height: number }> = {
  glyph: { width: 420, height: 320 },
  panel: { width: 420, height: 520 },
};

export function resizeFor(mode: PanelMode): Promise<void> {
  const { width, height } = SIZES[mode];
  return getCurrentWindow().setSize(new LogicalSize(width, height));
}
