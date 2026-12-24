# Feature Specification: HomeServer App Dashboard & Launcher

**Feature Branch**: `001-app-dashboard`

**Created**: 2026-12-23

**Status**: Draft

**Input**: User description: "buat app yang nge-wrap semua web app di homeserver yang portnya berbeda-beda: dashboard dengan launcher, bisa buka app langsung di dalam aplikasi (embed/iframe), dan bisa tambah app baru ke dashboard secara dinamis"

## Clarifications

### Session 2026-12-23

- Q: Dashboard jalan sebagai apa di sisi user? → A: Aplikasi desktop terpisah (webview native), bukan web app di browser.
- Q: Di perangkat apa saja aplikasi desktop harus jalan? → A: Windows + Android.
- Q: Seberapa dalam pemantauan status app di dashboard? → A: Hidup/mati + metrics dasar (CPU/RAM) per app.
- Q: Apa fallback untuk app yang menolak di-embed (anti-framing)? → A: Pesan penjelas + tombol buka di browser eksternal otomatis; opsi per-app untuk selalu buka eksternal.
- Q: (implementasi feedback) Bagaimana embedded app ditampilkan? → A: DI DALAM window dashboard yang sama (in-page view dengan bar atas: nama app + tombol back), BUKAN window/child terpisah. Ganti strategi "native child window" di research R2 — iframe/in-page di semua platform; app yang menolak iframe tetap fallback browser eksternal.
- Q: Sumber data statistik server (uptime, CPU, RAM, temperature)? → A: Beszel (hub + agent) yang sudah ada di server. Dashboard menampilkan stats host dari Beszel API. Detail endpoint ditentukan di research/implementasi.

### Session 2026-12-23

- Q: Dashboard jalan sebagai apa di sisi user (browser, desktop, mobile)? → A: Aplikasi mobile di HP (native/hybrid), web app di-embed via webview di dalam app.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Buka web app dari dashboard (Priority: P1)

Pemilik homeserver membuka aplikasi dashboard, melihat daftar semua web app yang terdaftar (mis. Jellyfin port 8096, qBittorrent port 8080, Home Assistant port 8123), lalu klik salah satu app. App tersebut langsung terbuka dan bisa dipakai di dalam aplikasi dashboard (embedded view), tanpa perlu membuka browser terpisah atau mengingat port.

**Why this priority**: Ini inti dari seluruh fitur. Tanpa bisa buka app dari dashboard, dashboard tidak bernilai apa-apa.

**Independent Test**: Tambahkan 2 web app dummy di port berbeda ke konfigurasi, buka dashboard, klik masing-masing app, dan pastikan keduanya tampil dan berfungsi di dalam embedded view.

**Acceptance Scenarios**:

1. **Given** dashboard sudah berjalan dan minimal satu app terdaftar, **When** user klik app di daftar, **Then** app terbuka dalam embedded view di dalam aplikasi dan interaksinya berfungsi (klik, ketik, scroll).
2. **Given** user sedang di embedded view satu app, **When** user menekan tombol back/navigasi kembali, **Then** user kembali ke daftar dashboard tanpa menutup aplikasi.
3. **Given** user sedang membuka satu app embedded, **When** user memilih app lain, **Then** app lain terbuka menggantikan app sebelumnya tanpa restart aplikasi.

### User Story 2 - Tambah app baru secara dinamis (Priority: P2)

Setelah deploy web app baru di server (mis. Gitea di port 3000), pemilik menambahkan app tersebut ke dashboard lewat form tambah app (nama, alamat/port) tanpa perlu edit file konfigurasi manual atau restart aplikasi. App baru langsung muncul di daftar dan bisa langsung dibuka.

**Why this priority**: Nilai jangka panjang dari dashboard adalah bisa berkembang mengikuti server. Tanpa ini, tiap nambah app harus edit config manual.

**Independent Test**: Buka form tambah, isi nama + alamat app baru yang benar-benar berjalan di server, simpan, dan pastikan app muncul di daftar dan bisa dibuka embedded.

**Acceptance Scenarios**:

1. **Given** user ada di dashboard, **When** user membuka form tambah app dan mengisi nama, alamat (host:port atau URL), lalu menyimpan, **Then** app baru muncul di daftar dashboard.
2. **Given** app baru sudah disimpan, **When** user klik app baru tersebut, **Then** app terbuka di embedded view.
3. **Given** user mengisi form dengan alamat kosong atau tidak valid, **When** user menyimpan, **Then** form menolak dengan pesan jelas dan tidak menambah app.

### User Story 3 - Akses dari jaringan Tailscale (Priority: P2)

