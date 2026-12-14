# Bloop — video promo 18 detik (Remotion)

Video promosi vertikal untuk [Bloop](https://github.com/clovr1/bloop), dynamic island untuk desktop Windows.
1080 × 1920, 60 fps, 1080 frame (18 detik), untuk Reels dan TikTok.

## Menjalankan

```bash
npm install
npm run dev          # Remotion Studio (preview)
npx remotion render BloopPromo out/bloop-promo.mp4
```

Kalau Chrome Headless Shell tidak bisa diunduh (jaringan dibatasi), arahkan ke Chrome/Chromium yang sudah ada:

```bash
npx remotion render BloopPromo out/bloop-promo.mp4 --browser-executable=/path/ke/chrome
```

## Struktur

```
src/
  Root.tsx              <Composition id="BloopPromo"> 1080x1920, 60 fps, 1080 frame
  MainPromo.tsx         5 scene digabung dengan <Sequence>
  brand.ts              palet, font Inter, spring (damping 14, stiffness 120), helper sp()
  scenes/
    SceneHook.tsx       0–3 s     kinetic typography + pop-up berserakan, lalu terhisap jadi satu pill
    SceneReveal.tsx     3–6 s     pill → logo Bloop (tile, matahari, tetesan), gradient mesh, kartu kaca, tagline
    SceneShowcase.tsx   6–13 s    island: musik → lirik karaoke → notifikasi → status pill; kursor + tap, kamera zoom/pan
    SceneHighlight.tsx  13–15.5 s wipe oranye, 3 angka bergulir (2 MB, ~1% CPU, 0 akun)
    SceneOutro.tsx      15.5–18 s lockup Bloop, github.com/clovr1/bloop, tombol CTA dengan pulse
  components/
    BloopLogo.tsx       ikon aplikasi digambar ulang sebagai SVG supaya tiap bagian bisa bergerak
    GradientMesh.tsx    latar gradient mesh yang bergerak pelan
    Cursor.tsx          kursor dengan efek tekan dan ripple
public/
  ui/                   potongan UI asli Bloop (dari promo/assets/ui di repo)
  fonts/                Inter (dari assets/ di repo, SIL OFL)
  sfx/                  suara asli Bloop (dari assets/sounds, dibuat oleh makesounds.rs), dinormalkan ke puncak −3 dBFS
```

## Sumber data

- Fungsi, fitur, dan klaim angka diambil dari `README.md` dan `CHANGELOG.md` repo Bloop:
  "about 2 MB, no browser engine", "About 1% of a processor", "No accounts, no tracking", "Windows 10 and 11".
- Palet diambil dari `docs/index.html` dan ikon aplikasi: krem `#f4eee1`, ink `#121214`, oranye `#ff5c28`.

## Catatan

- Semua gerak memakai `spring()` (damping 14, stiffness 120) dan `interpolate()`. Wipe lirik karaoke dan teks pesan
  memakai easing kubik, bukan linear.
- Kartu notifikasi dibuat ulang dalam HTML dengan pengirim generik "Alex" dan ikon chat generik, bukan gambar "Budi" dari repo.
- Gradient mesh dan efek kaca sengaja tidak memakai `filter: blur()` besar atau `backdrop-filter`, karena keduanya merusak
  frame di Chrome headless (frame bertegel dan konten hilang). Efek kaca dibuat dari salinan mesh yang lebih lembut di dalam kartu.
- Tidak ada musik. Tambahkan trek berlisensi dengan `<Audio>` dari `@remotion/media` di `MainPromo.tsx`.

## Ask screen tutorial (`AskTutorial`, 1920x1080, 30 fps, 64 s, no audio)

The settings cards and island animation frames are drawn by the real Bloop code, so they are not
stored here (26 MB). Generate them from the `claude/ask-screen-design-179721362422518` branch:

```
cargo run --release --bin tutorialassets -- out
cp out/ask_*.png public/ask/ && cp out/history_*.png public/history/
npx remotion render AskTutorial out/tutorial.mp4
```
