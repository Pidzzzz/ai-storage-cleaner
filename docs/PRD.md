# PRD: AI Storage Cleaner

| | |
|---|---|
| Versi | 0.1 (draft) |
| Tanggal | 2 Desember 2026 |
| Platform target | Windows 10/11 (utama), macOS dan Linux (menyusul) |
| Status | Prototype HTML selesai, belum ada implementasi desktop |

## 1. Ringkasan

AI Storage Cleaner adalah aplikasi desktop ringan yang memindai folder cache, log, dan temp milik tools AI coding (awalnya **OpenCode** dan **Antigravity**), menampilkan ukurannya, memberi **label keamanan** di samping tiap folder, lalu membantu pengguna membersihkannya dengan aman.

Tampilannya seperti file manager (mirip Windows Explorer) dengan tema kaca ala macOS yang ringan.

## 2. Latar belakang dan masalah

Tools AI coding menyimpan banyak data di belakang layar tanpa pemberitahuan: cache paket dan model, snapshot untuk undo, riwayat sesi, rekaman browser agent, log, dan cache Chromium. Ukurannya bisa mencapai puluhan GB, sementara:

- Pengguna tidak tahu folder-folder itu ada dan di mana letaknya.
- Tidak jelas mana yang aman dihapus dan mana yang berisi riwayat atau login.
- Pembersih disk umum tidak mengenal struktur folder tools AI.
- Menghapus manual berisiko: salah hapus config atau sesi login membuat tool bermasalah.

## 3. Tujuan dan non-tujuan

### Tujuan
1. Membuat pengguna sadar berapa besar penyimpanan yang dipakai tools AI mereka.
2. Memberi kepastian apa yang aman dihapus lewat label yang jelas.
3. Membersihkan dengan satu alur yang aman dan bisa dibatalkan (Recycle Bin).
4. Tetap ringan: ukuran aplikasi kecil, memori rendah, tidak berjalan terus di latar belakang.

### Non-tujuan (v1)
- Bukan pembersih disk serba guna (bukan pengganti CCleaner).
- Tidak menghapus file di luar daftar aturan atau folder yang dipilih pengguna sendiri.
- Tidak mengirim data apa pun ke internet. Semuanya lokal.
- Tidak mengelola isi sesi chat (tidak membaca atau mengekspor riwayat).

## 4. Pengguna target

**Persona utama: developer pengguna aktif OpenCode dan Antigravity.**
Memakai laptop dengan SSD terbatas (256 sampai 512 GB), sering membuka banyak proyek, dan baru sadar ada masalah ketika disk hampir penuh. Nyaman dengan terminal, tapi tidak mau menelusuri folder tersembunyi satu per satu.

## 5. Skenario penggunaan

1. **Disk hampir penuh.** Pengguna membuka aplikasi, melihat total 15 GB di folder AI, menekan "Pilih yang aman", lalu "Bersihkan". Selesai dalam kurang dari satu menit.
2. **Bersih-bersih berkala.** Pengguna melihat folder berlabel Hati-hati yang besar (misalnya `browser_recordings`), membaca keterangannya, lalu memutuskan menghapus setelah menutup Antigravity.
3. **Folder tidak dikenal.** Pengguna menemukan folder cache tool lain dan menambahkannya manual lewat "Tambah folder".

## 6. Fitur

### 6.1 Wajib (MVP)

| ID | Fitur | Kriteria penerimaan |
|---|---|---|
| F1 | Pindai folder dari daftar aturan | Hanya folder yang benar-benar ada ditampilkan. Ukuran muncul bertahap tanpa membekukan UI. |
| F2 | Label keamanan | Tiap folder punya satu label: **Aman dihapus**, **Hati-hati**, atau **Jangan dihapus**, plus keterangan singkat. |
| F3 | Seleksi | Checkbox per folder. Folder berlabel Jangan dihapus tidak bisa dicentang. Ada tombol "Pilih yang aman". |
| F4 | Pembersihan aman | Dialog konfirmasi menampilkan jumlah dan total ukuran. Folder dipindah ke Recycle Bin. Folder berlabel Hati-hati mendapat peringatan tambahan. |
| F5 | Deteksi aplikasi berjalan | Jika OpenCode atau Antigravity sedang berjalan, folder miliknya yang berlabel Hati-hati tidak bisa dihapus sampai aplikasinya ditutup. |
| F6 | Filter dan navigasi | Sidebar memfilter berdasarkan aplikasi atau label. Daftar diurutkan dari yang terbesar. |
| F7 | Panel keterangan | Memilih satu baris menampilkan path lengkap dan penjelasan folder. |
| F8 | Subfolder | Folder yang punya isi bisa dibuka untuk melihat subfolder terbesar (satu tingkat). |
| F9 | Hasil pembersihan | Menampilkan ukuran yang dibebaskan dan daftar folder yang gagal dihapus beserta alasannya. |
| F10 | Tema | Terang dan gelap mengikuti sistem, bisa diganti manual. Mode gelap memakai kaca hitam. |

