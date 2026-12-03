# Design: AI Storage Cleaner

Acuan visual dan interaksi. Sumber kebenaran untuk nilai-nilainya adalah prototype `ai-storage-cleaner.html`.

## 1. Arah desain

**Konsep:** file manager bergaya Windows Explorer dengan tampilan kaca ala macOS, tapi ringan.

Prinsip:
1. **Label adalah hal utama.** Keputusan hapus atau tidak harus terbaca sekilas, jadi label berwarna selalu berada tepat di samping nama folder.
2. **Tenang dan sederhana.** Tidak ada dekorasi di luar kaca, warna label, dan satu aksen biru.
3. **Aman secara visual.** Aksi berisiko tampil jelas. Aksi terkunci tampil redup, bukan disembunyikan.
4. **Ringan.** Satu lapis blur, tanpa animasi yang berjalan terus, tanpa gambar.

## 2. Token warna

### Tema terang
| Token | Nilai | Dipakai untuk |
|---|---|---|
| `--glass` | `rgba(255,255,255,.62)` | Latar jendela dan modal |
| `--panel` | `rgba(255,255,255,.55)` | Panel keterangan, tombol sekunder |
| `--line` | `rgba(0,0,0,.09)` | Garis pemisah |
| `--text` | `#1c1c1e` | Teks utama |
| `--sub` | `rgba(60,60,67,.65)` | Teks sekunder |
| `--hover` | `rgba(0,0,0,.05)` | Hover baris |
| `--sel` | `rgba(10,132,255,.16)` | Baris terpilih |

### Tema gelap (kaca hitam)
| Token | Nilai |
|---|---|
| `--glass` | `rgba(0,0,0,.62)` |
| `--panel` | `rgba(255,255,255,.07)` |
| `--line` | `rgba(255,255,255,.11)` |
| `--text` | `#f2f2f7` |
| `--sub` | `rgba(235,235,245,.6)` |
| `--hover` | `rgba(255,255,255,.07)` |
| `--sel` | `rgba(10,132,255,.35)` |

Wallpaper di belakang kaca saat gelap dibuat hampir hitam: `#0a0a0d`, `#16131d`, `#0c1719`.

### Aksen dan label
| Token | Terang | Gelap |
|---|---|---|
| `--accent` | `#0a84ff` | `#0a84ff` |
| `--safe` (Aman dihapus) | `#1fa84a` | `#30d158` |
| `--care` (Hati-hati) | `#d98200` | `#ff9f0a` |
| `--keep` (Jangan dihapus) | `#e0352b` | `#ff453a` |

Latar pil label = warna labelnya dicampur transparan 17%. Warna tidak boleh jadi satu-satunya pembeda, jadi **teks label selalu ditampilkan**.

## 3. Tipografi

- **Keluarga:** font sistem (`-apple-system`, `SF Pro Text`, `Segoe UI Variable Text`, `Segoe UI`, `Roboto`). Tanpa unduhan font, jadi cepat dan terasa native.
- **Skala:**

| Peran | Ukuran | Bobot |
|---|---|---|
| Judul halaman | 20px | 700 |
| Isi dan baris | 13.5px | 400 |
| Label pil | 11.5px | 600 |
| Teks sekunder, header kolom | 11.5 sampai 12.5px | 400 |

- Angka ukuran memakai `tabular-nums` agar rata kanan dan mudah dibandingkan.
- Teks kalimat biasa (sentence case), tanpa huruf kapital semua.
- Path memakai font monospace sistem.

## 4. Kaca (glass)

```
background: var(--glass);
backdrop-filter: blur(26px) saturate(170%);
border: 1px solid var(--line);
border-radius: 14px;
box-shadow: 0 30px 80px (terang .28 / gelap .55);
```

- Hanya **satu** elemen yang memakai blur: jendela utama. Modal dan toast memakai blur sendiri karena melayang di atasnya.
- Di aplikasi desktop, blur dikerjakan OS (Acrylic/Mica di Windows 11), bukan CSS, supaya lebih hemat GPU. Lihat Architecture.
- Jika efek kaca tidak tersedia, latar jatuh ke warna solid dengan nilai yang sama tanpa transparansi.

## 5. Layout

```
┌──────────────────────────────────────────────────────────┐
│ ● ● ●          AI Storage Cleaner                    ◐   │  bar 
├───────────┬──────────────────────────────────────────────┤
│ Lokasi    │ Semua folder     42 GB di 13 folder          │  head
│  Semua    ├──────────────────────────────────────────────┤
│  OpenCode │ [ ] Nama      Label    Ukuran rel.   Ukuran  │  kolom
│  Antigrav.│ [ ] ▶ 📁 …    ●Aman    ▇▇▇▇▇        1.8 GB   │  baris
│ Label     │ [ ] ▶ 📁 …    ●Hati²   ▇▇▇          540 MB   │
│  ● Aman   │ [x] …                                        │
│  ● Hati²  ├──────────────────────────────────────────────┤
│  ● Jangan │ ~/.cache/opencode  (panel keterangan)        │  detail
│           ├──────────────────────────────────────────────┤
│           │ 2.4 GB dipilih   Pindai ulang  Pilih…  Bersihkan │  foot
└───────────┴──────────────────────────────────────────────┘
```

