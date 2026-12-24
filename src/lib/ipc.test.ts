import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  appAdd,
  appDelete,
  appList,
  appReorder,
  appUpdate,
  authCheck,
  authLogin,
  authSetup,
  embedClose,
  embedOpen,
  metricsNow,
  openExternal,
  probeNow,
  settingsGet,
  settingsSet,
} from "./ipc";
import { clearToken, getToken, setToken } from "./session";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

const mockInvoke = vi.mocked(invoke);

describe("ipc wrappers", () => {
  beforeEach(() => {
    mockInvoke.mockReset();
    clearToken();
    vi.unstubAllGlobals();
  });

  it("passes camelCase params and attaches sessionToken", async () => {
    setToken("tok-123");
    mockInvoke.mockResolvedValue({ app: { id: "1" } });

    await appAdd({
      name: "Jellyfin",
      url: "http://192.168.1.10:8096",
      openExternal: true,
      container: "jellyfin",
    });

    expect(mockInvoke).toHaveBeenCalledWith("app_add", {
      name: "Jellyfin",
      url: "http://192.168.1.10:8096",
      openExternal: true,
      container: "jellyfin",
      sessionToken: "tok-123",
    });
  });

  it("maps all IPC command names and payloads", async () => {
    setToken("tok-abc");
    mockInvoke.mockResolvedValue({});

    await authSetup("secret123");
    await authLogin("secret123");
    await authCheck();
    await appList();
    await appUpdate({ id: "a1", openExternal: false });
    await appDelete("a1");
    await appReorder(["a2", "a1"]);
    await settingsGet();
    await settingsSet("http://localhost:2375", "http://beszel:8080");
    await probeNow();
    await metricsNow();
    await openExternal("http://example.com");
    await embedOpen("a1");
    await embedClose("a1");

    expect(mockInvoke.mock.calls).toEqual([
      ["auth_setup", { password: "secret123" }],
      ["auth_login", { password: "secret123" }],
      ["auth_check", { sessionToken: "tok-abc" }],
      ["app_list", { sessionToken: "tok-abc" }],
      ["app_update", { id: "a1", openExternal: false, sessionToken: "tok-abc" }],
      ["app_delete", { id: "a1", sessionToken: "tok-abc" }],
      ["app_reorder", { orderedIds: ["a2", "a1"], sessionToken: "tok-abc" }],
      ["settings_get", { sessionToken: "tok-abc" }],
      ["settings_set", { dockerHost: "http://localhost:2375", beszelUrl: "http://beszel:8080", beszelIdentity: null, beszelPassword: null, sessionToken: "tok-abc" }],
      ["probe_now", { sessionToken: "tok-abc" }],
      ["metrics_now", { sessionToken: "tok-abc" }],
      ["open_external", { url: "http://example.com" }],
      ["embed_open", { appId: "a1", sessionToken: "tok-abc" }],
      ["embed_close", { appId: "a1", sessionToken: "tok-abc" }],
    ]);
  });

  it('clears token and dispatches "session-expired" on "Session expired" error', async () => {
    setToken("tok-stale");
    const dispatchEvent = vi.fn();
    class FakeCustomEvent {
      type: string;
      constructor(type: string) {
        this.type = type;
      }
    }
    vi.stubGlobal("window", { dispatchEvent });
    vi.stubGlobal("CustomEvent", FakeCustomEvent);
    mockInvoke.mockRejectedValue("Session expired");

    await expect(appList()).rejects.toBe("Session expired");
    expect(getToken()).toBeNull();
    expect(dispatchEvent).toHaveBeenCalledTimes(1);
    expect(dispatchEvent.mock.calls[0][0].type).toBe("session-expired");
  });

  it("propagates other errors without clearing token", async () => {
    setToken("tok-ok");
    const dispatchEvent = vi.fn();
    vi.stubGlobal("window", { dispatchEvent });
    mockInvoke.mockRejectedValue("Invalid URL");

    await expect(appAdd({ name: "X", url: "bad" })).rejects.toBe("Invalid URL");
    expect(getToken()).toBe("tok-ok");
    expect(dispatchEvent).not.toHaveBeenCalled();
  });
});