### 6.2 Setelah MVP

| ID | Fitur |
|---|---|
| F11 | Tambah folder kustom (otomatis berlabel Hati-hati) |
| F12 | Aturan yang bisa diperbarui tanpa memasang ulang aplikasi (`rules.json` dari rilis baru) |
| F13 | Pengingat saat total cache melewati batas yang ditentukan pengguna |
| F14 | Dukungan tool lain: Cursor, Claude Code, Windsurf, Gemini CLI |
| F15 | Pembersihan terjadwal |
| F16 | Tampilan treemap untuk melihat sebaran ukuran |

## 7. Sistem label

| Label | Arti | Contoh | Perlakuan |
|---|---|---|---|
| **Aman dihapus** (hijau) | Dibuat ulang otomatis oleh aplikasinya. Tidak ada data pengguna yang hilang. | Cache, Code Cache, GPUCache, log | Bisa dipilih massal |
| **Hati-hati** (oranye) | Berisi riwayat atau data kerja. Aman secara teknis, tapi datanya hilang. | `snapshot`, `storage`, `brain`, `browser_recordings`, `workspaceStorage` | Konfirmasi tambahan, aplikasi harus tertutup |
| **Jangan dihapus** (merah) | Berisi konfigurasi, login, atau ekstensi. | `~/.config/opencode`, `globalStorage` | Checkbox terkunci |

## 8. Persyaratan non-fungsional

| Aspek | Target |
|---|---|
| Ukuran installer | di bawah 15 MB |
| Memori saat idle | di bawah 80 MB |
| Waktu buka aplikasi | di bawah 1,5 detik |
| Pemindaian 10 GB / 100 ribu file | di bawah 10 detik di SSD, UI tetap responsif |
| Privasi | Tanpa telemetri, tanpa koneksi internet |
| Keamanan | Tidak pernah menghapus di luar aturan atau pilihan eksplisit pengguna (lihat Architecture, bagian Keamanan) |
| Aksesibilitas | Navigasi keyboard, kontras teks memadai, hormati *reduced motion* |
| Bahasa | Indonesia (v1), Inggris menyusul |

## 9. Metrik keberhasilan

Aplikasi tanpa telemetri, jadi metrik diukur lewat uji manual dan umpan balik:

- Pengguna dapat membebaskan ruang dari kondisi awal dalam 3 klik atau kurang.
- Nol laporan kehilangan config atau login akibat pembersihan.
- Rata-rata ukuran yang bisa dibebaskan lewat label Aman: minimal 1 GB pada pengguna aktif.

## 10. Risiko dan asumsi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Lokasi folder berbeda antar versi atau OS | Folder tidak terdeteksi atau salah label | Daftar aturan terpisah (`rules.json`), mudah diperbarui. Verifikasi path di tiap OS sebelum rilis. |
| Tool AI mengubah struktur datanya | Label menjadi tidak akurat | Pilih default konservatif (ragu = Hati-hati). Tampilkan tanggal pembaruan aturan. |
| Menghapus folder yang sedang dipakai | Aplikasi AI error atau data korup | Deteksi proses berjalan, blokir penghapusan Hati-hati saat aplikasi aktif. |
| Salah hapus | Pengguna kehilangan riwayat | Recycle Bin sebagai default, konfirmasi bertingkat, log aksi. |
| Antivirus menandai aplikasi karena menghapus banyak file | Gagal dipasang | Tanda tangan kode, tidak menjalankan skrip eksternal. |

**Asumsi yang perlu diverifikasi sebelum implementasi:**
- Path OpenCode (`~/.cache/opencode`, `~/.local/share/opencode`, `~/.local/state/opencode`) benar di Windows.
- Path Antigravity (`~/.gemini/antigravity`, `%APPDATA%/Antigravity`) dan fungsi tiap subfolder sesuai dugaan.
- Sebagian nama dan data pada prototype masih contoh (mock).

## 11. Milestone

| Tahap | Isi | Status |
|---|---|---|
| M0 | Prototype HTML (UI dan alur) | Selesai |
| M1 | Verifikasi path dan fungsi folder di mesin nyata, susun `rules.json` | Berikutnya |
| M2 | Kerangka Tauri, pemindaian dan ukuran folder nyata | |
| M3 | Hapus ke Recycle Bin, deteksi proses, pengaman path | |
| M4 | Efek kaca native, polishing, installer | |
| M5 | Rilis beta ke beberapa pengguna | |

## 12. Pertanyaan terbuka

1. Perlu dukungan macOS dan Linux di rilis pertama, atau Windows dulu?
2. Perlu fitur ekspor atau backup riwayat sebelum menghapus folder Hati-hati?
3. Perlu mode "dry run" yang hanya menampilkan apa yang akan dihapus?
