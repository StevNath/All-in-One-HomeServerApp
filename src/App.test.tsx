// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/preact";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AppDto } from "./lib/ipc";

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn().mockResolvedValue(() => {}),
}));

vi.mock("./lib/ipc", () => ({
  appList: vi.fn(),
  appDelete: vi.fn(),
  appReorder: vi.fn(),
  appUpdate: vi.fn(),
  authCheck: vi.fn(),
  embedClose: vi.fn(),
  embedOpen: vi.fn(),
  openExternal: vi.fn(),
  probeNow: vi.fn(),
  settingsGet: vi.fn().mockResolvedValue({ dockerHost: null, beszelUrl: null }),
}));

import { Dashboard } from "./App";
import * as ipc from "./lib/ipc";
const mockOpenExternal = vi.mocked(ipc.openExternal);
const mockEmbedOpen = vi.mocked(ipc.embedOpen);

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  vi.mocked(ipc.settingsGet).mockResolvedValue({ dockerHost: null, beszelUrl: null });
});

const dto = (over: Partial<AppDto> = {}): AppDto => ({
  id: "id-1",
  name: "Jellyfin",
  url: "http://192.168.1.10:8096",
  container: null,
  openExternal: false,
  order: 0,
  status: "up",
  lastCheckedAt: null,
  metrics: null,
  ...over,
});

describe("Dashboard loading state", () => {
  it("shows Memuat… while initial appList is in flight, then renders list", async () => {
    let resolveList!: (v: { apps: AppDto[] }) => void;
    vi.mocked(ipc.appList).mockReturnValue(
      new Promise((r) => {
        resolveList = r;
      }) as never,
    );
    vi.mocked(ipc.probeNow).mockResolvedValue({ results: [] });

    render(<Dashboard />);
    expect(screen.getByText("Memuat…")).toBeTruthy();
    expect(screen.queryByText("Belum ada app")).toBeNull();

    resolveList({ apps: [dto()] });
    expect(await screen.findByRole("button", { name: "Buka Jellyfin" })).toBeTruthy();
    expect(screen.queryByText("Memuat…")).toBeNull();
  });
});

describe("Dashboard openExternal preference", () => {
  it("opens external URL directly when openExternal=true, skipping embed", async () => {
    const app = dto({ openExternal: true });
    vi.mocked(ipc.appList).mockResolvedValue({ apps: [app] });
    vi.mocked(ipc.probeNow).mockResolvedValue({ results: [] });
    mockOpenExternal.mockResolvedValue({});

    render(<Dashboard />);
    fireEvent.click(await screen.findByRole("button", { name: "Buka Jellyfin" }));

    expect(mockOpenExternal).toHaveBeenCalledWith("http://192.168.1.10:8096");
    expect(mockEmbedOpen).not.toHaveBeenCalled();
  });
});
