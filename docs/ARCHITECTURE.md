# Architecture: AI Storage Cleaner

## 1. Keputusan utama

| Keputusan | Pilihan | Alasan |
|---|---|---|
| Framework desktop | **Tauri 2** | Installer kecil (sekitar 5 sampai 10 MB), memori rendah, memakai WebView2 bawaan Windows 11. |
| Backend | **Rust** | Akses file cepat dan aman, hasil binary kecil, library trash dan proses tersedia. |
| Frontend | **HTML + CSS + JS biasa** (dari prototype) | UI sudah jadi dan disetujui, tanpa framework agar tetap ringan. |
| Efek kaca | **Acrylic/Mica native** lewat `window-vibrancy` | Dikerjakan OS, lebih hemat daripada `backdrop-filter` terus-menerus. |
| Aturan folder | **`rules.json` terpisah** | Path tools AI bisa berubah, aturan harus mudah diperbarui tanpa mengubah kode. |
| Hapus | **Ke Recycle Bin** (crate `trash`) | Bisa dikembalikan. Hapus permanen hanya sebagai opsi eksplisit di masa depan. |

Alternatif yang ditolak: Electron (installer 80 MB+, memori besar), PySide6 + PyInstaller (hasil 100 MB+, start lambat), WinUI 3 (hanya Windows, lebih berat untuk digarap).

## 2. Gambaran sistem

```
┌─────────────────────── Aplikasi Tauri ───────────────────────┐
│                                                              │
│  ┌──────────── Frontend (WebView2) ────────────┐             │
│  │  HTML/CSS/JS: daftar, filter, modal, toast  │             │
│  │  State: data, sel, open, filter, cur        │             │
│  └───────────────┬─────────────▲───────────────┘             │
│       invoke()   │             │  events (emit)              │
│  ┌───────────────▼─────────────┴───────────────┐             │
│  │            Backend Rust (core)              │             │
│  │  rules  │ scanner │ guard │ cleaner │ procs │             │
│  └───┬────────┬────────┬────────┬────────┬─────┘             │
└──────┼────────┼────────┼────────┼────────┼────────────────────┘
       │        │        │        │        │
   rules.json  File     Daftar   Recycle  Daftar proses
   (bundel)    system   aman     Bin      (sysinfo)
```

Frontend tidak pernah menyentuh file system secara langsung. Semua operasi lewat perintah (command) Rust, dan hanya Rust yang memutuskan apakah path boleh disentuh.

## 3. Struktur proyek

```
ai-storage-cleaner/
├─ src/                      # frontend
│  ├─ index.html             # dari prototype
│  ├─ app.js                 # state dan render, memanggil invoke()
│  └─ style.css
├─ src-tauri/
│  ├─ tauri.conf.json
│  ├─ capabilities/          # izin minimal untuk window dan event
│  ├─ resources/rules.json   # aturan folder
│  └─ src/
│     ├─ main.rs
│     ├─ rules.rs            # muat dan perluas aturan
│     ├─ scanner.rs          # hitung ukuran
│     ├─ guard.rs            # pengaman path
│     ├─ cleaner.rs          # pindah ke Recycle Bin
│     ├─ procs.rs            # deteksi aplikasi berjalan
│     ├─ vibrancy.rs         # efek kaca
│     └─ log.rs              # log aksi
└─ README.md
```

## 4. Model data

### 4.1 Aturan (`rules.json`)

```json
{
  "version": "2026.12.1",
  "apps": [
    {
      "id": "opencode",
      "name": "OpenCode",
      "processes": ["opencode.exe", "opencode"],
      "targets": [
        {
          "id": "oc-cache",
          "path": "{home}/.cache/opencode",
          "level": "safe",
          "note": "Cache paket dan model. Diunduh ulang otomatis.",
          "children": 1
        },
        {
          "id": "oc-snapshot",
          "path": "{home}/.local/share/opencode/snapshot",
          "level": "careful",
          "note": "Snapshot untuk undo. Jika dihapus, sesi lama tidak bisa di-revert."
        },
        {
          "id": "oc-config",
          "path": "{home}/.config/opencode",
          "level": "keep",
          "note": "Konfigurasi, agent, dan provider kamu."
        }
      ]
    }
  ]
}
```

- Placeholder yang didukung: `{home}`, `{appdata}`, `{localappdata}`, `{config}` (per OS).
- `level`: `safe` | `careful` | `keep`.
- `children`: kedalaman subfolder yang ditampilkan (0 jika tidak ada).
- `processes`: nama proses yang menandakan aplikasinya sedang berjalan.
- Target dengan path yang tidak ada dibuang saat pemuatan.

### 4.2 Tipe di Rust

