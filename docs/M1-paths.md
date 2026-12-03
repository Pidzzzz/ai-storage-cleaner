# M1: Verifikasi path nyata (Windows 11)

Diukur 2 Desember 2026 di mesin ini. Hasil akhirnya ada di `src-tauri/resources/rules.json`.

## Metode

1. Cek keberadaan kandidat folder (OpenCode: `~/.cache`, `~/.local/share`, `~/.local/state`, `~/.config`, `%APPDATA%`; Antigravity: `%APPDATA%\Antigravity`, `%LOCALAPPDATA%\Antigravity`, `~/.gemini/antigravity`).
2. Ukur tiap folder dan tiap anak tingkat-1 dengan `Get-ChildItem -Recurse -File`.
3. Ambil nama proses yang benar-benar berjalan (`Get-Process`), bukan menebak dari nama brand.
4. Parse `rules.json`, expand placeholder, ukur ulang semua target: 31 target, semuanya ada, total 2,47 GB.

## Temuan

| Level | Target | Ukuran |
|---|---|---|
| Aman | 15 | 128 MB |
| Hati-hati | 12 | 2.238 MB |
| Jangan dihapus | 4 | 103 MB |

**Yang paling besar**

| Target | Ukuran | Catatan |
|---|---|---|
| `~/.local/share/opencode/opencode.db` | 1.684 MB | satu file SQLite berisi semua sesi; ini 68% dari total |
| `%APPDATA%\ai.opencode.desktop\cli` | 266 MB | CLI yang dipakai aplikasi desktop |
| `%APPDATA%\ai.opencode.desktop\Partitions` | 227 MB | state browser per tab |
| `%APPDATA%\ai.opencode.desktop\Cache` | 31 MB | cache Chromium |
| `~/.gemini/antigravity/conversations` | 14 MB | riwayat percakapan agent |

## Selisih dari PRD dan DESIGN (mock)

- `browser_recordings`, `brain`, `workspaceStorage`, `globalStorage` versi mock **tidak ada** di mesin ini. Struktur Antigravity nyata: `Cache`, `Code Cache`, `GPUCache`, `GrShaderCache`, `Partitions`, `logs`, ditambah `~/.gemini/antigravity/{conversations,brain,bin,cache,crashes}`.
- OpenCode nyata punya dua rumah: data CLI di `~/.local/share/opencode` dan data aplikasi desktop di `%APPDATA%\ai.opencode.desktop`. PRD hanya menyebut yang pertama.
- Bobot terbesar ada di **file**, bukan folder (`opencode.db`, `drafts.sqlite`, `auth.json`). Karena itu `rules.json` menambah field `kind: "file"`.
- Nama proses nyata: `OpenCode.exe`, `opencode-cli.exe`, `opencode-pty.exe`, `Antigravity.exe`. `OpenCode.exe` jalan 8 instance saat diukur, jadi deteksi proses wajib berbasis daftar nama ini.

## Implikasi produk

1. Tombol **Pilih yang aman** hanya membebaskan 128 MB di mesin ini. Nilai terbesar butuh aksi Hati-hati (terutama `opencode.db`), jadi panel detail harus menjelaskan untung-ruginya dengan jelas.
2. `opencode.db` punya `-wal` 26 MB. Keduanya harus dihapus bersama, dan hanya saat OpenCode tertutup. Guard perlu memblokir file `*.db` yang sedang dibuka proses lain (lock check), bukan cuma mencocokkan nama proses.
3. Folder config OpenCode 90 MB karena berisi `node_modules` plugin dan `skills`. Tetap `keep`: menghapusnya merusak setup pengguna.
