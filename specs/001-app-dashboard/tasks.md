---
description: "Task list for HomeServer App Dashboard feature"
---

# Tasks: HomeServer App Dashboard & Launcher

**Input**: [Design documents](./)

**Prerequisites**: [plan.md](./plan.md) (required), [spec.md](./spec.md) (required), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/ipc.md](./contracts/ipc.md), [contracts/config-schema.md](./contracts/config-schema.md), [quickstart.md](./quickstart.md)

**Tests**: INCLUDED. Constitution Principle III (Test-First untuk logic bermakna) mewajibkan unit test untuk logic terukur: normalisasi URL, parsing header probe, auth, config store, metrics matcher. UI/glue code divalidasi manual via quickstart scenarios.

**Organization**: Tasks dikelompokkan per user story agar tiap story bisa diimplement dan dites independen.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Bisa paralel (file berbeda, tidak depend task yang belum selesai)
- **[Story]**: US1, US2, US3, US4 sesuai spec.md
- Path persis seperti di plan.md Project Structure

## Path Conventions

Dua-crate Tauri 2 (per plan.md): `src/` frontend (Preact+TS), `src-tauri/` backend Rust.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Bootstrap proyek Tauri 2 + Preact + Vite, struktur dua crate

- [X] T001 Scaffold proyek Tauri 2 dengan template Preact-TS di repo root: `npm create tauri-app@latest` (atau manual: package.json, vite.config.ts, tsconfig.json, src-tauri/ dengan tauri.conf.json, Cargo.toml) per plan.md Project Structure; verifikasi `npm run tauri dev` membuka window kosong
- [X] T002 Tambah dependencies backend di src-tauri/Cargo.toml: `argon2`, `reqwest` (rustls, json feature), `bollard`, `serde`/`serde_json`, `uuid`; dan frontend deps di package.json: preact, typescript, vitest — versi terbaru stabil
- [X] T003 [P] Set CSP strict + konfigurasi window (title, size) di src-tauri/tauri.conf.json; capabilities minimal di src-tauri/capabilities/ (opener permission; TANPA http/fs untuk webview — semua via IPC)
- [X] T004 [P] Configure Vitest (vitest.config.ts, "test" script di package.json) dan struktur test Rust (src-tauri/tests/ dengan test stub store/auth/url)

**Checkpoint**: `npm run tauri dev` jalan, `cargo test` hijau (stub), `npm test` hijau (stub)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Infrastruktur inti yang memblokir semua user story: config store, model App, auth, IPC skeleton, event broadcast

**⚠️ CRITICAL**: Tidak ada user story yang mulai sebelum fase ini selesai

- [X] T005 Implementasi config store di src-tauri/src/store.rs: struct AppConfig/App/AuthConfig sesuai data-model.md (semua field + validation rules: App.name unik case-insensitive, App.url valid http/https, App.order kontinu, dockerHost nullable), load saat start, atomic write (temp file + rename), corrupt → backup `config.corrupt-<unix-ms>.json` + mulai dokumen baru; unit test di src-tauri/tests/store_test.rs (roundtrip, atomic, corrupt recovery, order normalization)
- [X] T006 [P] Implementasi auth module di src-tauri/src/auth.rs: setup (hash Argon2id Argon2::default → PHC string), login (verify + generate session token hex-64 dari OS CSPRNG + persist), check (validasi token + needsSetup), logout implisit via token invalid; unit test di src-tauri/tests/auth_test.rs (hash/verify ok/gagal, token unik per login, expiry)
- [X] T007 [P] Implementasi URL normalizer di src-tauri/src/probe.rs (fungsi `normalize_url`): tanpa scheme → `http://`, buang trailing slash (kecuali ada path), wajib host, parse http/https; unit test (case tabel: `192.168.1.10:8096`, `http://x/y/`, `bukan url`, hostname, Tailscale IP 100.x.y.z)
- [X] T008 Definisikan semua IPC commands skeleton di src-tauri/src/lib.rs + src-tauri/src/commands/mod.rs sesuai contracts/ipc.md: auth_setup/auth_login/auth_check, app_list/app_add/app_update/app_delete/app_reorder, settings_get/settings_set, probe_now, metrics_now, open_external (stub return dulu, wiring store+auth; error string user-friendly per contract)
- [X] T009 Frontend typed IPC wrappers + session state di src/lib/ipc.ts dan src/lib/session.ts: invoke wrappers per contracts/ipc.md, tangkap error "Session expired" → redirect login; unit test Vitest di src/lib/ipc.test.ts (mock invoke: mapping payload, error redirect)
- [X] T010 Router minimal + shell app di src/main.tsx + src/App.tsx: tiga state (needsSetup → Login, invalid session → Login, valid → Dashboard shell kosong), top-level layout, styles.css dasar (dark-friendly)
- [X] T011 Background probe/metrics loop Rust-side di src-tauri/src/lib.rs: tauri async_runtime spawn interval 30s konstanta, panggil probe_all + metrics_all, broadcast event `probe-update`/`metrics-update` sesuai contracts/ipc.md Scheduling section; guard: tidak overlap cycle