| Area | Ukuran |
|---|---|
| Jendela | lebar maks 980px, tinggi maks 620px, sudut 14px |
| Sidebar | lebar 210px, padding 12px 10px |
| Baris folder | tinggi 44px, sudut 9px |
| Baris subfolder | tinggi 34px, teks sekunder, menjorok 34px |
| Kolom baris | `26px | fleksibel | 112px | 110px | 78px` (checkbox, nama, label, bar, ukuran) |
| Panel keterangan | tinggi minimum 58px |

Isi baris: checkbox, panah buka, ikon folder, nama, nama aplikasi (kecil, abu), pil label, bar ukuran relatif, ukuran.

## 6. Komponen

| Komponen | Perilaku |
|---|---|
| **Baris folder** | Hover: latar `--hover`. Terpilih: `--sel`. Klik di mana saja memilih baris untuk panel keterangan. Klik checkbox hanya mencentang. |
| **Checkbox** | Aksen biru. Terkunci (opacity 30%) untuk label Jangan dihapus. |
| **Pil label** | Bulat penuh, huruf 11.5px tebal, warna label di atas latar tipis warna yang sama. |
| **Bar ukuran** | Tinggi 5px, panjang relatif terhadap folder terbesar (minimum 2%). |
| **Sidebar item** | Titik warna untuk label, jumlah folder di kanan. Item aktif memakai `--sel`. |
| **Tombol sekunder** | Latar `--panel`, garis `--line`, sudut 9px. |
| **Tombol utama (Bersihkan)** | Biru solid, teks putih, nonaktif (opacity 40%) bila tidak ada pilihan. |
| **Modal konfirmasi** | Lebar maks 420px, kaca, ada daftar folder Hati-hati bila ada. |
| **Toast** | Pil melayang di bawah tengah, muncul 2,2 detik. |

## 7. Alur interaksi

### 7.1 Pembersihan
1. Pengguna mencentang folder, atau menekan **Pilih yang aman**.
2. Footer menampilkan total ukuran terpilih, tombol **Bersihkan** aktif.
3. Klik **Bersihkan** membuka modal:
   - Judul: "Hapus N folder (ukuran)?"
   - Penjelasan: folder dipindah ke Recycle Bin.
   - Bila ada folder Hati-hati: peringatan oranye dan daftar nama folder.
4. **Pindahkan ke Recycle Bin** menjalankan penghapusan. **Batal** menutup modal.
5. Baris hilang, toast: "X dibebaskan".

### 7.2 Aplikasi AI sedang berjalan
- Folder Hati-hati milik aplikasi yang aktif tampil dengan catatan "OpenCode sedang berjalan". Checkbox dikunci sampai aplikasinya ditutup.

### 7.3 Pemindaian
- Daftar muncul dulu dengan ukuran "menghitung…", lalu ukuran terisi satu per satu. Setelah selesai, daftar diurutkan dari yang terbesar.

## 8. Teks antarmuka

Aturan penulisan: bahasa Indonesia sehari-hari, kata kerja aktif, kalimat biasa, konsisten.

| Tempat | Teks |
|---|---|
| Aksi utama | Bersihkan |
| Aksi konfirmasi | Pindahkan ke Recycle Bin |
| Pilih massal | Pilih yang aman |
| Muat ulang | Pindai ulang |
| Hasil | "1.2 GB dibebaskan" |
| Kosong | "Tidak ada folder di sini." |
| Gagal | Sebut nama folder dan alasannya, mis. "snapshot: sedang dipakai OpenCode. Tutup aplikasinya lalu coba lagi." Tanpa permintaan maaf, tanpa pesan samar. |

## 9. Responsif

- **Di atas 720px:** layout dua kolom (sidebar dan konten).
- **720px ke bawah:** sidebar menjadi deretan chip horizontal di atas, bar ukuran relatif disembunyikan, kolom menyempit.
- Aplikasi desktop punya ukuran jendela minimum 640 x 480.

## 10. Aksesibilitas

- Semua kontrol bisa dijangkau keyboard, fokus terlihat jelas.
- Checkbox dan tombol ikon punya `aria-label`.
- Label keamanan memakai teks, bukan hanya warna.
- Kontras teks utama minimal 4.5:1 di kedua tema.
- Animasi (chevron, toast) dimatikan saat `prefers-reduced-motion`.
- Tema mengikuti `prefers-color-scheme`, bisa diganti manual.

## 11. Gerak

Gerak hanya sebagai respons aksi pengguna: panah subfolder berputar 90° (0,15 detik) dan toast muncul (0,25 detik). Tidak ada animasi otomatis saat halaman dibuka.

## 12. Perubahan dari prototype ke aplikasi nyata

- Tombol titik merah-kuning-hijau di prototype diganti bar judul native Windows (atau bar kustom yang meniru bentuknya).
- Efek blur CSS diganti Acrylic bawaan OS, CSS hanya mengatur warna tint.
- Data contoh diganti hasil pemindaian nyata.
