# Quickstart: Validasi HomeServer App Dashboard

Panduan validasi end-to-end. Prasyarat, langkah, dan hasil yang diharapkan. Referensi detail: [spec.md](./spec.md) (FR/SC), [contracts/ipc.md](./contracts/ipc.md), [data-model.md](./data-model.md).

## Prasyarat

- Dev machine Windows: Node 24+, Rust 1.99+, tauri-cli 2 (`cargo install tauri-cli --version ^2` atau `npm i -g @tauri-apps/cli`).
- Minimal 2 web app dummy yang jalan di jaringan lokal, mis. via Docker:
  - `docker run -d -p 8096:8096 jellyfin/jellyfin` (atau app lain yang ada)
  - `docker run -d -p 8080:8080 qbittt/qbittorrent` (atau `python -m http.server 9000` sebagai dummy kedua)
- Untuk test anti-embed: satu app yang mengirim `X-Frame-Options: DENY` (mis. buat `python -m http.server` sederhana dengan header custom, atau gunakan Home Assistant yang default menolak embed).
- Untuk test app mati: satu port yang tidak ada prosesnya (mis. `http://<server-ip>:9999`).

## Jalankan

```bash
npm install
npm run tauri dev          # Windows window muncul
# Android (setelah prereqs Android Studio/NDK per research.md):
npm run tauri android init
npm run tauri android dev
```

## Skenario validasi (map ke spec)

### S1 — First run & setup (FR-014)

1. Buka app pertama kali → wizard set password tampil.
2. Isi password < 8 chars → ditolak dengan pesan.
3. Isi password valid → masuk dashboard, daftar kosong dengan empty state yang menjelaskan cara tambah app.

### S2 — Tambah app dinamis (FR-004/005, SC-002)

1. Klik tambah → isi nama `Jellyfin`, alamat `192.168.1.10:8096` (tanpa scheme) → simpan.
2. App muncul di daftar dengan status (up/down) dalam beberapa detik — tanpa restart.
3. Tambah dengan nama duplikat `Jellyfin` → ditolak, pesan jelas.
4. Tambah dengan alamat `bukan url !!` → ditolak, pesan jelas.

### S3 — Buka embedded (FR-002/003, SC-001)

1. Klik app yang hidup → embedded view terbuka, interaksi penuh (login ke app itu, klik menu, scroll).
2. Bar atas dengan tombol back selalu terlihat → klik back → kembali ke daftar.
3. Buka app lain dari embedded view (via daftar) → app berganti tanpa restart.

### S4 — Anti-embed fallback (FR-011/012)

1. Klik app yang menolak embed (S4 prereq) → UI menampilkan penjelasan + tombol "Buka di browser eksternal" (bukan layar putih — SC-004).
2. Klik tombol → browser default membuka app.
3. Set preferensi per-app "selalu buka eksternal" → klik app langsung buka browser, tanpa embedded view.

### S5 — App mati (FR-013, SC-004)

1. Klik app yang portnya mati → pesan error jelas + jalan keluar (kembali), bukan blank.
2. Status di daftar berubah jadi down tanpa refresh manual (FR-010).

### S6 — Kelola daftar (FR-006/007/008, SC-003)

1. Edit alamat app ke port baru → status reset, app terbuka di alamat baru.
2. Hapus app (dengan konfirmasi) → hilang dari daftar.
3. Reorder 2 app (drag atau tombol) → urutan baru tersimpan.
4. Tutup app sepenuhnya, buka lagi → semua perubahan (daftar, urutan, auth) masih ada; login tidak diminta ulang (session persisten).

### S7 — CPU/RAM (FR-016, SC-007)

1. App Docker yang metrics-nya tersedia → CPU% + RAM tampil di kartu app, berubah antar refresh.
2. App non-Docker / tanpa metrics → kolom metrics kosong/"n/a", status tetap tampil, tidak ada error.

### S8 — Tailscale (FR-015, SC-006)

1. Perangkat kedua (HP) join Tailscale network yang sama.
2. Buka app, login (atau session masih valid), klik app → embedded view jalan seperti LAN. Tidak ada konfigurasi tambahan.

## Test otomatis

- Rust: `cargo test` di `src-tauri/` — store (load/save/corrupt-backup), auth (hash/verify), URL normalisasi, probe header parser.
- Frontend: `npm test` (Vitest) — validasi form, format CPU/RAM, state reducer daftar.
- E2E visual (S1–S8) manual via quickstart ini; `tasks.md` menentukan skenario mana yang diotomasi.