**Checkpoint**: cargo test hijau semua module; app start → router ke Login (needsSetup) karena config kosong

---

## Phase 3: User Story 1 — Buka web app dari dashboard (P1) 🎯 MVP

**Goal**: Daftar app (status live) + klik → embedded view berfungsi + back button

**Independent Test**: Tambah 2 web app dummy port berbeda via konfigurasi, klik masing-masing di dashboard, keduanya tampil + interaksi penuh di embedded view, back kembali ke daftar (quickstart S3)

### Tests for User Story 1

- [X] T012 [P] [US1] Unit test embed decision + header parser di src-tauri/tests/probe_test.rs: dari raw headers (`x-frame-options: DENY/SAMEORIGIN`, CSP `frame-ancestors 'none'`/`'self'`/explicit) → `embedBlocked: true/false`; reachable/timeout/down cases
- [X] T013 [P] [US1] Vitest komponen AppList/AppCard render + klik di src/components/AppList.test.tsx: render status dot (up/down/unknown), klik card → callback dengan app id

### Implementation for User Story 1

- [X] T014 [US1] Implementasi probe_all di src-tauri/src/probe.rs: reqwest GET (timeout 3s) tiap app url, update status up/down + lastCheckedAt, deteksi embedBlocked dari headers (parser T012); wiring ke command probe_now; tests T012 pass
- [X] T015 [P] [US1] Frontend AppList + AppCard di src/components/AppList.tsx + src/components/AppCard.tsx: render daftar terurut `order` (data-model.md App.order), status dot + nama + indikator metrics (null-safe per data-model.md App.metrics), empty state (FR "daftar kosong"), search box filter klien-side, klik → open app
- [X] T016 [US1] EmbedView Windows di src/components/EmbedView.tsx: invoke command `embed_open` (command baru di src-tauri/src/commands/embed.rs — child WebviewWindow `WebviewUrl::External` + top bar host via window kedua kecil, ATAU split-view multiwebview per research R2) dengan fallback UI di host window; back button → close/embed_close; embed decision dari probe (embedBlocked → error state + tombol buka eksternal sesuai FR-011)
- [X] T017 [US1] Error & down handling di EmbedView + AppCard: app down → pesan jelas + back (FR-013, SC-004); app embedBlocked → panel penjelasan + tombol "Buka di browser eksternal" (invoke open_external)
- [X] T018 [US1] Live update: frontend subscribe event `probe-update`/`metrics-update` → update daftar tanpa refresh manual (FR-010); wiring status dari foundational loop T011 ke AppList state

**Checkpoint**: Story 1 lengkap: buka app, back, ganti app, app down dkk. tampil benar; quickstart S3 sebagian besar pass (kecuali Android)

---

## Phase 4: User Story 2 — Tambah app baru secara dinamis (P2)

**Goal**: Form add app (nama, alamat, opsi container/openExternal) → muncul + bisa dibuka tanpa restart

**Independent Test**: Isi form dengan app dummy jalan → muncul di daftar, bisa dibuka embedded; input invalid → ditolak dengan pesan (quickstart S2)

### Tests for User Story 2

- [X] T019 [P] [US2] Vitest AppForm di src/components/AppForm.test.tsx: validasi client-side (nama kosong, URL invalid, duplikat via error server), submit success callback
- [X] T020 [P] [US2] Unit test app_add/app_update validation di src-tauri/tests/commands_test.rs: nama duplikat case-insensitive ditolak, URL invalid ditolak, normalisasi URL diterapkan, order append benar, partial update + reset status saat url berubah (data-model.md App.status state transitions)

### Implementation for User Story 2

