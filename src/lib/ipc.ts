import { invoke } from "@tauri-apps/api/core";

export interface Settings {
  always_on_top: boolean;
  start_minimized: boolean;
}

export function ping(): Promise<string> {
  return invoke<string>("ping");
}

export function chatSend(text: string): Promise<string> {
  return invoke<string>("chat_send", { text });
}

export function settingsGet(): Promise<Settings> {
  return invoke<Settings>("settings_get");
}

export function settingsSet(settings: Settings): Promise<void> {
  return invoke<void>("settings_set", { settings });
}