<p align="center">
  <img src="docs/img/social.png" alt="Bloop - a dynamic island for your Windows desktop" width="720">
</p>

<h1 align="center">Bloop</h1>

<p align="center">
  A dynamic island for the Windows desktop.<br>
  Music, synced lyrics, notifications and status changes in one small pill at the top of your screen.
</p>

<p align="center">
  <a href="https://github.com/clovr1/bloop/releases/latest/download/Bloop.exe"><b>Download Bloop.exe</b></a>
  &nbsp;·&nbsp;
  <a href="https://clovr1.github.io/bloop/">Website with a live demo</a>
  &nbsp;·&nbsp;
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4">
  <img alt="Rust" src="https://img.shields.io/badge/made%20with-Rust-dea584">
  <img alt="No web engine" src="https://img.shields.io/badge/web%20engine-none-ff5c28">
  <a href="https://github.com/clovr1/bloop/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/clovr1/bloop?label=release"></a>
</p>

---

## What it does

Bloop is a small native program (written in Rust, about 2 MB, no browser engine inside). It draws one transparent
window at the top edge of the screen and everything inside it by itself.

| | |
|---|---|
| <img src="docs/img/player.png" alt="The open player" width="420"> | **Music.** A small pill with the cover and an equalizer while a song plays. Hover to open the player: progress, buttons, volume. It follows whatever Windows shows in its media controls (Spotify, a browser tab, Apple Music ...). |
| <img src="docs/img/lyrics.png" alt="Synced lyrics" width="420"> | **Synced lyrics** from [LRCLIB](https://lrclib.net). Three styles: *Smooth*, *Focus* (the sung line grows, the others shrink) and *Colour* (the sung line takes the colour of the cover). If the first search finds nothing, Bloop also tries the title without "(Official Video)", "feat. ..." and "- Topic", and a title that reads "Artist - Song". |
| <img src="docs/img/card.png" alt="A notification card" width="420"> | **Notifications** as a card, or as a small bubble beside the music pill. Click to unfold. Each app keeps its own logo. While Bloop runs, Windows' own pop-ups are hidden so you do not see everything twice. |
| <img src="docs/img/status.png" alt="Status pills" width="420"> | **Status pills** for Wi-Fi, Bluetooth, airplane mode, hotspot, night light, energy saver, Do Not Disturb and battery, each with its own soft sound. A Bluetooth speaker, headphones or controller floats in with its own picture. |

More: a **file shelf** (drag files onto the island: they stay on a second page of the open island, and can be dragged out again into a folder, a mail or a chat; nothing is copied, the shelf only remembers the paths, and pictures get a small preview), a **sleep timer** for the music (the moon in the player: 15, 30 or 60 minutes), **pinned messages** in the list of notifications, the battery of a Bluetooth device in its pill, a **microphone muted** pill, a **Caps Lock** pill, a volume pill, an equalizer that follows the real sound, a **Copied** pill when you copy text, a picture or files (it never shows what was copied), a **dot** beside the island while a program uses the microphone or camera, a **download** pill with the file's name and size, a little **face** in the resting pill whose eyes follow your mouse, and that blinks and smiles, a slim **notch** under maximized windows, the island **tucks away** in full screen (and peeks out when you move the mouse to the
top edge), adjustable size and animation speed, and a **look** for the island: black, or a soft gradient that drifts like a live wallpaper (Aurora, Sunset, Ocean, Berry), or *Cover*: the cover of the song that plays, blurred and turning slowly behind everything, like the background of a music app. The settings window has a **live island** on a pretend desktop with buttons under it that make things happen (a message, a Wi-Fi change, a speaker, a full-screen window ...), the settings as cards on the right, and a short tour the first time you open it. Nothing changes for real until you press Save.

<p align="center">
  <img src="docs/img/settings-home.png" alt="The settings window: the live island on the left, the cards of a page on the right" width="620">
</p>

## Install

1. Download [`Bloop.exe`](https://github.com/clovr1/bloop/releases/latest/download/Bloop.exe) and open it.
   There is no installer. If Windows SmartScreen warns you ("Windows protected your PC"), click **More info → Run anyway**:
   the program is new and not code-signed.
2. Windows asks once whether Bloop may read your notifications. Allow it, or notifications will not show.
3. Click the tray icon (next to the clock) to open **Settings**. A short tour shows you around the first time; press **How to use** at the bottom right to see it again. Turn on **Start with Windows** if you like.

To remove it: right-click the tray icon → **Quit Bloop** (or the **Quit** button on the General page of Settings), then delete the file. Settings live in `%APPDATA%\DynamicIsland`.

Updates: Bloop looks for a newer release on this page's GitHub Releases by itself (Settings → Updates) and offers a restart.

## Privacy

No accounts, no tracking. Bloop talks to the internet in two cases only:

* **lrclib.net**: the title, artist and length of the song, only when you switch lyrics on.
* **github.com**: asking whether a newer version exists (switch it off in Settings → Updates).

Everything else stays on your PC (the file shelf keeps only the paths of the files in `%APPDATA%\DynamicIsland\shelf.txt`; small pictures of images are made on your PC and never saved). The microphone / camera dot asks Windows which program is recording (its audio sessions) and reads the list it keeps of who used the camera, and the
download pill only looks at file names and sizes in your Downloads folder.

## Build from source

You need Rust (stable). On Windows:

```
cargo build --release --bin island
```

The result is `target/release/island.exe`. Everything that does not touch Windows (the look of the island, the settings window,
the lyrics parser) also builds and tests on Linux, which is how most of it is developed:

```
cargo test --release
```

How the code is organised: [ARCHITECTURE.md](ARCHITECTURE.md). How to contribute: [CONTRIBUTING.md](CONTRIBUTING.md).

### Releases

Whether and when to release is decided by hand: push a tag such as `v1.1.0` when you want one. The workflow in
[`.github/workflows/release.yml`](.github/workflows/release.yml) builds `Bloop.exe` on Windows, puts the tag's version into it, and attaches it
to the release. The notes of the release are the *Unreleased* section of [CHANGELOG.md](CHANGELOG.md), which is also what the website's
"What's new" shows. Installed copies pick the release up from there. (The version in `Cargo.toml` is only that of the last release; the tag
is what counts.)

### The website

[`docs/`](docs) is a static page for GitHub Pages (Settings → Pages → *Deploy from a branch* → `main` → `/docs`). Its pictures are drawn by the
app itself: `cargo run --release --bin sitepics -- docs/img`.

## Credits

* Lyrics: [LRCLIB](https://lrclib.net).
* Font: [Inter](https://rsms.me/inter/) (SIL Open Font License, see `assets/Inter-LICENSE.txt`).
* Sound effects are synthesised by `src/bin/makesounds.rs`; they are original and only inspired by the feel of system sounds.
* Rendering by [tiny-skia](https://github.com/RazrFalcon/tiny-skia), text by [fontdue](https://github.com/mooman219/fontdue),
  Windows access by the [`windows`](https://github.com/microsoft/windows-rs) crate.
