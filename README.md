# HomeServer App

Aplikasi desktop (Windows + Android) berbasis Tauri 2 yang me-wrap semua web app di homeserver: dashboard menampilkan daftar app (nama, status hidup/mati, CPU/RAM), tiap app bisa dibuka embedded (Windows: child webview native yang bypass X-Frame-Options; Android: iframe dengan fallback browser eksternal), ditambah/diedit/dihapus/diurutkan secara dinamis, dengan gerbang login satu password (Argon2id, session token persisten). Metrics via Docker Engine API (bollard) best-effort. Akses via LAN maupun Tailscale bekerja sama tanpa konfigurasi tambahan.

## Fitur

- Dashboard daftar app dengan status hidup/mati dan metrics CPU/RAM (opsional via Docker API).
- Embedded view: Windows pakai child webview native; Android pakai iframe dengan fallback buka di browser eksternal.
- Tambah, edit, hapus (dengan konfirmasi), dan urutkan ulang app.
- Login satu password (Argon2id) + session token persisten.
- Jalan di LAN maupun Tailscale tanpa konfigurasi tambahan.
- Target Windows 10/11 (WebView2) dan Android 10+.

## Dev quickstart

```bash
npm install
npm run tauri dev      # jalankan app desktop
npm test               # unit test frontend (Vitest)
cd src-tauri && cargo test   # unit test Rust
```

## Build

- Windows: `npm run tauri build`
- Android:
  1. Prasyarat (research R5): Android Studio (platform 37, build-tools, NDK 29.0.13846066), env vars `JAVA_HOME`/`ANDROID_HOME`/`NDK_HOME`, dan target rustup:
     ```bash
     rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
     ```
  2. Inisialisasi project Android: `npm run tauri android init`
  3. Patch manifest (cleartext HTTP ke LAN/Tailscale + permission local network Android 17+): jalankan `scripts/prepare-android.sh` dari root repo setelah `android init`.
  4. Dev / build:
     ```bash
     npm run tauri android dev
     npm run tauri android build -- --apk
     ```

## Catatan keamanan

- Password disimpan sebagai hash Argon2id (PHC string) di config; password plaintext tidak pernah ditulis.
- **Docker API tanpa TLS = root on host.** Bind port 2375 hanya ke interface LAN/Tailscale terpercaya dan blok dari VLAN lain. Jangan pernah expose ke internet. Hardening (2376 + TLS, atau socket-proxy read-only) disarankan untuk produksi.
- Konfigurasi tersimpan di app data dir sebagai `config.json` (`app list`, `dockerHost`, password hash, session token).
- Probes di Android hanya berjalan saat app di foreground (throttle background Android 15+).
