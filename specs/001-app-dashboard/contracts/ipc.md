# Contract: Tauri IPC Commands

Satu-satunya antarmuka frontend → backend. Semua command Tauri 2 (`invoke`), payload JSON. Error dikembalikan sebagai string yang user-understandable (sudah siap ditampilkan di UI, bukan stack trace). Frontend tidak pernah akses fs/network langsung untuk operasi ini.

## Auth

### `auth_setup { password: string } → { sessionToken: string }`

First-run saja. Error jika `auth` sudah ada (`"Setup already completed"`). Validasi: password ≥ 8 chars. Menulis hash Argon2id ke config.

### `auth_login { password: string } → { sessionToken: string }`

Verifikasi Argon2id. Error generik `"Incorrect password"` (tanpa hint). Sukses → generate sessionToken baru (hex 64), persist.

### `auth_check { sessionToken: string } → { valid: boolean, needsSetup: boolean }`

Dipanggil saat app start untuk router ke login/setup/dashboard.

## App CRUD

### `app_list { sessionToken: string } → { apps: AppDto[] }`

`AppDto`: `{ id, name, url, openExternal, order, status, lastCheckedAt, metrics }` — bentuk sama dengan data-model.md. Terurut `order` naik. Error jika token invalid.

### `app_add { sessionToken, name, url, openExternal?, container? } → { app: AppDto }`

Validasi (FR-005): name non-kosong ≤ 64 chars, unik case-insensitive (`"An app named \"X\" already exists"`); url dinormalisasi (tanpa scheme → `http://`) lalu harus parse http/https (`"Invalid URL"`). `order` = append di akhir. Tidak butuh restart (FR-005).

### `app_update { sessionToken, id, name?, url?, openExternal?, container? } → { app: AppDto }`

Partial update. Jika `url` berubah: `status` reset ke `unknown`, `metrics` = null. Validasi sama dengan `app_add`.

### `app_delete { sessionToken, id } → {}`

Hapus + normalisasi ulang `order` array. (Konfirmasi hapus ditangani UI, bukan backend.)

### `app_reorder { sessionToken, orderedIds: string[] } → { apps: AppDto[] }`

Array id berisi SEMUA id dalam urutan baru; order ditulis ulang 0..N-1. Error jika array tidak match set id yang ada.

## Probe & Metrics

### `probe_now { sessionToken } → { results: { id, status, lastCheckedAt, embedBlocked? }[] }`

Probe semua app sekarang (HTTP GET ke url, timeout 3s). `embedBlocked: true` jika terdeteksi header anti-embed (`X-Frame-Options: DENY|SAMEORIGIN` atau CSP `frame-ancestors` yang menutupi origin dashboard) — dipakai UI untuk pilih strategi buka (FR-011). Hasil juga update cache in-memory.

### `metrics_now { sessionToken } → { results: { id, metrics: MetricsDto | null }[] }`

Fetch CPU/RAM best-effort per app (Docker Engine API bila dikonfigurasi — lihat research.md). `null` = tidak tersedia untuk app itu (FR-016 edge case). Tidak pernah error karena satu app gagal metrics.

## External

### `open_external { url: string } → {}`

Buka URL di browser eksternal (tauri-plugin-opener). Tanpa session check: URL berasal dari config internal.

### `settings_get { sessionToken } → { dockerHost: string | null }`

### `settings_set { sessionToken, dockerHost: string | null } → {}`

Validasi: null ATAU URL valid http. `dockerHost` null = metrics disabled. Disimpan di AppConfig root (bukan per-app).

## Scheduling

Probe + metrics berkala dijalankan Rust-side (interval default 30s, konstanta, bukan config — YAGNI). Frontend hanya panggil `probe_now`/`metrics_now` saat refresh manual atau pertama load. Timer Tauri (`tauri::async_runtime::spawn` + interval loop) di backend; hasil di-broadcast via event `probe-update` / `metrics-update` (payload sama dengan hasil command) supaya UI live update tanpa polling (FR-010).

## Session model

Token disimpan di frontend state (memory) + config file (persist). Setiap command (kecuali `auth_*` dan `open_external`) validasi token; invalid → error `"Session expired"`; UI tangkap dan redirect ke login.
