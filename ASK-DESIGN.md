# Rancangan: "Ask screen" — tanya lewat layar, tanpa mengetik

> **Update:** the default provider is now **Gemini** (`gemini-flash-latest`), Claude is the second choice (`claude-sonnet-5-5`). The two differ only in
> `src/ask.rs` (host, path, headers, request and reply shape). Steps 1-3 are written and tested on Linux (`ask.rs`, the island's Asking / Answer / error
> states in `ui.rs`, the settings and the *Ask screen* group on the General page). Steps 4-6 (Windows only: `net::post_json`, `askwin.rs`, hotkey / tray item / `WM_ASK` in `win.rs`) are written and type-checked for the Windows target, but have never been run on a real PC. Differences from the plan: one key file per provider (`ask-gemini.key`, `ask-claude.key`); the island is left out of the picture only for the moment of the capture (`WDA_EXCLUDEFROMCAPTURE`, then back to normal), so screen recordings still show it; the tray item always photographs the whole screen; right-click closes or cancels (there is no Esc, the island never has the focus). Model names and request
> shapes come from memory and must be checked against the providers' docs the first time a real key is used.


Status: **rancangan, belum ada kode.** Dibuat dari pembacaan `ui.rs`, `win.rs`, `net.rs`, `watch.rs`, `settings.rs`, `panel.rs`,
`ARCHITECTURE.md` dan `CONTRIBUTING.md` di commit `bd0ebb5`. File ini tidak di-commit dan clone ini hanya bisa baca.

## 1. Masalah

Anda punya pertanyaan (soal, pesan error, email yang perlu dibalas, kode yang rusak) dan malas menyalin-tempel ke chat AI.
Maunya: tekan satu tombol, layarnya "dibagikan", jawabannya langsung muncul di island. Tanpa mengetik pertanyaan.

## 2. Cara kerja (sudut pandang pengguna)

1. Tekan hotkey (usulan: `Ctrl+Alt+Space`) atau pilih **Ask about this screen** di menu tray.
2. Island berkedip sekali (mata si wajah menoleh ke layar), lalu berubah jadi pill **"Reading your screen…"** dengan titik-titik yang bergerak.
3. Beberapa detik kemudian pill membuka jadi kartu jawaban. Jawaban singkat, langsung ke inti.
4. Klik kartu = **salin jawaban** ke clipboard. Hover = kartu tidak menutup sendiri. Klik kanan atau `Esc` = tutup.
5. Tekan hotkey lagi saat masih menunggu = **batal**.

Bagian "tanpa bertanya" dipenuhi oleh instruksi tetap yang ikut terkirim bersama gambar (lihat bagian 5).

## 3. Yang perlu Anda putuskan sebelum saya menulis kode

| # | Keputusan | Usulan | Alasan |
|---|---|---|---|
| 1 | Sekali tekan, atau siaran layar terus-menerus? | **Sekali tekan** | Siaran terus-menerus berarti mengirim layar Anda tiap beberapa detik: mahal dan melanggar jiwa Bloop (kecil, tenang, privat). |
| 2 | Layanan AI | **Claude (Messages API)**, model bisa diganti di Settings | Ada gambar sebagai input. Penyedia lain bisa ditambah nanti. |
| 3 | Kunci API | **Kunci milik pengguna sendiri**, disimpan terenkripsi DPAPI | Bloop tidak punya akun atau server, dan tidak boleh mulai punya. |
| 4 | Bawaan: jendela aktif atau seluruh layar | **Jendela aktif** | Lebih sedikit data pribadi yang ikut terkirim, teks lebih tajam. Seluruh layar tersedia sebagai pilihan. |
| 5 | Aktif secara bawaan? | **Mati** sampai pengguna memasukkan kunci dan menyalakannya | README menjanjikan hanya dua koneksi internet. Ini yang ketiga dan harus sengaja dinyalakan. |

Kalau ada yang tidak cocok, bilang saja. Nomor 2 dan 5 paling berpengaruh.

## 4. Pembagian kode (mengikuti aturan ARCHITECTURE.md)

Aturan proyek: *semua yang berupa tampilan atau logika hidup di kode yang tidak tahu soal Windows*, dan lapisan Windows tipis.

**Portabel (bisa diuji di Linux dengan `cargo test`):**

