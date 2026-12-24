import { useMemo, useState } from "preact/hooks";
import type { AppDto } from "../lib/ipc";
import { AppCard } from "./AppCard";

interface AppListProps {
  apps: AppDto[];
  containerMetrics?: Map<string, { name: string; cpuPercent: number | null; memoryMb: number | null; status: string | null }>;
  onOpen: (app: AppDto) => void;
  onAdd?: () => void;
  onEdit?: (app: AppDto) => void;
  onDelete?: (app: AppDto) => void;
  onReorder?: (orderedIds: string[]) => void;
}

export function AppList({ apps, containerMetrics, onOpen, onAdd, onEdit, onDelete, onReorder }: AppListProps) {
  const [query, setQuery] = useState("");

  const sorted = useMemo(
    () => [...apps].sort((a, b) => a.order - b.order),
    [apps],
  );

  const filtered = sorted.filter((app) =>
    app.name.toLowerCase().includes(query.trim().toLowerCase()),
  );

  function move(app: AppDto, delta: -1 | 1) {
    if (!onReorder) return;
    const ids = sorted.map((a) => a.id);
    const from = ids.indexOf(app.id);
    const to = from + delta;
    if (from < 0 || to < 0 || to >= ids.length) return;
    [ids[from], ids[to]] = [ids[to], ids[from]];
    onReorder(ids);
  }

  function onCardsKeyDown(e: KeyboardEvent) {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    const cards = Array.from(
      (e.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>(".app-tile-main"),
    );
    const idx = cards.indexOf(document.activeElement as HTMLButtonElement);
    if (idx < 0) return;
    const next = cards[idx + (e.key === "ArrowDown" ? 1 : -1)];
    if (!next) return;
    e.preventDefault();
    next.focus();
  }

  if (apps.length === 0) {
    return (
      <div class="app-list">
        <div class="toolbar">
          {onAdd && (
            <button type="button" class="btn btn-primary" onClick={onAdd}>
              Tambah App
            </button>
          )}
        </div>
        <div class="empty-state glass">
          <p>Belum ada app. Tambah app pertama lewat form tambah.</p>
          <p class="field-hint">Klik tombol tambah untuk menambahkan alamat web app Anda.</p>
        </div>
      </div>
    );
  }

  return (
    <div class="app-list">
      <div class="toolbar">
        <input
          class="search-input"
          type="search"
          placeholder="Cari app..."
          aria-label="Cari app"
          value={query}
          onInput={(e) => setQuery((e.target as HTMLInputElement).value)}
        />
        {onAdd && (
          <button type="button" class="btn btn-primary" onClick={onAdd}>
            Tambah App
          </button>
        )}
      </div>
      {filtered.length === 0 ? (
        <p class="empty-state glass">Tidak ada app yang cocok dengan "{query}".</p>
      ) : (
        <ul class="tiles" onKeyDown={onCardsKeyDown}>
          {filtered.map((app) => {
            const pos = sorted.findIndex((a) => a.id === app.id);
            return (
              <li key={app.id}>
                <AppCard
                  app={app}
                  containerMetric={containerMetrics?.get(app.container ?? app.name)}
                  onOpen={onOpen}
                  onEdit={onEdit}
                  onDelete={onDelete}
                  onMoveUp={onReorder ? () => move(app, -1) : undefined}
                  onMoveDown={onReorder ? () => move(app, 1) : undefined}
                  canMoveUp={pos > 0}
                  canMoveDown={pos < sorted.length - 1}
                />
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