```rust
enum Level { Safe, Careful, Keep }

struct Target {
    id: String,
    app: String,
    path: PathBuf,        // sudah di-expand dan canonical
    level: Level,
    note: String,
    size_bytes: Option<u64>,   // None = belum dihitung
    children: Vec<Child>,
    locked_by: Option<String>, // nama aplikasi bila sedang berjalan
}

struct Child { name: String, size_bytes: u64 }

struct CleanReport { freed_bytes: u64, failed: Vec<Failure> }
struct Failure { id: String, reason: String }
```

## 5. Antarmuka backend (IPC)

### Command (frontend memanggil)

| Command | Input | Output | Keterangan |
|---|---|---|---|
| `load_targets` | none | `Vec<Target>` (ukuran kosong) | Muat aturan, expand path, buang yang tidak ada, isi `locked_by`. |
| `start_scan` | none | none | Mulai hitung ukuran di thread terpisah. Hasil dikirim lewat event. |
| `get_children` | `target_id` | `Vec<Child>` | Subfolder terbesar, saat baris dibuka. |
| `check_running` | none | `Vec<AppStatus>` | Perbarui status aplikasi berjalan. |
| `clean` | `Vec<target_id>` | `CleanReport` | Validasi lalu pindahkan ke Recycle Bin. |
| `add_custom` | `path` | `Target` | Tambah folder kustom (setelah lolos guard), level `careful`. |

### Event (backend mengirim)

| Event | Payload | Dipakai untuk |
|---|---|---|
| `scan:size` | `{ id, size_bytes }` | Mengisi ukuran satu folder begitu selesai dihitung. |
| `scan:done` | `{ total_bytes }` | Mengurutkan daftar dan memperbarui ringkasan. |
| `clean:progress` | `{ done, total }` | Indikator progres saat menghapus banyak folder. |
| `apps:changed` | `Vec<AppStatus>` | Mengunci atau membuka checkbox saat aplikasi dibuka atau ditutup. |

Frontend mengirim **id target**, bukan path mentah. Dengan begitu frontend tidak bisa menyuruh backend menghapus path sembarangan.

## 6. Modul backend

### 6.1 `rules`
Memuat `rules.json` dari resource bundel (dan dari folder data pengguna jika ada versi yang lebih baru). Meng-expand placeholder sesuai OS, memeriksa keberadaan path.

### 6.2 `scanner`
- Memakai `jwalk` untuk penelusuran paralel.
- Tidak mengikuti symlink dan junction (mencegah loop dan menghitung ganda).
- Menjalankan satu target per tugas dan mengirim `scan:size` begitu selesai, supaya UI terisi bertahap.
- Mengabaikan error izin pada file individual, hanya menghitung yang terbaca.
- Hasil di-cache di memori sampai "Pindai ulang".

### 6.3 `guard`
Pengaman terakhir sebelum operasi apa pun. Lihat bagian Keamanan.

### 6.4 `cleaner`
1. Terima daftar id, cari target di daftar yang dimuat (bukan dari input mentah).
2. Tolak level `keep`.
3. Tolak `careful` bila `locked_by` terisi.
4. Jalankan `guard::check` pada tiap path.
5. Panggil `trash::delete` per folder. Gagal pada satu folder tidak menghentikan yang lain.
6. Kembalikan `CleanReport`, lalu tulis ke log.

### 6.5 `procs`
Memakai `sysinfo` untuk membaca daftar nama proses secara berkala (tiap 3 detik, hanya saat jendela terlihat). Dicocokkan dengan `processes` di aturan.

### 6.6 `vibrancy`
Memanggil `window-vibrancy::apply_acrylic` di Windows 11. Jika gagal (Windows 10 lama atau OS lain), frontend diberi sinyal `glass: false` agar memakai latar solid.

## 7. Keamanan

Karena aplikasi ini **menghapus file**, ini bagian terpenting.

### 7.1 Prinsip
1. **Allow-list, bukan block-list.** Hanya path dari aturan yang dimuat atau folder yang dipilih pengguna lewat dialog sistem yang boleh disentuh.
2. **Frontend tidak dipercaya.** Hanya id yang dikirim, path selalu diambil dari sisi Rust.
3. **Reversible by default.** Selalu ke Recycle Bin.
4. **Ragu berarti konservatif.** Folder tidak dikenal berlabel Hati-hati, bukan Aman.

### 7.2 `guard::check(path)`
Path ditolak bila salah satu terpenuhi:

