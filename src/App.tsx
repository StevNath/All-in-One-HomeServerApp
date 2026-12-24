import { useEffect, useState } from "preact/hooks";
import { listen } from "@tauri-apps/api/event";
import { AppForm } from "./components/AppForm";
import { AppList } from "./components/AppList";
import { EmbedView } from "./components/EmbedView";
import { Login } from "./components/Login";
import { SettingsDialog } from "./components/SettingsDialog";
import { ServerStatsStrip, useServerStats } from "./components/ServerStats";
import { beszelContainers, type BeszelContainerDto } from "./lib/ipc";
import {
  appDelete,
  appList,
  appReorder,
  appUpdate,
  authCheck,
  embedOpen,
  openExternal,
  probeNow,
  settingsGet,
  type AppDto,
  type MetricsResultDto,
  type ProbeResultDto,
} from "./lib/ipc";
import { mergeMetricsResults, mergeProbeResults } from "./lib/merge";
import { decideRoute, type Route } from "./lib/route";
import { getToken, logout } from "./lib/session";

/** Re-check auth; used on startup and again right after login/setup. */
export async function routeFromAuth(): Promise<Route> {
  const res = await authCheck();
  return decideRoute({
    needsSetup: res.needsSetup,
    hasToken: getToken() !== null,
    tokenValid: res.valid,
  });
}

type ErrorPanel =
  | { kind: "down"; app: AppDto }
  | { kind: "blocked"; app: AppDto };

function errText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

