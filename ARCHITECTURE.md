# How Bloop is put together

Bloop has no web engine and no UI toolkit. One rule shapes the code: **everything that looks like something lives in code that does not
know about Windows.** The island, its animations and the settings window are drawn into plain pixel buffers by ordinary Rust, so they
can be rendered to PNG files and tested on any machine. A thin layer of Windows code then puts those pixels on the screen and feeds
the island what is going on (music, notifications, Wi-Fi ...).

```mermaid
flowchart LR
    subgraph windows["Windows (the only code that needs it)"]
        media["media.rs<br>music: SMTC"]
        notify["notify.rs<br>notifications"]
        sys["sys.rs<br>Wi-Fi, Bluetooth, battery, DND ..."]
        vol["volume.rs<br>Core Audio"]
        popups["popups.rs<br>hide Windows banners"]
        sound["sound.rs<br>waveOut"]
        net["net.rs<br>WinHTTP"]
        loop["loopback.rs<br>what the equalizer hears"]
        shelf["shelf_win.rs<br>file shelf: drag and drop (OLE)"]
        win["win.rs<br>the island's window, tray, timers"]
        swin["settings_win.rs<br>the settings window"]
    end
    subgraph pure["Portable (builds and tests anywhere)"]
        ui["ui.rs<br>the island: state, springs, drawing"]
        panel["panel.rs<br>the settings window's contents"]
        gfx["gfx.rs<br>shapes, text, images"]
        anim["anim.rs<br>springs"]
        lyr["lyrics.rs<br>LRC parser"]
        set["settings.rs<br>settings.ini"]
        icons["sysicons / deviceicons / brands<br>icons"]
        ver["version.rs<br>release parsing"]
        spec["spectrum.rs<br>sound to equalizer bands"]
        clk["clock.rs<br>a clock that also works in the browser"]
    end
    media --> win
    notify --> win
    sys --> win
    vol --> win
    net --> win
    loop --> win
    shelf --> win
    win -- "events: media, notification, status" --> ui
    win -- "tick, mouse" --> ui
    ui -- "RGBA pixels" --> win
    ui --> gfx
    ui --> anim
    ui --> icons
    ui --> lyr
    swin --> panel
    panel -- "embeds a real island as the live preview" --> ui
    panel --> set
    win --> set
```

## The island (`ui.rs`, `win.rs`)

* `Ui` draws a 470 × 230 logical canvas with [tiny-skia](https://github.com/RazrFalcon/tiny-skia) (CPU, premultiplied RGBA).
  Everything that moves is a spring (`anim.rs`), so it overshoots a little and settles, like on the iPhone.
* `win.rs` owns one layered, topmost, no-activate window with per-pixel alpha. Fully transparent pixels let the mouse through, so
  only the island itself catches the mouse.
* Frame pacing: `Ui::need()` says how often the next frame is wanted: `Rest` (nothing moves, no timer), `Slow` (about 30 fps, for
  an equalizer or a progress bar) or `Fast` (every display refresh, while a spring is moving). When nothing
  moves, Bloop uses no CPU.
* What is shown is a *mode*: idle, music pill, open player, lyrics, notification card, status pill, or the notch under a maximized
  window. Notifications, status changes and Bluetooth devices queue up and take turns.

* The open island has **pages**: the player (or the list of messages), and the file shelf. A pager at the bottom (arrows and dots)
  and the mouse wheel move between them; `page_k` is a spring that slides them. The island keeps the size of the page it came from, so
  a press on the pager never leaves the mouse outside. The shelf is fed by `shelf_win.rs` (an OLE drop target on the window, and a drag
  source to take a file out again); thumbnails of images are made on a thread and come back as a system message (`SysMsg::Thumb`).
* Small features that live only in `Ui` and are easy to test: the sleep timer (`start_sleep`, `take_sleep_fired`; the window pauses
  the music), pinned messages (`toggle_pin`, pinned rows survive "Clear").

## The settings window (`panel.rs`, `settings_win.rs`)

* `Panel` draws the whole window itself (the top bar, the stage, the page tabs and the cards with their switches, sliders and colour swatches, the hint bar, the tour) into a DIB and only returns the rectangles that
  changed. `settings_win.rs` is the Win32 shell around it.
* The left side is a **real `Ui`** drawn with the draft settings on a pretend desktop, which is why the preview always matches what you get. Its buttons ("Make something happen", "Your windows") push the same events the Windows code would.
* Settings are a *draft*: `Panel.s` is edited freely; Save writes `%APPDATA%\DynamicIsland\settings.ini` and tells the running island.

## Where the data comes from

| Thing | Source | File |
|---|---|---|
| Music, cover, position | System Media Transport Controls (what Windows shows in its media overlay) | `media.rs` |
| Notifications | `UserNotificationListener` (Windows asks permission once) | `notify.rs` |
| Wi-Fi, Bluetooth, airplane, hotspot, night light, energy saver, battery, Do Not Disturb | Radios API, registry, power status | `sys.rs` |
| Bluetooth device connected | `DeviceWatcher` | `sys.rs`, `deviceicons.rs` |
| What the equalizer shows | the sound that plays (WASAPI loopback), cut into bands | `loopback.rs`, `spectrum.rs` |
| Files on the shelf | OLE drag and drop; the list is `shelf.txt` | `shelf_win.rs` |
| Volume of the music app | Core Audio session of that app (or the master volume) | `volume.rs` |
| Lyrics | lrclib.net, only when you switch lyrics on | `net.rs`, `lyrics.rs` |
| Updates | GitHub Releases API, then the release's `.exe` (checked against its SHA-256 when GitHub gives one) | `update.rs`, `version.rs` |

## Tests and tools

`cargo test --release` runs unit tests and the integration tests in `tests/` (settings window logic, hover behaviour, status pills,
the live preview). Besides the program (`island`), `src/bin/` holds small tools that render things to PNG so the look can be checked
without a Windows machine:

| Tool | What it draws or checks |
|---|---|
| `preview`, `notchview`, `statusview`, `deviceview`, `cardtext`, `cardexit` | the island in its states |
| `lyricstart`, `lyricstyles`, `crossfade`, `preview_lyrics` | the lyrics view |
| `settingsview` | the settings window: every page, an unsaved change, the looks of the island, the tour |
| `motion`, `fuzz` | stray-pixel and random-input checks |
| `openframes` | the player opening, six moments side by side |
| `islandcolours` | the open player in a few looks of the island |
| `pillframes` | the notification bubble beside the pill, in and out |
| `framecost`, `panelcost` | milliseconds a picture of the island / of the settings window takes (to see that a change did not make it heavier) |
| `uibench` | how long a frame takes |
| `makeicon`, `makesounds`, `sitepics` | build the app icon, the sound files and the website's pictures |

Run one with `cargo run --release --bin <name>`; most write PNGs to the current folder.
