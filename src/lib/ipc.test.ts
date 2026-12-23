import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  Channel: class {
    onmessage: ((token: string) => void) | null = null;
  },
}));

import { invoke } from "@tauri-apps/api/core";
import {
  chatSend,
  chatSendStream,
  conversationClear,
  conversationGet,
  filePick,
  fileRead,
  personaGet,
  personaSet,
  ping,
  settingsGet,
  settingsSet,
} from "./ipc";

const mockedInvoke = vi.mocked(invoke);

beforeEach(() => mockedInvoke.mockReset());

describe("file access", () => {
  it("filePick returns picked file or null", async () => {
    mockedInvoke.mockResolvedValue({ path: "C:/tmp/a.txt", name: "a.txt" });
    await expect(filePick()).resolves.toEqual({ path: "C:/tmp/a.txt", name: "a.txt" });
    expect(mockedInvoke).toHaveBeenCalledWith("file_pick");

    mockedInvoke.mockResolvedValue(null);
    await expect(filePick()).resolves.toBeNull();
  });

  it("fileRead forwards the path", async () => {
    mockedInvoke.mockResolvedValue({ name: "a.txt", content: "oi" });
    await expect(fileRead("C:/tmp/a.txt")).resolves.toEqual({ name: "a.txt", content: "oi" });
    expect(mockedInvoke).toHaveBeenCalledWith("file_read", { path: "C:/tmp/a.txt" });
  });
});

describe("conversation", () => {
  it("get returns stored lines with role and text", async () => {
    const lines = [
      { role: "user", text: "oi" },
      { role: "assistant", text: "olá" },
    ];
    mockedInvoke.mockResolvedValue(lines);

    await expect(conversationGet()).resolves.toEqual(lines);
    expect(mockedInvoke).toHaveBeenCalledWith("conversation_get");
  });

  it("clear invokes the command", async () => {
    await conversationClear();
    expect(mockedInvoke).toHaveBeenCalledWith("conversation_clear");
  });
});

describe("ipc", () => {
  it("ping resolves to pong", async () => {
    mockedInvoke.mockResolvedValue("pong");
    await expect(ping()).resolves.toBe("pong");
    expect(mockedInvoke).toHaveBeenCalledWith("ping");
  });

  it("chatSend forwards text and returns reply", async () => {
    mockedInvoke.mockResolvedValue("oi");
    await expect(chatSend("olá")).resolves.toBe("oi");
    expect(mockedInvoke).toHaveBeenCalledWith("chat_send", { text: "olá" });
  });

  it("settingsGet returns parsed settings", async () => {
    const settings = {
      always_on_top: false,
      start_minimized: true,
      model: "qwen2.5:0.5b",
    };
    mockedInvoke.mockResolvedValue(settings);
    await expect(settingsGet()).resolves.toEqual(settings);
    expect(mockedInvoke).toHaveBeenCalledWith("settings_get");
  });

  it("settingsSet forwards payload", async () => {
    const settings = {
      always_on_top: true,
      start_minimized: false,
      model: "llama3.2",
    };
    await settingsSet(settings);
    expect(mockedInvoke).toHaveBeenCalledWith("settings_set", { settings });
  });

  it("personaGet returns the manifest", async () => {
    const persona = {
      id: "ia",
      name: "I.A",
      greeting: "Oi.",
      tone: "calmo",
      instructions: "Responda curto.",
    };
    mockedInvoke.mockResolvedValue(persona);

    await expect(personaGet()).resolves.toEqual(persona);
    expect(mockedInvoke).toHaveBeenCalledWith("persona_get");
  });

  it("personaSet forwards the payload", async () => {
    const persona = {
      id: "privado",
      name: "Voz Local",
      greeting: "Oi.",
      tone: "seco",
      instructions: "Responda curto.",
    };

    await personaSet(persona);
    expect(mockedInvoke).toHaveBeenCalledWith("persona_set", { persona });
  });

  it("chatSendStream streams tokens and resolves to full text", async () => {
    mockedInvoke.mockImplementation(async (_cmd: string, args?: any) => {
      args?.onEvent?.onmessage("ol");
      args?.onEvent?.onmessage("á");
      return "olá";
    });
    const tokens: string[] = [];

    await expect(chatSendStream("oi", (t) => tokens.push(t))).resolves.toBe("olá");

    expect(tokens).toEqual(["ol", "á"]);
    expect(mockedInvoke).toHaveBeenCalledWith(
      "chat_send_stream",
      expect.objectContaining({ text: "oi" })
    );
  });
});
