import { useEffect, useState } from "preact/hooks";
import { beszelStats } from "../lib/ipc";

export interface ServerStats {
  uptime: string | null;
  cpuPercent: number | null;
  memoryUsedPercent: number | null;
  tempCelsius: number | null;
  diskPercent: number | null;
  updatedAt: string;
}

/**
 * Server host stats from Beszel (hub API). Placeholder-safe: every field is
 * nullable, tiles render "—" when the source is unreachable (e.g. hub not
 * deployed / port unknown yet).
 */
export function ServerStatsStrip({ stats }: { stats: ServerStats | null }) {
  return (
    <section class="stats-strip" aria-label="Statistik server">
      <StatTile label="Uptime" value={stats?.uptime ?? null} />
      <StatTile
        label="CPU"
        value={stats?.cpuPercent != null ? `${stats.cpuPercent.toFixed(1)}%` : null}
      />
      <StatTile
        label="RAM"
        value={stats?.memoryUsedPercent != null ? `${stats.memoryUsedPercent.toFixed(1)}%` : null}
      />
      <StatTile
        label="Temp"
        value={stats?.tempCelsius != null ? `${Math.round(stats.tempCelsius)}°C` : null}
      />
      <StatTile
        label="Disk"
        value={stats?.diskPercent != null ? `${stats.diskPercent.toFixed(1)}%` : null}
      />
      <StatTile label="Date" value={new Date().toLocaleDateString()} sub={new Date().toLocaleTimeString()} />
    </section>
  );
}

function StatTile({ label, value, sub }: { label: string; value: string | null; sub?: string | null }) {
  return (
    <div class="stat-tile glass">
      <div class="stat-label">{label}</div>
      <div class="stat-value">{value ?? "—"}</div>
      {sub && <div class="stat-sub">{sub}</div>}
    </div>
  );
}

/** Poll Beszel via IPC every 15s; null until hub URL + credentials configured. */
export function useServerStats(beszelUrl: string | null): { stats: ServerStats | null; error: string | null } {
  const [stats, setStats] = useState<ServerStats | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    if (!beszelUrl) {
      setError("Beszel URL belum diisi — buka ⚙ Pengaturan");
      return;
    }
    let cancelled = false;
    async function poll() {
      try {
        // Auth + fetch happen in Rust (PocketBase JWT; credentials never hit the webview).
        const res = await beszelStats();
        if (cancelled) return;
        setError(null);
        setStats({
          uptime: formatUptime(res.uptimeSeconds),
          cpuPercent: res.cpuPercent,
          memoryUsedPercent: res.memoryUsedPercent,
          tempCelsius: res.tempCelsius,
          diskPercent: res.diskPercent,
          updatedAt: new Date().toISOString(),
        });
      } catch (err) {
        if (cancelled) return;
        const msg = err instanceof Error ? err.message : String(err);
        setError(msg);
      }
    }
    poll();
    const id = setInterval(poll, 15000);
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, [beszelUrl]);
  return { stats, error };
}

function formatUptime(seconds: unknown): string | null {
  if (typeof seconds !== "number" || seconds <= 0) return null;
  const d = Math.floor(seconds / 86400);
  const h = Math.floor((seconds % 86400) / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  if (d > 0) return `${d}d ${h}h`;
  if (h > 0) return `${h}h ${m}m`;
  return `${m}m`;
}
