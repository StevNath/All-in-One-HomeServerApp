# Research: HomeServer App Dashboard

Phase 0 output. Format per keputusan: Decision / Rationale / Alternatives considered. Sumber eksternal ditautkan.

## R1 — Framework desktop (Windows + Android, webview native)

**Decision**: Tauri 2 (Rust backend + webview native per-platform). Frontend Preact + TypeScript via Vite.

**Rationale**: Tauri 2 adalah satu-satunya framework web-hybrid mainstream dengan Android support first-class (sejak v2 stabil). Binary kecil, memori rendah, webview native (WebView2 di Windows, System WebView di Android) pas untuk embedded view. Rust side bisa handle fs atomic write, Argon2, HTTP probe, Docker API tanpa server perantara. Toolchain dev machine terverifikasi: Node 24.21, Rust 1.99, tauri-cli 2.13.1.

**Alternatives considered**:
- **Electron** — tidak support Android; bundle besar (Chromium di dalam). Ditolak karena requirement Android.
- **React Native / Flutter** — webview embedding external URL tidak idiomatik dan bisa dipakai, tapi UI dashboard jadi rebuild per-platform thinking; Tauri web app model lebih langsung untuk "dashboard + embedded web".
- **Pure native (WinUI + Kotlin)** — dua codebase; overkill untuk single-dev homelab app.

## R2 — Teknik embedded view untuk web app eksternal

**Decision**: Split view per-platform, dipilih runtime per app via header probe (Rust `reqwest` GET start URL, cek `x-frame-options` + CSP `frame-ancestors`):
- **Windows**: top bar host (back button, judul) + **child webview native** loading app URL langsung (`WebviewUrl::External`). Webview top-level **bypass X-Frame-Options/frame-ancestors** — header itu hanya membatasi iframe, bukan navigasi top-level. Semua app bisa di-embed.
- **Android**: wry memperlakukan System WebView sebagai singleton — child webview/multiwindow belum didukung (issue upstream terbuka, tanpa ETA). Fallback: **iframe** dengan CSP `frame-src` diizinkan; app yang menolak embed → **buka di browser eksternal** (system intent).
- **Backstop semua platform**: jika load gagal/blank → tombol "buka di browser eksternal".

**Rationale**: Teknik native webview adalah keunggulan Tauri vs dashboard web (Organizr/Homepage iframe selalu kena dinding X-Frame-Options). Desktop dapat embed universal; Android menerima keterbatasan iframe dengan fallback eksplisit yang sudah dispesifikasikan (FR-011 preferensi per-app "selalu buka eksternal" jadi jalur utama untuk app strict di Android). Header preflight pada HTML response actual start URL sebagai heuristik pilih strategi; headers bisa berbeda per route/auth state, jadi tetap ada backstop runtime.

**Alternatives considered**:
- **iframe di semua platform** — diblokir X-Frame-Options untuk banyak app (Jellyfin dkk.); cookie/CSRF quirks. Ditolak untuk Windows.
- **Full-window navigasi + history back** — kehilangan top bar persisten; variasi trivial dari keputusan, bukan primary.
- **Reverse-proxy header stripping** (Solusi Organizr klasik) — user harus reconfigure nginx/Caddy per app; di luar scope app, dicatat di docs sebagai remedy Android.

