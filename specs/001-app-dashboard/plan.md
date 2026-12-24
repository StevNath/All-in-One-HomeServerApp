# Implementation Plan: HomeServer App Dashboard & Launcher

**Branch**: `001-app-dashboard` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

## Summary

Aplikasi desktop (Windows + Android) berbasis Tauri 2 yang men-wrap semua web app di homeserver: dashboard menampilkan daftar app (nama, status hidup/mati, CPU/RAM), tiap app bisa dibuka embedded (Windows: child webview native yang bypass X-Frame-Options; Android: iframe dengan fallback browser eksternal), ditambah/diedit/dihapus/diurutkan secara dinamis, dengan gerbang login satu password (Argon2id, session token persisten). Metrics via Docker Engine API (bollard) best-effort. Akses via LAN maupun Tailscale bekerja sama tanpa konfigurasi tambahan.

## Technical Context

**Language/Version**: Rust 1.99 (Tauri 2 backend) + TypeScript 5.x (frontend, Vite 7)

**Primary Dependencies**: Tauri 2 (window/webview, IPC, opener plugin), Preact 10 (UI ringan), argon2 (hash password), reqwest+rustls (probe HTTP), bollard (Docker Engine API metrics), Vitest (test frontend), cargo test (test Rust)

**Storage**: File JSON di app data dir (`config.json`: app list, dockerHost, password hash, session token), ditulis Rust-side via std::fs atomic. Tidak ada database, tidak ada store plugin.

**Testing**: Vitest (unit frontend), cargo test (unit Rust: normalisasi URL, probe header parser, config store, auth), validasi manual via quickstart.md untuk e2e desktop/Android.

**Target Platform**: Windows 10/11 (WebView2), Android 10+ (System WebView; multiwebview butuh 12L+, di bawahnya fallback iframe). Tidak ada server perantara — app berjalan di perangkat user, berkomunikasi langsung ke web app di homeserver (LAN atau Tailscale).

**Project Type**: desktop-app (+ mobile via Tauri 2)

**Performance Goals**: Daftar 20 app terbuka < 1 detik (SC-005); embedded app siap < 3 detik sejak klik (SC-001); probe cycle semua app selesai < 5 detik pada 20 app.

**Constraints**: Installer/APK < 30 MB (arm64); memori idle < 150 MB; tanpa server perantara; password tidak pernah disimpan plaintext (Argon2id); Android release butuh `usesCleartextTraffic=true`; Docker API (metrics) = risiko root-on-host, dokumentasikan bind ke interface terpercaya; probes foreground-only di Android 15+.

**Scale/Scope**: Single-user, 1–50 app terdaftar, 4 layar (login/setup, dashboard, embedded view, form add/edit) + settings dockerHost minimal.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Constitution `.specify/memory/constitution.md` masih template kosong (belum di-ratify via `/speckit-constitution`) — tidak ada gate proyek yang enforce. Dicatat sebagai debt: disarankan jalankan `/speckit-constitution` sebelum `/speckit-tasks`. Tidak ada pelanggaran yang bisa dievaluasi; plan tetap mengikuti prinsip umum simplicity (YAGNI, tanpa DB, tanpa server perantara).

**Post-Phase 1 re-check**: tidak ada gate → PASS (dengan catatan di atas).

## Project Structure

### Documentation (this feature)

```text
specs/001-app-dashboard/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   ├── ipc.md           # Kontrak Tauri IPC (frontend ↔ Rust)
│   └── config-schema.md # Skema file konfigurasi persisten
└── tasks.md             # Phase 2 output (/speckit-tasks — NOT created here)
```

### Source Code (repository root)

```text
src/                          # Frontend (Vite + TypeScript + Preact)
├── main.tsx                  # Entry, router sederhana (login/dashboard/view)
├── components/
│   ├── AppList.tsx           # Daftar app + status + metrics + search
│   ├── AppCard.tsx           # Satu item app (status dot, CPU/RAM, menu)
│   ├── AppForm.tsx           # Form add/edit (nama, alamat, preferensi)
│   ├── EmbedView.tsx         # Webview embedded + fallback UI
│   └── Login.tsx             # Setup password pertama + login
├── lib/
│   ├── ipc.ts                # Typed wrappers invoke() Tauri
│   └── format.ts             # Format CPU/RAM, normalisasi tampilan URL
└── styles.css

src-tauri/                    # Rust backend (Tauri 2)
├── src/
│   ├── main.rs               # Bootstrap Tauri
│   ├── lib.rs                # Registrasi commands & plugins
│   ├── store.rs              # Load/save config JSON (atomic write)
│   ├── auth.rs               # Hash Argon2id, verifikasi password, session token
│   ├── probe.rs              # Reachability check + deteksi anti-embed (header)
│   ├── metrics.rs            # Client Docker Engine API via bollard (best-effort)
│   └── commands/             # Handler IPC: auth, app CRUD, reorder, settings, probe, metrics
├── capabilities/             # Permission Tauri (fs, shell open, http)
└── tests/                    # cargo test (store, auth, probe parsing)

.gitignore, package.json, vite.config.ts, tsconfig.json
```

**Structure Decision**: Dua crate standar Tauri 2 — `src/` frontend web dan `src-tauri/` backend Rust. Tidak ada folder backend/api terpisah karena tidak ada server; semua logika persistensi, probing, dan metrics hidup di proses Rust dan di-expose lewat IPC commands (kontrak di contracts/ipc.md).

## Complexity Tracking

> Tidak ada pelanggaran constitution yang perlu dijustifikasi.