- [X] T021 [US2] Implementasi app_add/app_update/app_delete/app_reorder logic di src-tauri/src/commands/apps.rs (wiring store T005 + normalizer T007; validasi penuh per contracts/ipc.md termasuk duplicate name case-insensitive, normalisasi, reset status saat url edit; reorder = tulis ulang order 0..N-1)
- [X] T022 [P] [US2] AppForm di src/components/AppForm.tsx: fields nama, url, container opsional (data-model.md App.container), checkbox openExternal (data-model.md App.openExternal); mode add & edit; tampilkan error server di dekat field
- [X] T023 [US2] Integrasi daftar: tombol tambah di AppList → buka AppForm; simpan → invoke app_add → refresh list; quickstart S2 pass

**Checkpoint**: Story 1 + 2: daftar + buka + tambah berfungsi end-to-end

---

## Phase 5: User Story 3 — Akses via Tailscale (P2)

**Goal**: Fungsi penuh via IP Tailscale tanpa konfigurasi tambahan

**Independent Test**: Perangkat via Tailscale buka dashboard → login, daftar, embedded jalan seperti LAN (quickstart S8)

### Implementation for User Story 3

- [X] T024 [US3] Verifikasi & perbaikan akses Tailscale: pastikan tidak ada hardcoded localhost/origin assumption di frontend (src/lib/ipc.ts, EmbedView), probe reqwest jalan ke URL apapun yang user isi (sudah dirancang begitu); test manual S8 + dokumentasikan di quickstart bila ada fix
- [X] T025 [P] [US3] Android cleartext: set `usesCleartextTraffic=true` untuk release di gen/android (AndroidManifest.xml / network security config) per research R5; tambah permission `ACCESS_LOCAL_NETWORK` bila target Android 17+ devices

**Checkpoint**: Story 1+2 berfungsi via Tailscale IP; S8 pass

---

## Phase 6: User Story 4 — Kelola daftar app: edit, hapus, urutkan (P3)

**Goal**: Edit alamat/nama, hapus dengan konfirmasi, reorder persisten

**Independent Test**: Edit alamat → app buka alamat baru; hapus (konfirmasi) → hilang permanen; reorder → urutan tersimpan setelah restart (quickstart S6)

### Tests for User Story 4

- [X] T026 [P] [US4] Unit test reorder/delete semantics di src-tauri/tests/store_test.rs (extend): reorder partial/mismatch id array → error; delete → order re-normalized; perubahan persist setelah reload store
- [X] T027 [P] [US4] Vitest AppForm edit-mode + konfirmasi delete di src/components/AppForm.test.tsx (extend) dan src/components/AppList.test.tsx (extend): prefill fields saat edit, delete confirmation flow

### Implementation for User Story 4

- [X] T028 [US4] Edit flow: tombol edit per AppCard → AppForm prefill (nama/url/container/openExternal) → invoke app_update; status reset + metrics null saat url berubah (data-model.md App.status, App.metrics) — tampil di UI
- [X] T029 [US4] Delete flow: tombol hapus per AppCard → dialog konfirmasi → invoke app_delete → hilang dari daftar (FR-007)
- [X] T030 [US4] Reorder UI di src/components/AppList.tsx: tombol naik/turun per card (v1; drag nice-to-have) → invoke app_reorder dengan orderedIds lengkap → persist (FR-008, SC-003)
- [X] T031 [US4] Prefs eksternal per-app: toggle openExternal di AppForm (FR-011 preferensi) → klik app openExternal=true langsung invoke open_external, skip embedded

**Checkpoint**: Semua story berfungsi; quickstart S1–S6 pass

---

## Phase 7: User Story Tambahan — Login/setup + metrics (Cross-story, dari FR-014/FR-016)

**Purpose**: Auth UX lengkap dan metrics CPU/RAM — foundation sudah ada sejak Phase 2, ini user-facing completion-nya

- [X] T032 [P] [US2] Login.tsx di src/components/Login.tsx: wizard setup password pertama (min 8 chars, konfirmasi password) + login form; error "Incorrect password" tampil; sukses → simpan token ke session state (FR-014, SC-001 flow)
- [X] T033 [US4] Settings dockerHost: UI field di AppForm/Settings section → invoke settings_get/settings_set; metrics global toggle (null = off) (contracts/ipc.md)
- [X] T034 [US4] Implementasi metrics.rs penuh: bollard connect dockerHost, one-shot stats per container (stream=false), CPU% formula (cpu_stats vs precpu_stats), memory_bytes; matcher container name exact (data-model.md App.container) fallback published-port dari App.url; wiring metrics_now command; unit test matcher di src-tauri/tests/metrics_test.rs (mock stats JSON: name match, port match, no match → null)
- [X] T035 [US4] Metrics display di AppCard: CPU% + RAM human-readable (format helper di src/lib/format.ts + unit test src/lib/format.test.tsx), "n/a" saat null (FR-016); metrics event → live update
- [X] T036 [P] [US4] Anti-embed preference auto-suggest: setelah probe deteksi embedBlocked, tawarkan toggle "selalu buka eksternal" di error panel → app_update openExternal=true (FR-011 lanjutan)

