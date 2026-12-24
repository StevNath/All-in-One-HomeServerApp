import { describe, expect, it } from "vitest";
import type { AppDto } from "./ipc";
import { mergeMetricsResults, mergeProbeResults } from "./merge";

const app = (over: Partial<AppDto>): AppDto => ({
  id: "a",
  name: "App",
  url: "http://localhost:8080",
  container: null,
  openExternal: false,
  order: 0,
  status: "unknown",
  lastCheckedAt: null,
  metrics: null,
  ...over,
});

describe("mergeProbeResults", () => {
  it("updates status and lastCheckedAt for matching ids, keeps others", () => {
    const apps = [app({ id: "a" }), app({ id: "b", status: "up" })];
    const merged = mergeProbeResults(apps, [
      { id: "a", status: "down", lastCheckedAt: "2026-12-23T10:00:00Z" },
    ]);
    expect(merged[0].status).toBe("down");
    expect(merged[0].lastCheckedAt).toBe("2026-12-23T10:00:00Z");
    expect(merged[1]).toBe(apps[1]);
  });

  it("ignores results for unknown ids", () => {
    const apps = [app({ id: "a" })];
    const merged = mergeProbeResults(apps, [
      { id: "zzz", status: "down", lastCheckedAt: "2026-12-23T10:00:00Z" },
    ]);
    expect(merged).toEqual(apps);
  });
});

describe("mergeMetricsResults", () => {
  it("replaces metrics for matching ids, including null", () => {
    const metrics = { cpuPercent: 4.2, memoryBytes: 1024, sampledAt: "2026-12-23T10:00:00Z" };
    const apps = [app({ id: "a" }), app({ id: "b", metrics })];
    const merged = mergeMetricsResults(apps, [
      { id: "a", metrics },
      { id: "b", metrics: null },
    ]);
    expect(merged[0].metrics).toEqual(metrics);
    expect(merged[1].metrics).toBeNull();
  });
});
