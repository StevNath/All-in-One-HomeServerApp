# Contract: Config File Schema

Berkas: `<app-data-dir>/config.json` (lokasi via Tauri path API: `%APPDATA%\<app-id>\config.json` di Windows; app-private dir di Android).

Format JSON. Skema versi `version`. Ditulis oleh Rust backend saja (frontend tidak pernah menulis file ini — akses hanya via IPC). Write atomic: temp file + rename.

## Contoh dokumen lengkap

```json
{
  "version": 1,
  "dockerHost": "http://192.168.1.10:2375",
  "apps": [
    {
      "id": "0f8a4c1e-7d2b-4c3a-9f1e-2b5d8e6a7c4b",
      "name": "Jellyfin",
      "url": "http://192.168.1.10:8096",
      "container": "jellyfin",
      "openExternal": false,
      "order": 0,
      "status": "up",
      "lastCheckedAt": "2026-12-23T10:15:30Z",
      "metrics": { "cpuPercent": 4.2, "memoryBytes": 412875776, "sampledAt": "2026-12-23T10:15:30Z" }
    },
    {
      "id": "7c1d9e2b-3a4f-4e5c-8d6b-1f2a3b4c5d6e",
      "name": "qBittorrent",
      "url": "http://192.168.1.10:8080",
      "openExternal": true,
      "order": 1,
      "status": "down",
      "lastCheckedAt": "2026-12-23T10:15:31Z",
      "metrics": null
    }
  ],
  "auth": {
    "passwordHash": "$argon2id$v=19$m=19456,t=2,p=1$<base64salt>$<base64hash>",
    "sessionToken": "a3f9c2e81b7d4f6a9e0c5b8d2f1a4c7e"
  }
}
```

## Aturan

- `version`: integer, sekarang selalu `1`. Loader menolak versi lebih tinggi dengan error jelas (jangan coba-parse).
- `dockerHost`: `null` atau URL http ke Docker Engine API (mis. `http://<server>:2375`). `null` = metrics disabled (semua metrics null). Non-null tapi invalid saat load → warning log, metrics disabled, config tetap jalan.
- `apps`: array, diurutkan `order` naik. Validasi saat load: id unik, name unik case-insensitive, url valid http/https, order kontinu 0..N-1 (loader menormalisasi jika tidak). `container`: `null` atau nama Docker container (exact match); jika null, metrics matcher coba match by published port dari `url`.
- `auth`: `null` = first-run; wizard setup wajib tampil. `passwordHash`: format PHC string Argon2id. `sessionToken`: hex 64 chars.
- Field runtime (`status`, `lastCheckedAt`, `metrics`) di-persist sebagai snapshot terakhir tapi tidak pernah jadi pemicu write (write hanya on-mutation CRUD/auth).
- Config corrupt → backup `config.corrupt-<unix-ms>.json` lalu mulai dokumen baru (lihat data-model.md persistence rules).