| Pemeriksaan | Alasan |
|---|---|
| Setelah `canonicalize`, path berbeda dari path terdaftar | Mencegah `..` dan symlink melompat ke luar |
| Path adalah root drive, home, `Documents`, `Desktop`, `Downloads`, `AppData` itu sendiri | Terlalu luas |
| Kedalaman path kurang dari 3 segmen di bawah root | Terlalu dangkal |
| Path berada di bawah direktori sistem (`C:\Windows`, `C:\Program Files*`) | Dilindungi |
| Path itu symlink atau junction | Bisa menunjuk ke tempat lain |
| Level `keep` | Tidak boleh dihapus |
| Level `careful` dan aplikasinya sedang berjalan | Risiko data korup |

### 7.3 Izin Tauri
- Capability dibatasi: tanpa akses `fs` dari frontend, tanpa `shell`, tanpa `http`.
- Content Security Policy ketat: hanya sumber lokal.
- Tidak ada permintaan jaringan sama sekali.

### 7.4 Log aksi
Setiap pembersihan dicatat ke file lokal (`%LOCALAPPDATA%/AIStorageCleaner/actions.log`): waktu, path, ukuran, hasil. Tujuannya untuk jejak jika pengguna bertanya "apa yang terhapus tadi".

## 8. Alur data

### 8.1 Buka aplikasi
```
UI buka → load_targets → daftar tampil ("menghitung…")
        → start_scan → (scan:size × N) → scan:done → urutkan
        → check_running (berkala) → apps:changed → kunci/buka checkbox
```

### 8.2 Bersihkan
```
Klik Bersihkan → modal konfirmasi (frontend)
  → clean(ids) → guard.check → trash.delete per folder
  → clean:progress … → CleanReport
  → UI: hapus baris yang berhasil, toast "X dibebaskan",
        tampilkan daftar gagal bila ada
  → log
```

## 9. Performa

| Area | Cara |
|---|---|
| Pemindaian | Paralel (`jwalk`), satu event per folder, tidak memblokir UI |
| Daftar proses | Polling 3 detik hanya saat jendela fokus |
| Memori | Hanya simpan total per folder dan 1 tingkat subfolder, bukan seluruh pohon file |
| Render | Daftar di bawah 100 baris, render ulang penuh sudah cukup |
| Kaca | Dikerjakan OS, tanpa `backdrop-filter` besar di WebView |
| Idle | Tidak ada proses latar belakang, tidak ada tray pada v1 |

## 10. Platform

| OS | Path konfigurasi | Kaca | Catatan |
|---|---|---|---|
| Windows 11 | `%APPDATA%`, `%LOCALAPPDATA%`, `~/.cache` dst. | Acrylic/Mica | Target utama |
| Windows 10 | sama | Acrylic (terbatas) atau solid | Fallback otomatis |
| macOS | `~/Library/Application Support/...` | Vibrancy | Setelah v1 |
| Linux | `~/.config/...` | Solid | Setelah v1 |

Aturan memakai placeholder, jadi satu `rules.json` melayani semua OS.

## 11. Build dan distribusi

- Build: `npm run tauri build`, menghasilkan installer **NSIS** (`.exe`) dan **MSI**.
- Tanda tangan kode (code signing) disarankan agar tidak diblokir SmartScreen dan antivirus.
- Pembaruan aturan: `rules.json` bisa dibawa tiap rilis. Pembaruan otomatis lewat updater Tauri dipertimbangkan setelah v1.
- Persyaratan: WebView2 Runtime (sudah ada di Windows 11, installer akan memasangkan untuk Windows 10).

## 12. Strategi pengujian

| Jenis | Isi |
|---|---|
| Unit (Rust) | Expand placeholder, parsing `rules.json`, semua cabang `guard::check` |
| Properti | Path acak dengan `..`, symlink, dan path pendek tidak pernah lolos guard |
| Integrasi | Buat folder sementara berisi file bertingkat, pastikan ukuran dan penghapusan benar, dan symlink tidak diikuti |
| Manual | Jalankan di mesin dengan OpenCode dan Antigravity nyata, cocokkan ukuran dengan File Explorer |
| Aman-gagal | Hapus saat aplikasi AI berjalan, saat folder dibuka program lain, saat tanpa izin |

## 13. Risiko teknis

| Risiko | Mitigasi |
|---|---|
| Path atau fungsi folder berbeda dari dugaan | Verifikasi di mesin nyata sebelum M2, tandai folder yang belum yakin sebagai Hati-hati |
| Penelusuran lambat di folder dengan jutaan file kecil | `jwalk` paralel, tampilkan ukuran bertahap, beri tombol batal |
| File terkunci aplikasi lain | Laporkan per folder di `CleanReport`, jangan gagal total |
| Recycle Bin penuh atau dinonaktifkan | Deteksi kegagalan `trash`, tawarkan opsi hapus permanen dengan konfirmasi terpisah |
| Efek kaca tidak tersedia | Fallback solid otomatis |