export function Dashboard() {
  const [apps, setApps] = useState<AppDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [embed, setEmbed] = useState<{ appId: string; name: string; url: string } | null>(null);
  const [panel, setPanel] = useState<ErrorPanel | null>(null);
  const [showForm, setShowForm] = useState<"add" | { edit: AppDto } | null>(null);
  const [showSettings, setShowSettings] = useState(false);
  const [beszelUrl, setBeszelUrl] = useState<string | null>(null);
  const { stats, error: statsError } = useServerStats(beszelUrl);
  const [containerMetrics, setContainerMetrics] = useState<Map<string, BeszelContainerDto>>(new Map());

  useEffect(() => {
    settingsGet()
      .then((res) => setBeszelUrl(res?.beszelUrl ?? null))
      .catch(() => {});
  }, []);

  // Poll Beszel container metrics every 30s (matches probe interval)
  useEffect(() => {
    if (!beszelUrl) return;
    let cancelled = false;
    async function poll() {
      try {
        const res = await beszelContainers();
        if (cancelled) return;
        const map = new Map<string, BeszelContainerDto>();
        for (const c of res.containers) map.set(c.name, c);
        setContainerMetrics(map);
      } catch {
        // keep old metrics
      }
    }
    poll();
    const id = setInterval(poll, 30000);
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, [beszelUrl]);

  useEffect(() => {
    let cancelled = false;
    let unlisten: Array<() => void> = [];

    appList()
      .then((res) => {
        if (cancelled) return;
        setApps(res.apps);
        setLoading(false);
        return probeNow().then((probe) => {
          if (!cancelled) setApps((prev) => mergeProbeResults(prev, probe.results));
        });
      })
      .catch(() => {
        if (!cancelled) setLoading(false);
      });

    listen<{ results: ProbeResultDto[] }>("probe-update", (e) => {
      setApps((prev) => mergeProbeResults(prev, e.payload.results));
    }).then((fn) => {
      if (cancelled) fn();
      else unlisten.push(fn);
    });
    listen<{ results: MetricsResultDto[] }>("metrics-update", (e) => {
      setApps((prev) => mergeMetricsResults(prev, e.payload.results));
    }).then((fn) => {
      if (cancelled) fn();
      else unlisten.push(fn);
    });

    return () => {
      cancelled = true;
      unlisten.forEach((fn) => fn());
      unlisten = [];
    };
  }, []);

  async function onOpen(app: AppDto) {
    setPanel(null);
    if (app.openExternal) {
      openExternal(app.url).catch(() => {});
      return;
    }
    if (app.status === "down") {
      setPanel({ kind: "down", app });
      return;
    }
    try {
      const res = await embedOpen(app.id);
      // In-page embed (spec clarify 2026-12-23): iframe inside this window, never a child window.
        setEmbed({ appId: app.id, name: app.name, url: res.url });
    } catch (err) {
      const msg = errText(err);
      if (msg === "Embed blocked") {
        setPanel({ kind: "blocked", app });
      } else if (msg === "App configured to open in external browser") {
        openExternal(app.url).catch(() => {});
      } else {
        setPanel({ kind: "blocked", app });
      }
    }
  }

  async function onDelete(app: AppDto) {
    try {
      await appDelete(app.id);
      setApps((prev) => prev.filter((a) => a.id !== app.id));
    } catch {
      // keep list; next refresh reconciles
    }
  }

  async function onReorder(orderedIds: string[]) {
    try {
      const res = await appReorder(orderedIds);
      setApps(res.apps);
    } catch {
      // keep current order
    }
  }

  async function retry(app: AppDto) {
    try {
      const probe = await probeNow();
      setApps((prev) => mergeProbeResults(prev, probe.results));
      const updated = probe.results.find((r) => r.id === app.id);
      if (updated && updated.status !== "down") {
        setPanel(null);
      }
    } catch {
      // keep panel; next probe cycle may recover
    }
  }

  async function alwaysExternal(app: AppDto) {
    try {
      const res = await appUpdate({ id: app.id, openExternal: true });
      setApps((prev) => prev.map((a) => (a.id === app.id ? res.app : a)));
      setPanel(null);
      openExternal(app.url).catch(() => {});
    } catch {
      // keep panel
    }
  }

  if (embed) {
    return (
      <EmbedView
        name={embed.name}
        url={embed.url}
        onBack={() => setEmbed(null)}
      />
    );
  }

  return (
    <div class="dashboard">
      <header class="dash-header">
        <h1>HomeServer App</h1>
        <div class="dash-header-right">
          <ServerStatsStrip stats={stats} />
          {statsError && <div class="stats-error" role="status">{statsError}</div>}
          <button
            type="button"
            class="btn settings-btn"
            onClick={() => setShowSettings(true)}
            aria-label="Pengaturan Aplikasi"
          >
            ⚙ Pengaturan
          </button>
          <button
            type="button"
            class="btn logout-btn"
            onClick={() => {
              logout();
            }}
          >
            Logout
          </button>
        </div>
      </header>
      {panel?.kind === "down" && (
        <div class="error-panel" role="alert">
          <p>App tidak dapat dijangkau (down)</p>
          <div class="panel-actions">
            <button type="button" onClick={() => retry(panel.app)}>
              Retry
            </button>
            <button type="button" onClick={() => setPanel(null)}>
              Kembali
            </button>
          </div>
        </div>
      )}
      {panel?.kind === "blocked" && (
        <div class="error-panel" role="alert">
          <p>App ini menolak di-embed (header keamanan)</p>
          <div class="panel-actions">
            <button
              type="button"
              onClick={() => {
                openExternal(panel.app.url).catch(() => {});
              }}
            >
              Buka di browser
            </button>
            <button type="button" onClick={() => alwaysExternal(panel.app)}>
              Selalu buka eksternal
            </button>
            <button type="button" onClick={() => setPanel(null)}>
              Kembali
            </button>
          </div>
        </div>
      )}
      {showForm && (
        <AppForm
          mode={showForm === "add" ? "add" : "edit"}
          initial={showForm === "add" ? undefined : showForm.edit}
          onCancel={() => setShowForm(null)}
          onSaved={() => {
            setShowForm(null);
            appList()
              .then((res) => setApps(res.apps))
              .catch(() => {});
          }}
        />
      )}
      {loading ? (
        <p class="loading" role="status">Memuat…</p>
      ) : (
        <AppList
          apps={apps}
          containerMetrics={containerMetrics}
          onOpen={onOpen}
          onAdd={() => setShowForm("add")}
          onEdit={(app) => setShowForm({ edit: app })}
          onDelete={onDelete}
          onReorder={onReorder}
        />
      )}
      {showSettings && (
        <SettingsDialog
          onClose={() => setShowSettings(false)}
          onSaved={() => {
            // refresh server stats after settings change: re-read beszelUrl
            settingsGet()
              .then((res) => setBeszelUrl(res?.beszelUrl ?? null))
              .catch(() => {});
          }}
        />
      )}
    </div>
  );
}

export function App() {
  const [route, setRoute] = useState<Route | "loading">("loading");

  async function check() {
    try {
      setRoute(await routeFromAuth());
    } catch {
      setRoute("login");
    }
  }

  useEffect(() => {
    check();
    const onExpired = () => setRoute("login");
    window.addEventListener("session-expired", onExpired);
    return () => window.removeEventListener("session-expired", onExpired);
  }, []);

  if (route === "loading") return null;
  if (route === "dashboard") return <Dashboard />;
  return (
    <div class="login-wrap">
      <Login needsSetup={route === "setup"} onLoggedIn={check} />
    </div>
  );
}
