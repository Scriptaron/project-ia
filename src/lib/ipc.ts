import { Channel, invoke } from "@tauri-apps/api/core";

export function chatSendStream(
  text: string,
  onToken: (token: string) => void,
): Promise<string> {
  const channel = new Channel<string>();
  channel.onmessage = onToken;
  return invoke<string>("chat_send_stream", { text, onEvent: channel });
}

export interface PickedFile {
  path: string;
  name: string;
}

export interface ReadFile {
  name: string;
  content: string;
}

export function filePick(): Promise<PickedFile | null> {
  return invoke<PickedFile | null>("file_pick");
}

export function fileRead(path: string): Promise<ReadFile> {
  return invoke<ReadFile>("file_read", { path });
}

export interface ConversationLine {
  role: string;
  text: string;
}

export function conversationGet(): Promise<ConversationLine[]> {
  return invoke<ConversationLine[]>("conversation_get");
}

export function conversationClear(): Promise<void> {
  return invoke<void>("conversation_clear");
}

export interface Persona {
  id: string;
  name: string;
  greeting: string;
  tone: string;
  instructions: string;
}

export function personaGet(): Promise<Persona> {
  return invoke<Persona>("persona_get");
}

export function personaSet(persona: Persona): Promise<void> {
  return invoke<void>("persona_set", { persona });
}

export interface Settings {
  always_on_top: boolean;
  start_minimized: boolean;
  model: string;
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