Pemilik mengakses dashboard dari luar rumah (mis. dari HP di jaringan seluler) melalui Tailscale. Dashboard dan semua app terbuka lewat IP/hostname Tailscale server dengan perilaku yang sama persis seperti saat di LAN, tanpa setup tambahan per app.

**Why this priority**: Kebutuhan nyata pemakai homeserver (akses di luar rumah). Ditempatkan setelah core flow karena butuh story 1-2 jalan dulu, tapi ini hanya soal aksesibilitas — bukan fitur baru terpisah.

**Independent Test**: Hubungkan perangkat ke Tailscale network yang sama dengan server, buka dashboard via IP Tailscale, login, dan pastikan daftar + embedded view berfungsi seperti di LAN.

**Acceptance Scenarios**:

1. **Given** perangkat user terhubung ke Tailscale, **When** user membuka dashboard dan klik satu app, **Then** app terbuka embedded dan berfungsi seperti saat diakses dari LAN.
2. **Given** perangkat user terhubung via Tailscale (di luar jaringan LAN fisik), **When** user membuka alamat dashboard (IP Tailscale server), **Then** dashboard berfungsi sama seperti di LAN: login, daftar app, embedded view, dan app terbuka lewat alamat yang sama.

---

### User Story 4 - Kelola daftar app (edit, hapus, urutkan) (Priority: P3)

Pemilik bisa memperbarui alamat app yang berpindah port, menghapus app yang sudah tidak dipakai, dan mengatur urutan tampil app di dashboard (mis. app paling sering dipakai di atas).

**Why this priority**: Kualitas hidup jangka panjang; dashboard tetap berguna tanpa ini, tapi cepat berantakan kalau port sering berubah.

**Independent Test**: Edit alamat satu app, hapus satu app, tukar posisi dua app, dan pastikan semua perubahan tercermin di daftar dan tersimpan setelah aplikasi ditutup-buka lagi.

**Acceptance Scenarios**:

1. **Given** satu app terdaftar, **When** user mengedit alamatnya ke port baru dan menyimpan, **Then** app terbuka di alamat baru.
2. **Given** satu app terdaftar, **When** user menghapusnya (dengan konfirmasi), **Then** app hilang dari daftar dan tidak muncul lagi setelah aplikasi dibuka ulang.
3. **Given** minimal dua app terdaftar, **When** user mengubah urutan (mis. drag atau tombol naik/turun), **Then** urutan baru tersimpan dan bertahan setelah aplikasi dibuka ulang.

### Edge Cases

- App yang dtarget alamatnya mati/tidak merespon: embedded view menampilkan pesan error jelas (bukan layar putih), user tetap bisa kembali ke dashboard.
- Web app yang menolak di-embed (header keamanan anti-framing, mis. `X-Frame-Options: DENY`): sistem mendeteksi dan menawarkan buka di browser eksternal sebagai fallback, dengan penjelasan kenapa.
- App dengan nama duplikat: sistem menolak atau otomatis membedakan (mis. suffix angka), user selalu bisa tahu mana app mana.
- Hapus app yang sedang terbuka di embedded view: view ditutup dengan aman kembali ke dashboard.
- Daftar kosong (baru pertama kali): dashboard menampilkan state kosong yang menjelaskan cara menambah app pertama.
- Alamat diisi dengan format berbeda (dengan/tanpa `http://`, dengan path, dengan IP atau hostname): sistem menormalisasi ke bentuk yang bisa dipakai dan tetap berfungsi.
- Banyak app (20+) terdaftar: daftar tetap mudah dinavigasi (pencarian atau scroll yang nyaman).
- App tidak melaporkan metrics (CPU/RAM tidak tersedia, mis. app bukan Docker container atau host agent tidak jalan): metrics disembunyikan/ditandai tidak tersedia untuk app itu, status hidup/mati tetap tampil — dashboard tidak gagal karena metrics kosong.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST menampilkan daftar semua web app terdaftar (nama + indikator status reachable/unreachable) di halaman dashboard.
- **FR-002**: Users MUST dapat membuka web app terdaftar di dalam embedded view aplikasi, dengan interaksi penuh (input, klik, scroll).
- **FR-003**: Users MUST dapat kembali dari embedded view ke dashboard dalam satu aksi (tombol back yang selalu terlihat).
- **FR-004**: Users MUST dapat menambah app baru dengan minimal: nama tampilan dan alamat (URL atau host:port).
- **FR-005**: System MUST memvalidasi input tambah/edit app: nama tidak boleh kosong, alamat harus format valid; penambahan tidak butuh restart aplikasi.
- **FR-006**: Users MUST dapat mengedit nama dan alamat app terdaftar.
- **FR-007**: Users MUST dapat menghapus app terdaftar, dengan konfirmasi sebelum hapus.
- **FR-008**: Users MUST dapat mengubah urutan tampil app di dashboard, dan urutan tersebut persisten.
- **FR-009**: System MUST menyimpan konfigurasi app secara persisten, bertahan setelah aplikasi ditutup atau server restart.
- **FR-010**: System MUST menampilkan indikator status tiap app (reachable/unreachable) dan memperbaruinya tanpa user refresh manual.
- **FR-016**: System MUST menampilkan metrics dasar per app (CPU dan pemakaian RAM) di dashboard, diperbarui berkala bersama status refresh.
- **FR-011**: System MUST menangani app yang menolak di-embed: menampilkan pesan penjelas + opsi buka di browser eksternal, dan menyediakan preferensi per-app untuk selalu membuka app tersebut di browser eksternal (melewati embedded view).
- **FR-012**: System MUST menyediakan opsi buka app di browser eksternal dari daftar app.
- **FR-013**: System MUST menangani app yang tidak reachable dengan pesan error yang jelas di embedded view.
- **FR-014**: System MUST melindungi akses dashboard dan embedded view dengan login: satu password yang diset saat setup pertama. Setelah login, session bertahan agar user tidak login ulang tiap buka aplikasi.
- **FR-015**: System MUST berfungsi penuh saat diakses via Tailscale (IP/hostname Tailscale server): login, daftar app, embedded view, dan manajemen app sama seperti akses LAN, tanpa konfigurasi tambahan per app.

