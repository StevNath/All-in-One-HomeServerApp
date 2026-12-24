import type { AppDto, MetricsResultDto, ProbeResultDto } from "./ipc";

export function mergeProbeResults(apps: AppDto[], results: ProbeResultDto[]): AppDto[] {
  const byId = new Map(results.map((r) => [r.id, r]));
  return apps.map((app) => {
    const r = byId.get(app.id);
    if (!r) return app;
    return { ...app, status: r.status, lastCheckedAt: r.lastCheckedAt };
  });
}

export function mergeMetricsResults(apps: AppDto[], results: MetricsResultDto[]): AppDto[] {
  const byId = new Map(results.map((r) => [r.id, r]));
  return apps.map((app) => {
    const r = byId.get(app.id);
    if (!r) return app;
    return { ...app, metrics: r.metrics };
  });
}