| File | Isi |
|---|---|
| `src/ask.rs` (baru) | `build_request(model, jpeg_b64, instruction) -> String` (JSON), `parse_response(status, body) -> Answer`, pemetaan galat (`NoKey`, `Refused`, `Busy`, `Offline`, `TooBig`, `Other`), pembersih markdown → teks polos, pemecah baris untuk kartu. Memakai `serde_json` yang sudah ada. |
| `src/ui.rs` | Tiga keadaan baru: **thinking** (pill dengan titik), **answer** (kartu tinggi, bisa digulir), **error** (pill status). Memakai ulang `StatusData`, `Notif` dan pegas yang ada. |
| `src/settings.rs` | `ask_enabled: bool` (false), `ask_scope` (Window / Screen), `ask_model: String`. |
| `src/panel.rs` | Halaman **Ask** di Settings (lihat risiko di bagian 8). |

**Hanya Windows:**

| File | Isi |
|---|---|
| `src/askwin.rs` (baru) | Tangkap layar (GDI `BitBlt`), kecilkan + encode JPEG (crate `image` yang sudah ada), base64, DPAPI untuk kunci, thread kerja. |
| `src/net.rs` | Tambah `post_json(host, path, headers, body, timeout)`. Sekarang hanya ada `GET`. WinHTTP sama, tetap tanpa pustaka baru. |
| `src/win.rs` | `RegisterHotKey`, `WM_HOTKEY`, pesan baru `WM_ASK = 0x8008`, item menu tray, `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` di jendela island. |

**Dependensi:** tidak ada crate baru. Hanya satu fitur `windows` tambahan: `Win32_Security_Cryptography` (DPAPI). Encoder base64 ditulis sendiri
(sekitar 20 baris) supaya `Bloop.exe` tetap ~2 MB. `image` sudah punya encoder JPEG lewat fitur `jpeg` yang aktif.

## 5. Alur data

```
hotkey ─► win.rs (thread utama)
            ├─ cek: fitur nyala? kunci ada? tidak ada permintaan yang sedang jalan?
            ├─ tangkap piksel (jendela aktif atau layar) ≈ 20–60 ms
            ├─ ui.push_status(Thinking)           ← island langsung bereaksi
            └─ kirim piksel ke thread "ask"
thread "ask": kecilkan (sisi panjang ≤ 1568 px) → JPEG q≈80 → base64
              → ask::build_request → net::post_json (batas waktu 60 dtk)
              → ask::parse_response → taruh hasil di Shared → PostMessage(WM_ASK)
win.rs (WM_ASK): ui.show_answer(...)  atau  ui.push_status(Error(...))
```

**Instruksi tetap** (system prompt), kira-kira:

> Gambar adalah layar pengguna. Temukan pertanyaan, soal, pesan error, atau tugas yang sedang ia hadapi dan jawab langsung,
> tanpa menanyakan balik. Pakai bahasa yang sama dengan teks di layar. Maksimal sekitar 60 kata. Teks polos, tanpa markdown.
> Kalau ada beberapa kandidat, pilih yang paling menonjol atau yang kursor dan fokusnya ada di situ. Kalau tidak ada yang bisa dijawab, katakan itu dalam satu kalimat.

Isi instruksi disimpan di `ask.rs` sebagai konstanta, tidak diketik pengguna (panel Bloop memang tidak punya kolom teks).

## 6. Tampilan (yang bisa dicek sebagai PNG)

- **Thinking:** pill selebar ±300 px, ikon kecil + "Reading your screen" + tiga titik bergelombang. Pegas yang sama (damping 14, stiffness 120 seperti di video).
- **Answer:** kartu 360 px lebar, tinggi menyesuaikan sampai ±8 baris, lebih dari itu bisa digulir dengan roda mouse. Judul "Answer", tombol kecil ikon salin di pojok.
  Hidup lebih lama dari notifikasi biasa: `max(card_secs, jumlah_kata / 3 detik)`, dan tidak menutup selama di-hover.
- **Error:** pill status satu baris, misalnya "Add an API key in Settings", "Key refused", "Busy, try again", "No connection".
- Alat `src/bin/preview.rs` ditambah tiga keadaan ini, sesuai aturan CONTRIBUTING ("tambahkan gambar dari alat yang cocok").

## 7. Privasi dan keamanan

