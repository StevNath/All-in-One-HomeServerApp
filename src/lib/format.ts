export function formatCpu(v: number | null): string | null {
  if (v === null || !Number.isFinite(v)) return null;
  return `${v.toFixed(1)}%`;
}

export function formatBytes(n: number): string {
  if (!Number.isFinite(n) || n <= 0) return "0 B";
  if (n < 1024) return `${n} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let val = n;
  for (const unit of units) {
    val /= 1024;
    if (val < 1024) return `${val.toFixed(1)} ${unit}`;
  }
  return `${val.toFixed(1)} ${units[units.length - 1]}`;
}