**Checkpoint**: quickstart S1, S7 pass penuh

---

## Phase 8: Polish & Cross-Cutting

**Purpose**: Android build, validasi akhir, kebersihan

- [X] T037 [P] Smoke build Android: `npm run tauri android init` + build debug APK per research R5 prereqs; verifikasi argon2/bollard/reqwest compile clean aarch64-linux-android (risiko #1 research.md)
- [X] T038 [P] iOS-style polish: icon, window min-size, scrollbar, keyboard navigation daftar (arrow keys), loading states
- [X] T039 Final validation: jalankan seluruh quickstart.md S1–S8 di Windows; catat hasil per skenario; fix kecil yang ditemukan
- [X] T040 Update README.md singkat: apa ini, cara dev (`npm run tauri dev`), cara build Windows/Android, peringatan Docker API security (research R4), catatan Tailscale

**Checkpoint**: APK debug Android ter-build; S1–S8 documented pass; siap `/speckit-implement` selesai → review

---

## Dependencies & Execution Order

### Phase Dependencies

- Setup (1) → Foundational (2) → US1 (3) → US2 (4) → US3 (5) → US4 (6) → Extra (7) → Polish (8)
- Foundational MEMBLOKIR semua user story
- US3 (Tailscale) tergantung US1+US2 ada yang bisa dites; bisa dikerjakan kapan pun setelah US2
- Phase 7 butuh foundational (auth store T006) + US2 (AppForm T022 untuk settings UI); bisa interleaved setelah US4

### User Story Dependencies

- US1: butuh foundational semua (store, probe, router, loop)
- US2: butuh store + normalizer (foundational); tidak butuh US1 selesai untuk DI-TEST (validasi via unit tests), tapi UX butuh AppList ada → praktisnya setelah US1
- US3: verifikasi + config; tergantung US1+US2 functional
- US4: butuh US2 (AppForm, commands apps) — edit/hapus/reorder memperluas add flow

### Within Each Story

- Tests dulu (harus gagal), baru implementasi
- Rust module sebelum wiring IPC
- Komponen frontend sebelum integrasi daftar

### Parallel Opportunities

- Foundational: T006, T007 paralel dengan T005; T008-T010 setelah T005-T007
- US1: T012+T013 paralel; T015 paralel dengan T014
- US2: T019+T020 paralel; T022 paralel dengan T021
- US4: T026+T027 paralel; T028-T031 kebanyakan file berbeda
- Phase 7: T032, T033, T036 paralel; T034 Rust-side paralel dengan frontend T035
- Polish: T037, T038, T040 paralel

---

## Parallel Example: Foundational Phase

```bash
# Setelah T005 (store) beres di main thread implementer:
Task: "T006 auth.rs + auth_test.rs"      # subagent 1
Task: "T007 normalize_url + probe_test.rs" # subagent 2
# T008 (IPC skeleton) butuh store+auth+probe signatures → setelah keduanya
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Selesaikan Phase 1–2 (setup + foundational)
2. US1 → **STOP & VALIDATE**: buka app dummy via embedded, back, live status
3. Demo-able: dashboard hidup yang bisa buka Jellyfin dkk.

### Incremental Delivery

1. Foundation → 2. US1 (MVP: buka app) → 3. US2 (tambah app) → 4. US3 (Tailscale verify) → 5. US4 (kelola) → 6. Auth+metrics UX (7) → 7. Polish (8)

### Delegation Notes (per user global rules)

- Eksekusi tiap task coding → sub-agent model `sonnet`; pencarian/eksplorasi → `haiku`
- Task [P] dalam satu phase bisa di-dispatch paralel
- Implementer wajib baca design docs di specs/001-app-dashboard/ sebelum task, cite data-model.md field constraints saat relevan

---

## Notes

- Tests included per Constitution Principle III: logic bermakna test-first; UI manual via quickstart
- [P] = file berbeda + tidak depend incomplete task
- Commit per task atau logical group
- Checkpoint tiap phase = validasi story independen
- Android (US3 T025, T037) butuh Android Studio + NDK prereqs (research R5 checklist)