**Sumber**: [MDN X-Frame-Options](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/X-Frame-Options), [MDN frame-ancestors](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Content-Security-Policy/frame-ancestors), [tauri multiwebview PR #8280](https://github.com/tauri-apps/tauri/pull/8280), [Android singleton webview #11794](https://github.com/tauri-apps/tauri/issues/11794), [multiwindow #15857](https://github.com/tauri-apps/tauri/issues/15857), [tauri CSP docs](https://v2.tauri.app/security/csp/), [Organizr #1153](https://github.com/causefx/Organizr/issues/1153)

## R3 — Auth (password + session persisten)

**Decision**: Argon2id via crate `argon2` (RustCrypto), `Argon2::default()` (m=19 MiB, t=2, p=1 — OWASP minimum). Hash PHC string disimpan verbatim di config. Session: token random 32 bytes dari OS CSPRNG saat login; yang dipersist adalah **token** (bukan password) + expiry di config file; auto-login saat token valid. **Tanpa keyring, tanpa store plugin, tanpa stronghold.** Config JSON ditulis Rust-side via `std::fs` ke `app_data_dir()` (sandboxed per-app di Android, tanpa setup ekstra).

**Rationale**: Argon2id = rekomendasi OWASP saat ini; crate pure-Rust, tanpa C/Ring dep — tidak ada issue compile Android terbuka di RustCrypto. `keyring` v3: Windows native tapi Android KeyStore belum masuk crate-level support (PR #291/#292 ditutup tanpa merge Jan 2026) — foundation rapuh, ditolak. Token random di file app-private memenuhi requirement "password tidak pernah plaintext" (yang disimpan hash; token bukan password). `tauri-plugin-store` hanya berharga jika frontend akses config langsung — semua logic auth ada di Rust commands, jadi tidak dibutuhkan.

**Gotchas untuk tasks**: set CSP strict di tauri.conf.json (proteksi off by default; Tauri auto-inject nonce ke script-src); simpan PHC string utuh; smoke build `aarch64-linux-android` untuk argon2 sebagai task awal.

**Alternatives considered**: `bcrypt` (jalan di Android tapi KDF legacy); OS keyring dua platform (Android unstable, ditolak); `tauri-plugin-stronghold` (maintained tapi overkill untuk 1 hash + 1 token); `tauri-plugin-store` (ditunda, opsi kalau frontend nanti butuh akses config).

**Sumber**: [OWASP Password Storage](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html), [argon2 crate](https://docs.rs/argon2/latest/argon2/), [keyring-rs](https://github.com/hwchen/keyring-rs), [tauri store plugin](https://v2.tauri.app/plugin/store/), [tauri CSP](https://v2.tauri.app/security/csp/)

## R4 — Metrics CPU/RAM per app

**Decision**: Docker Engine API via crate `bollard` (~0.22) over TCP (`http://<server>:2375`), one-shot polling (`stream=false`), best-effort per app. App non-container: status only (metrics = null). Mapping app→container: field opsional `container` (nama container exact match); fallback auto-match by published port dari URL app.

**Rationale**: Endpoint resmi `GET /containers/{id}/stats` dengan formula CPU%/memory siap pakai; bollard maintained, TCP+TLS via rustls, tokio sudah ada di Tauri. Pattern mainstream homelab (Homepage `showStats`, Glance, Dockge semua remote ke API ini). Bare process fallback sesuai clarify Q3 (best-effort).

**Keamanan (penting, dokumentasi wajib di quickstart/tasks)**: Docker API tanpa TLS = effectively root on host. Docker sendiri mem-warning remote access tanpa TLS. Mitigasi v1: bind 2375 hanya ke interface LAN/Tailscale terpercaya + firewall dari VLAN lain; dokumentasikan opsi hardening (2376+TLS atau socket-proxy read-only) sebagai catatan. Jangan expose ke internet.

**Alternatives considered**:
- **cgroup over SSH** — berat (keys, cgroup v1/v2 divergence). Ditolak.
- **App self-metrics /metrics** — harus sentuh tiap image; app-specific. Escape hatch later.
- **Agent (Beszel/Glances)** — solid tapi extra service to deploy untuk single-user v1. Reconsider kalau mau history graphs / multi-host.
- **Port matching vs name label** — name label rapuh (compose prefixes); explicit name + port fallback paling reliable.

**Sumber**: [Docker remote access](https://docs.docker.com/engine/daemon/remote-access/), [Engine API v1.47](https://docs.docker.com/reference/api/engine/version/v1.47.yaml), [bollard](https://lib.rs/crates/bollard), [Homepage docker config](https://gethomepage.dev/configs/docker/), [Beszel](https://beszel.dev/), [Glance](https://github.com/glanceapp/glance/blob/main/docs/configuration.md)

## R5 — Android build & networking (cleartext HTTP, Tailscale, probe LAN)

**Decision**: Feasible dengan 3 perubahan kecil. (1) Release APK butuh `usesCleartextTraffic=true` di `gen/android/app/src/main/AndroidManifest.xml` (template default: debug=true, release=false) — WebView Android menolak `http://` LAN tanpa ini. (2) Multiwebview Android butuh **12L (API 32)+**; Android 10/11 → jalur fallback iframe (R2) otomatis jadi jalur utama di sana; runtime check `app.supportsMultipleWindows`. (3) Rust reqwest (raw TCP) tidak lewat Java HTTP stack → probe HTTP cleartext ke LAN IP `192.168.x.x` dan Tailscale `100.x.y.z` jalan tanpa policy; target Android 17+ device: tambah permission `ACCESS_LOCAL_NETWORK` untuk release. Selalu pakai IP numerik, bukan `foo.local`.

**Rationale**: tauri-cli 2.13 auto-install NDK 29 + platform android-37; bundled JBR Android Studio jadi JDK; 4 rustup Android targets; output APK universal atau `--split-per-abi` (arm64 ~10–20 MB est.), sideload-friendly. Opener plugin Android cukup untuk buka browser eksternal. Config write di app-private dir tanpa permission tambahan.

**Gotchas untuk tasks**: probes jalan foreground saja (Android 15+ throttle background network); mDNS `.local` tidak reliable → form tambah app advise IP; env vars `JAVA_HOME`/`ANDROID_HOME`/`NDK_HOME`.

**Prereqs Windows dev machine**: Android Studio (platform 37, build-tools, NDK 29.0.13846066); env vars; `rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`; `cargo tauri android init`.

**Catatan risiko**: klaim reqwest-cleartext dideduksi dari semantics docs Android (belum empiris on-device); ukuran APK estimasi. Verify saat smoke build pertama di tasks.

**Sumber**: [tauri prerequisites](https://v2.tauri.app/start/prerequisites/), [mobile multiwindow](https://v2.tauri.app/learn/mobile-multiwindow/), [opener plugin](https://v2.tauri.app/plugin/opener/), [Android security-config](https://developer.android.com/privacy-and-security/security-config), [tauri #10506](https://github.com/tauri-apps/tauri/issues/10506), [#16651](https://github.com/tauri-apps/tauri/issues/16651)

## Konfigurasi tambahan yang muncul dari riset

- `dockerHost` (opsional, global config, bukan per-app): `http://<server>:2375`. Kosong/null = metrics disabled globally (semua metrics null). Disimpan di AppConfig root (`dockerHost: string | null`).
- `container` (opsional, per-app): nama Docker container exact match untuk metrics; fallback auto-match by published port dari URL app (R4).
- Settings layar minimal v1: cukup satu input `dockerHost` + (opsional) per-app container name di form edit app. Tidak ada settings lain (YAGNI).

## Ringkasan risiko (untuk tasks.md)

1. Smoke build Android (argon2 + reqwest compile, reqwest cleartext probe on-device) sejak task awal — klaim belum empiris.
2. Android 10/11: embedded view = iframe; app strict (X-Frame-Options) tidak bisa di-embed di sana → fallback browser eksternal sudah dispesifikasikan (FR-011).
3. Docker API tanpa TLS = root on host: bind ke interface terpercaya saja; hardening (TLS/socket-proxy) didokumentasikan, bukan scope v1.
4. CSP: set strict di tauri.conf.json; iframe butuh `frame-src` untuk LAN origins atau `csp: null` saat dev.
5. Header probe anti-embed = heuristik (headers bisa berbeda per route) → selalu ada backstop runtime "buka di browser".
