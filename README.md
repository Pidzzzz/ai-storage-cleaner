# AI Storage Cleaner

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform: Windows](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D6.svg)](#menjalankan)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB.svg)](https://tauri.app)

Pembersih folder cache, log, dan temp milik tools AI coding (OpenCode, Antigravity) untuk Windows. Tampilannya file manager ber-tema kaca, tapi semua operasi file dikerjakan Rust.

Dibuat karena folder cache tool AI bisa membengkak sampai puluhan GB tanpa terasa.

## Kegunaan

Setiap sesi coding dengan OpenCode atau Antigravity meninggalkan cache, log, dan file temp di banyak folder tersembunyi (`~/.cache`, `%APPDATA%`, `%LOCALAPPDATA%`, folder state tool-nya). Tidak ada yang membersihkannya sendiri, dan menghapus manual lewat Explorer berisiko: salah folder bisa membuang konfigurasi atau riwayat sesi.

Aplikasi ini menjawab satu pertanyaan: **folder apa yang boleh dibuang, dan berapa besar yang bisa dihemat?** Hasilnya bisa dilihat sebelum menghapus, dan yang dihapus selalu masuk Recycle Bin.

- **Hemat disk tanpa cari-cari** — 31 target terverifikasi dibandingkan aturan per folder, bukan tebak-tebakan.
- **Aman untuk pemula** — tiap folder diberi label Aman / Hati-hati / Jangan, dan peringatan kalau OpenCode/Antigravity sedang berjalan.
- **Bisa dipakai untuk seluruh disk** — sidebar Disk menampilkan drive dan isi tingkat-1 beserta ukurannya, diurutkan dari yang terbesar.
- **Sulit disalahgunakan** — frontend hanya boleh menghapus path yang dilaporkan scanner, guard Rust menolak path sistem/terlalu dangkal/symlink, dan semua aksi masuk `actions.log`.
- **Tanpa jaringan dan tanpa shell** — seluruh kerja file ada di Rust lokal.

Aturan folder bisa diubah sendiri lewat `src-tauri/resources/rules.json`, jadi tool AI baru cukup ditambah satu entri.

Acuan produk: `docs/PRD.md`, `docs/DESIGN.md`, `docs/ARCHITECTURE.md`. Hasil verifikasi path nyata: `docs/M1-paths.md`.

## Menjalankan

```powershell
npm install
npm run dev      # jendela aplikasi + hot reload frontend
npm run build    # installer .exe (NSIS)
```

Hasil build:

- `src-tauri/target/release/ai-storage-cleaner.exe` — aplikasi langsung
- `src-tauri/target/release/bundle/nsis/AI Storage Cleaner_0.1.0_x64-setup.exe` — installer

Butuh WebView2 Runtime (sudah ada di Windows 10/11) dan Rust toolchain 1.77+.

Jendela memakai title bar kustom (`decorations: false`): bar judul native Windows dimatikan supaya tidak ikut warna aksen sistem. Tombol tutup/perkecil/perbesar ada di tiga titik di kiri, dan bar atas bisa dipakai untuk menggeser jendela.

### Build dengan toolchain GNU (opsional)

Kalau MSVC C++ tools tidak tersedia (atau tidak ada hak admin), build bisa memakai toolchain GNU + mingw portable:

```powershell
$env:RUSTUP_TOOLCHAIN='stable-x86_64-pc-windows-gnu'
$env:PATH='D:\RE_Project\Temp\w64devkit\w64devkit\bin;' + $env:PATH
npm run build
```

w64devkit 2.11 (GCC 16) tidak lagi menyertakan `libgcc_eh.a` padahal rustc masih memintanya. Solusinya: salin `libgcc.a` menjadi `libgcc_eh.a` di `lib\gcc\x86_64-w64-mingw32\16.2.0\`. Kalau nanti VS Build Tools (workload C++) terpasang, `npm run build` biasa sudah cukup dan toolchain GNU tidak perlu.

## Struktur

```
src/                     frontend: index.html, app.js, style.css
src-tauri/
  resources/rules.json   daftar folder + label + nama proses
  src/rules.rs           muat aturan, expand placeholder, buang path yang tidak ada
  src/scanner.rs         ukur folder (jwalk, tanpa ikut symlink)
  src/drives.rs          daftar drive + ukuran entri tingkat-1 (hanya baca)
  src/guard.rs           pengaman terakhir sebelum hapus
  src/cleaner.rs         pindahkan ke Recycle Bin + laporan per folder
  src/procs.rs           deteksi OpenCode/Antigravity berjalan (sysinfo)
  src/log.rs             catat aksi ke %LOCALAPPDATA%\AIStorageCleaner\actions.log
docs/                    PRD, DESIGN, ARCHITECTURE, hasil M1
ai-storage-cleaner.html  prototype lama (mock, untuk referensi desain)
```

## Jelajah disk

Sidebar bagian **Disk** menampilkan semua drive terpasang (C:, D:, …) dengan isi
tingkat-1 dan ukurannya, diurutkan dari yang terbesar. Pemindaian berjalan di
thread sendiri dan bisa dibatalkan lewat tombol **Batal**.

Setiap entri diberi label:

- cocok dengan `rules.json` → memakai label aturan itu (Aman / Hati-hati / Jangan),
- tidak dikenal → **Hati-hati**, sesuai prinsip "ragu berarti konservatif".

Entri boleh dihapus ke Recycle Bin dengan konfirmasi, termasuk yang di luar daftar
AI. Pengamannya berlapis: backend hanya menerima path yang benar-benar pernah
dikirim scanner pada sesi itu (bukan path karangan frontend), `guard::check` tetap
menolak path sistem dan path terlalu dangkal, dan semua aksi dicatat ke log.

## Keamanan

- Hanya path dari `rules.json` yang bisa disentuh; frontend mengirim **id**, bukan path.
- `guard::check` menolak: level `keep`, `careful` saat aplikasinya berjalan, path yang berubah setelah canonicalize, symlink/junction, kedalaman < 3 segmen, folder home/Desktop/Documents/Downloads/AppData, dan `C:\Windows`/`C:\Program Files`.
- Selalu ke Recycle Bin, tidak ada hapus permanen.
- Tanpa akses jaringan, tanpa shell, tanpa fs dari frontend. CSP ketat.

## Mengubah daftar folder

Edit `src-tauri/resources/rules.json` lalu build ulang. Field:

| Field | Arti |
|---|---|
| `path` | mendukung `{home}`, `{appdata}`, `{localappdata}`, `{config}` |
| `level` | `safe`, `careful`, `keep` |
| `kind` | `dir` (default) atau `file` |
| `children` | 1 bila isi subfolder perlu bisa dibuka |
| `processes` | nama proses (dengan `.exe`) yang menandakan app berjalan |

Target yang path-nya tidak ada otomatis dibuang saat aplikasi dibuka.

## Kontribusi

Aturan folder, perbaikan guard, atau UI baru dipersilakan lewat issue/PR. Sebelum mengubah `guard.rs` atau `cleaner.rs`, baca `docs/ARCHITECTURE.md` karena di situ dijelaskan batas keamanan yang tidak boleh dilonggarkan.

## Lisensi

[MIT](LICENSE) © 2026 Pidzzzz. Bebas dipakai, diubah, dan didistribusikan dengan tetap menyertakan notice lisensi.
