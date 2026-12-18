import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { invoke } from "@tauri-apps/api/core";
import { ping, settingsGet, settingsSet } from "./ipc";

const mockedInvoke = vi.mocked(invoke);

beforeEach(() => mockedInvoke.mockReset());

describe("ipc", () => {
  it("ping resolves to pong", async () => {
    mockedInvoke.mockResolvedValue("pong");
    await expect(ping()).resolves.toBe("pong");
    expect(mockedInvoke).toHaveBeenCalledWith("ping");
  });

  it("settingsGet returns parsed settings", async () => {
    const settings = { always_on_top: false, start_minimized: true };
    mockedInvoke.mockResolvedValue(settings);
    await expect(settingsGet()).resolves.toEqual(settings);
    expect(mockedInvoke).toHaveBeenCalledWith("settings_get");
  });

  it("settingsSet forwards payload", async () => {
    const settings = { always_on_top: true, start_minimized: false };
    await settingsSet(settings);
    expect(mockedInvoke).toHaveBeenCalledWith("settings_set", { settings });
  });
});