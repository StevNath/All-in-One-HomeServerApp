# Data Model: HomeServer App Dashboard & Launcher

Derivation of [spec.md](./spec.md) Key Entities. Storage format contract: [contracts/config-schema.md](./contracts/config-schema.md).

## Entities

### App

Satu web app di homeserver yang terdaftar di dashboard.

| Field | Type | Required | Validation | Notes |
|---|---|---|---|---|
| `id` | string (uuid v4) | yes | unik, stabil lintas rename | Identitas internal; nama boleh berubah, id tidak |
| `name` | string | yes | non-kosong setelah trim, unik (case-insensitive) antar app, 1–64 chars | Nama tampilan di dashboard |
| `url` | string | yes | harus parse sebagai URL http/https setelah normalisasi; host wajib | Alamat app; normalisasi: tanpa scheme → `http://`, buang trailing `/` kecuali ada path |
| `openExternal` | boolean | yes | default `false` | Preferensi per-app: selalu buka di browser eksternal (skip embedded view) — FR-011 |
| `container` | string \| null | yes | default `null`; non-null = nama container non-kosong | Nama Docker container untuk metrics matching (exact match); null → auto-match by published port dari `url` (research R4) |
| `order` | number | yes (di-normalisasi saat save) | integer ≥ 0, unik antar app, kontinu (0..N-1) | Urutan tampil; di-normalisasi ulang tiap reorder/tambah/hapus |
| `status` | enum `unknown \| up \| down` | yes | default `unknown` saat baru dibuat | Hasil probe terakhir; runtime-only, tidak perlu di-config file tapi boleh tersimpan |
| `lastCheckedAt` | timestamp \| null | yes | ISO 8601 | Kapan terakhir diprobe; null = belum pernah |
| `metrics` | Metrics \| null | yes | null = tidak tersedia | Lihat di bawah; best-effort |

**Uniqueness rules**: `id` unik global; `name` unik case-insensitive (form menolak duplikat dengan pesan jelas — edge case spec); dua app boleh menunjuk URL yang sama (user keputusan).

**State transitions (status)**: `unknown → up` (probe sukses), `unknown → down` (probe gagal), `up ↔ down` (probe cycle), reset ke `unknown` saat `url` diedit (alamat baru belum diketahui).

### Metrics (value object, embedded di App)

| Field | Type | Notes |
|---|---|---|
| `cpuPercent` | number \| null | 0–100, satu desimal; null = tidak tersedia cycle ini |
| `memoryBytes` | number \| null | RSS container dalam bytes |
| `sampledAt` | timestamp | Kapan sample diambil |

Metrics best-effort (FR-016, clarify Q3): jika sumber metrics tidak tersedia untuk app tertentu (bukan container Docker, atau endpoint metrics tidak reachable), `metrics = null` dan dashboard tetap menampilkan status hidup/mati — tidak pernah gagal karena metrics kosong.

### AuthConfig (penyimpanan, bukan entitas UI)

| Field | Type | Notes |
|---|---|---|
| `passwordHash` | string | Argon2id hash dari password setup pertama; plaintext tidak pernah disimpan |
| `sessionToken` | string | Random token 32 bytes (hex), dibuat saat login sukses; menghapus token = logout semua perangkat |

### AppConfig (root dokumen konfigurasi)

| Field | Type | Notes |
|---|---|---|
| `version` | number | Skema versi, mulai `1`; migrasi sederhana forward-only |
| `dockerHost` | string \| null | URL Docker Engine API (mis. `http://192.168.1.10:2375`); null = metrics disabled global |
| `apps` | App[] | Diurutkan berdasarkan `order` |
| `auth` | AuthConfig \| null | null = belum setup (first-run: tampil wizard set password) |

## Relationships

- AppConfig `1 → *` App (parent file config; tidak ada referensi antar App).
- App `1 → 0..1` Metrics (embedded value object, bukan entitas terpisah).
- Tidak ada entitas lain: tidak ada User (single-user), tidak ada Group/Tag (YAGNI v1).

## Persistence rules (FR-009)

- Satu file JSON di app data dir (lokasi per platform: `%APPDATA%` di Windows, app-private files dir di Android — path ditentukan Tauri path API).
- Tulis atomic (write temp file + rename) tiap mutasi (add/edit/delete/reorder/login/setup) — crash saat write tidak boleh merusak config lama.
- Load saat app start; jika file corrupt/unparseable: backup file rusak ke `<config>.corrupt-<timestamp>`, mulai dengan config kosong + wizard setup (password harus diset ulang) — data loss terkontrol dan terdeteksi, bukan crash loop.
- `status`, `lastCheckedAt`, `metrics` boleh di-persist (nice-to-have: daftar langsung berisi status terakhir saat app dibuka) tapi tidak boleh memicu write config tiap probe cycle (write-on-mutation saja; status yang tampil di runtime di-cache in-memory dan hanya memperbarui UI).