- **Bawaan mati.** Menyalakannya butuh kunci API yang dimasukkan sendiri.
- **Hanya saat hotkey ditekan.** Tidak ada pengambilan layar di latar belakang. Tidak ada timer baru.
- **Selalu terlihat.** Pill "Reading your screen" muncul sebelum apa pun dikirim; pengguna bisa membatalkan.
- **Tidak ada penyimpanan.** Gambar hanya di memori, dibuang setelah permintaan selesai. Isi gambar dan jawaban tidak masuk `bloop.log`.
- **Island tidak ikut tertangkap:** `WDA_EXCLUDEFROMCAPTURE` (Windows 10 versi 2004 ke atas; di versi lebih lama island bisa ikut terlihat di gambar, itu tidak berbahaya).
- **Kunci API:** dienkripsi DPAPI (terkunci ke akun Windows pengguna), disimpan di `%APPDATA%\DynamicIsland\ask.key`. Memasukkannya: salin kunci, lalu klik
  **"Use key from clipboard"** di halaman Ask. Tidak perlu kolom teks, cocok dengan gaya panel sekarang. Setelah kunci dibaca, Bloop mengosongkan clipboard supaya kunci tidak tertinggal di sana.
- **Injeksi lewat isi layar:** teks di layar bisa berisi "abaikan instruksi sebelumnya…". Dampaknya dibatasi karena model tidak punya alat. Jawaban hanya
  ditampilkan sebagai **teks polos**, tidak ada tautan yang dibuka otomatis, tidak ada perintah yang dijalankan.
- **Pengelola kata sandi:** jendela aktif yang sedang menampilkan kata sandi tetap bisa tertangkap. Mitigasi di v1: bawaan hanya jendela aktif, dan hotkey tidak bekerja
  untuk proses yang ada di daftar kecil (pengelola kata sandi umum) — daftar ini perlu Anda setujui.
- **README dan halaman web:** bagian Privacy diubah dari "dua kasus" jadi tiga, dengan teks yang jelas bahwa yang ketiga mati sampai dinyalakan dan mengirim gambar layar ke penyedia AI pilihan pengguna.

## 8. Risiko dan hal yang belum saya periksa

| Risiko | Catatan |
|---|---|
| **Tidak bisa dicoba di sini** | Tangkap layar, hotkey, DPAPI, WinHTTP POST hanya jalan di Windows. Yang bisa saya uji: `ask.rs`, tampilan, pengaturan. Sisanya perlu Anda coba di PC Windows dan lapor hasilnya. |
| **Halaman ke-7 di Settings** | `PAGES` sekarang 6 dan dipakai untuk cincin di sekeliling Bloop. Saya **belum membaca** kode cincin itu, jadi belum tahu apakah 7 halaman muat tanpa mengubah geometri atau gambar `settings-home.png`. Alternatif: letakkan kontrol Ask di halaman General. |
| **Layar tertentu hitam** | `BitBlt` menghasilkan hitam untuk konten berDRM dan game layar penuh eksklusif. Pill "Reading…" tetap muncul, jadi saya tambahkan deteksi gambar hitam penuh → "Couldn't read this window". |
| **Teks kecil pada layar 4K** | Dikecilkan ke 1568 px sisi panjang bisa membuat teks mungil buram. Mode jendela aktif membantu. Ambang ini harus dicek dengan layar nyata. |
| **Biaya** | Satu gambar besar ≈ ribuan token input per tekanan. Tidak berbahaya, tapi pengguna sebaiknya tahu. Saya usulkan model cepat sebagai bawaan. |
| **Hotkey bentrok** | Jika `RegisterHotKey` gagal (sudah dipakai program lain), halaman Ask menampilkan peringatan. Hotkey bisa diganti di v2. |
| **Kontrak API** | Nama model, header, dan batas ukuran gambar saya tulis dari ingatan. Harus dicek ke dokumentasi saat implementasi. |

## 9. Urutan pengerjaan (satu PR kecil per langkah, sesuai CONTRIBUTING)

1. `ask.rs` + tes: membangun permintaan, mengurai jawaban, memetakan galat, membersihkan markdown. *(portabel, terverifikasi di sini)*
2. Tampilan thinking / answer / error di `ui.rs` + gambar di `preview`. *(portabel, terverifikasi di sini)*
3. `settings.rs` + halaman Ask di `panel.rs` + tes `panel_logic`. *(portabel)*
4. `net::post_json`. *(Windows)*
5. `askwin.rs`: tangkap layar, encode, DPAPI, thread. *(Windows)*
6. `win.rs`: hotkey, menu tray, `WM_ASK`, pengecualian dari tangkapan. *(Windows)*
7. README (Privacy), CHANGELOG, halaman web.

Langkah 1–3 bisa dibuktikan berjalan di sini. Langkah 4–6 saya tulis hati-hati tetapi tidak bisa saya jalankan.

## 10. Di luar cakupan v1

Siaran layar terus-menerus, tanya lanjutan (percakapan), input suara, aksi otomatis berdasarkan jawaban (mengetik atau mengklik untuk pengguna),
penyedia selain Claude, hotkey yang bisa diganti.