### Key Entities *(include if feature involves data)*

- **App**: Satu web app di homeserver. Atribut: nama tampilan (unik), alamat (URL/host:port), urutan tampil, status terakhir diketahui (reachable/unreachable + waktu cek terakhir), metrics terakhir (CPU/RAM, opsional), preferensi buka di browser eksternal (default: tidak). Relasi: tidak berelasi ke entitas lain; daftar App adalah isi utama dashboard.
- **AppConfig (penyimpanan)**: Kumpulan semua App, persisten, dimuat saat aplikasi start dan ditulis tiap ada perubahan (tambah/edit/hapus/urutan).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: User dapat membuka web app mana pun yang terdaftar dalam maksimal 2 klik dari dashboard, dalam waktu < 3 detik sejak klik.
- **SC-002**: Menambah app baru selesai dalam < 30 detik (buka form, isi nama + alamat, simpan, app langsung muncul dan bisa dibuka).
- **SC-003**: Perubahan daftar app (tambah/edit/hapus/urutan) bertahan 100% setelah aplikasi ditutup dan dibuka ulang.
- **SC-004**: App yang mati atau menolak embed tidak pernah menampilkan layar putih/blank; selalu ada pesan + jalan keluar (kembali atau buka eksternal) dalam < 2 detik sejak gagal load.
- **SC-005**: Dengan 20 app terdaftar, daftar tetap terbuka < 1 detik dan bisa dicari/dinavigasi nyaman.
- **SC-006**: Dashboard dapat diakses dan berfungsi penuh (login sampai embedded view) via Tailscale tanpa langkah setup tambahan dibanding akses LAN.
- **SC-007**: Status hidup/mati dan metrics (CPU/RAM) tiap app tampil akurat dengan delay maksimal satu interval refresh (default planning) sejak perubahan terjadi.

## Assumptions

- Target user: pemilik rumah tangga tunggal (single-user homeserver); tidak ada multi-user/multi-role di v1.
- Bentuk aplikasi: aplikasi desktop terpisah (bukan web app di browser) dengan webview native untuk embedded view, berjalan di Windows + Android. Detail tech stack diserahkan ke fase planning.
- Aplikasi client berbentuk aplikasi mobile di HP; akses dari browser desktop bukan target utama v1.
- Dashboard diakses dari perangkat di jaringan lokal yang sama dengan server (LAN), bukan dari internet publik. Akses via Tailscale (VPN mesh) juga didukung: perangkat yang terhubung ke Tailscale network server diperlakukan sama seperti di LAN, tanpa konfigurasi tambahan.
- Web app yang di-wrap sudah berjalan sendiri (dashboard tidak meng-install/mengelola app lain, hanya menautkan dan meng-embed).
- Autentikasi tiap web app ditangani oleh app itu sendiri; dashboard tidak menyimpan/meneruskan kredensial app.
- Mobile support (responsive di HP) diinginkan tapi detail UX mobile diserahkan ke fase planning.
- Refresh status reachable dilakukan berkala (mis. tiap 30 detik) — interval final ditentukan di fase planning.
- Auth dipilih user: login satu password (diset saat setup pertama), session persisten. Jaringan lokal dipercaya setelah gerbang password; tiap web app tetap pakai auth internalnya masing-masing.
