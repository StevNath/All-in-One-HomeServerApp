import { useState } from "preact/hooks";
import type { AppDto } from "../lib/ipc";
import { formatBytes, formatCpu } from "../lib/format";

interface AppCardProps {
  app: AppDto;
  containerMetric?: { name: string; cpuPercent: number | null; memoryMb: number | null; status: string | null };
  onOpen: (app: AppDto) => void;
  onEdit?: (app: AppDto) => void;
  onDelete?: (app: AppDto) => void;
  onMoveUp?: () => void;
  onMoveDown?: () => void;
  canMoveUp?: boolean;
  canMoveDown?: boolean;
}

/** Deterministic per-app tile color from name hash. */
function tileColor(name: string): string {
  const palette = ["#22c55e", "#38bdf8", "#a78bfa", "#f472b6", "#fbbf24", "#fb7185", "#34d399", "#60a5fa"];
  let h = 0;
  for (let i = 0; i < name.length; i++) h = (h * 31 + name.charCodeAt(i)) >>> 0;
  return palette[h % palette.length];
}

export function AppCard({
  app,
  containerMetric,
  onOpen,
  onEdit,
  onDelete,
  onMoveUp,
  onMoveDown,
  canMoveUp = false,
  canMoveDown = false,
}: AppCardProps) {
  const { metrics } = app;
  // Prefer Beszel container metrics (works without Docker API), fallback to Docker metrics
  const cpu = containerMetric?.cpuPercent != null
    ? formatCpu(containerMetric.cpuPercent)
    : metrics ? formatCpu(metrics.cpuPercent) : null;
  const memDisplay = containerMetric?.memoryMb != null
    ? `${containerMetric.memoryMb.toFixed(0)} MB`
    : metrics?.memoryBytes != null ? formatBytes(metrics.memoryBytes) : null;
  const [confirming, setConfirming] = useState(false);
  const color = tileColor(app.name);
  return (
    <div class="app-tile glass" style={`--tile: ${color}`}>
      <button type="button" class="app-tile-main" onClick={() => onOpen(app)} aria-label={`Buka ${app.name}`}>
        <span class={`status-dot status-${app.status}`} aria-hidden="true" />
        <span class="tile-icon" aria-hidden="true">
          {app.name.slice(0, 1).toUpperCase()}
        </span>
        <span class="tile-name">{app.name}</span>
        <span class="tile-url">{app.url.replace(/^https?:\/\//, "")}</span>
        {(cpu !== null || memDisplay !== null) ? (
          <span class="tile-metrics">
            {cpu !== null && <span>{cpu} CPU</span>}
            {memDisplay !== null && <span>{memDisplay}</span>}
          </span>
        ) : (
          <span class="tile-metrics tile-metrics-empty">Buka</span>
        )}
      </button>
      <div class="tile-actions">
        {onMoveUp && (
          <button type="button" class="icon-btn" aria-label={`Naikkan ${app.name}`} disabled={!canMoveUp} onClick={onMoveUp}>
            ↑
          </button>
        )}
        {onMoveDown && (
          <button type="button" class="icon-btn" aria-label={`Turunkan ${app.name}`} disabled={!canMoveDown} onClick={onMoveDown}>
            ↓
          </button>
        )}
        {onEdit && (
          <button type="button" class="icon-btn" aria-label={`Edit ${app.name}`} onClick={() => onEdit(app)}>
            ✎
          </button>
        )}
        {onDelete &&
          (confirming ? (
            <span class="confirm-inline">
              <span>Hapus?</span>
              <button
                type="button"
                class="confirm-yes"
                onClick={() => {
                  setConfirming(false);
                  onDelete(app);
                }}
              >
                Ya
              </button>
              <button type="button" onClick={() => setConfirming(false)}>
                Batal
              </button>
            </span>
          ) : (
            <button type="button" class="icon-btn" aria-label={`Hapus ${app.name}`} onClick={() => setConfirming(true)}>
              ×
            </button>
          ))}
      </div>
    </div>
  );
}
