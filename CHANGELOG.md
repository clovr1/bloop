# Changelog

All notable changes to Bloop. Newest first. A version is released when its tag is pushed to GitHub: that is decided by hand, so what is made in between is collected under *Unreleased*.

## Unreleased
<!-- Collected here as things are made. When a version is released (a tag such as v0.24.0 is pushed), the release workflow uses this section
as the notes of the release, and the website's "What's new" shows them. Afterwards give the section its version number as heading. -->
- **Copied pill:** when you copy something, a small pill says *Copied* and what kind of thing it was (Text, Image or Files). It never shows
  or stores what was copied, and it stays quiet when the program asks not to be recorded (password managers do). Settings → Notifications.
- **Pill face:** while nothing is playing the resting pill has a little face made of pills. Its eyes follow your mouse wherever it is on the
  screen: they turn like springs (quickly, with a little overshoot), the nearer eye turns a bit further, they widen when the mouse is close and
  squint when it is below, and they blink in surprise when it flies across the screen. Held still for a few seconds, the mouse loses them and
  they look around by themselves again. The face blinks, smiles for a moment after a notification and nods off after a minute and a half of
  quiet (a moving mouse wakes it). Settings → Look.
- **Microphone and camera dot:** a small dot beside the island (orange: microphone, green: camera) while a program uses them, and a pill with
  the program's name when one starts. The microphone is read from Windows' own audio sessions (an active recording session: Discord, Teams, a
  browser ...), the camera from the list Windows keeps for its own privacy settings. Settings → Notifications.
- **Out of the way of full-screen games:** while the island is tucked away (a full-screen app or game is in front), its window is now really
  hidden instead of being drawn empty. A window that is only drawn empty still sits on top of everything, and Windows has to compose it with the game
  on every frame, which can slow the game down (in full-screen and in borderless mode alike). The window comes back when the game is gone, or
  when a message arrives.
- **Clearing the notification list:** pressing *Clear* in the home view no longer empties it at once: the rows swipe out to the right one after
  another (the top one first, faster and faster, fading), then the island closes round a calm *All quiet*, with a soft tick.
- **A new settings window, the stage:** the live island sits big in the middle of the window, on a field of faint dots, and the six pages are
  capsules on both sides of it (an icon, the name, a line of what is set; the chosen one fills with its colour). Pick one and its settings
  appear under the island, which answers at once. The island is drawn bigger when the window is wide.
  Everything floats: the capsules drift slowly (each on its own beat) on soft shadows, the island rises and sinks a little, the dashed lines run
  towards the island and the rings round it breathe, and a page's settings are a small floating card beside the capsule you pressed that grows out of it (over the island's edge; it has the page's name and a cross; press the capsule again,
  the cross or the empty space to put it away). When the window opens the capsules fly out from behind the island one after another with a little
  overshoot; choosing a page sends a ring out from its capsule.
- **Alt+Tab no longer wakes the notch:** while the Alt+Tab switcher, Task View or the Start menu is in front, the island keeps looking the way it did
  (the notch stays a notch, the pill stays hidden) instead of swelling into a pill for a moment because the maximized window lost the focus.
- **Calm while gaming:** while a game or another full-screen app is in front (or a big window that has taken the mouse, its pointer hidden), Bloop
  pauses its animations, its sounds and its watching, lets go of the audio device it keeps awake, and takes almost nothing; a message still
  gets its time. The face's eyes also get the display's full frame rate only for the first moments of a movement, then 30 frames a second.
  Settings → Windows → *Calm while gaming*.
- **Download pill:** while a browser downloads a file into your Downloads folder, a pill shows its name and size so far, with a light running
  along a track (the total size is not known, so there is no percentage), and says *Downloaded* when it is done. A message always takes over
  the island at once. Settings → Notifications.

## 0.23.x
- **0.23.2** The Updates page is tidier: the switch, then the version with *Check now*. Added the website (`docs/`) and the developer-only
  *Install from a file* option (it appears only when `%APPDATA%\DynamicIsland\developer.txt` exists).
- **0.23.1** New app icon: a pill that lets go of a drop, in cream, orange and black.
- **0.23.0** The lyrics are always shifted by -1.0 s (the best fit found), so the *Lyrics timing* slider is gone.

## 0.22.x - lyrics
- **0.22.2** Two lyric styles remain: *Smooth* and *Karaoke*.
- **0.22.1** Sliders in Settings no longer jump to where you click; they follow how far you drag. Karaoke lyrics glide smoothly instead of
  jumping letter by letter, the lit line grows, and the timing follows how long a line takes to sing.
- **0.22.0** The lines at the bottom of the lyrics are clearer; four lyric styles to choose from (reduced to two in 0.22.2).

## 0.21.x - details
- **0.21.3** At the start of a song the first lines are in plain view from the very first one.
- **0.21.2** Stricter full-screen detection: the island hides only for a window that really covers the whole screen without a title bar
  (video, F11, borderless game) or for exclusive full screen. Settings → Windows → *Hide for full-screen apps* turns it off.
- **0.21.1** Smaller device picture and a lower device pill.
- **0.21.0** The Bluetooth device picture floats (soft glow, slow rise and fall), new earbuds picture, crisper lettering
  (sub-pixel letter placement).

## 0.20.x - devices and notifications
- **0.20.2** Lyrics in sync: the song position is corrected as soon as it is 0.25 s off; timed lyrics of a recording with another length
  (live version, remix) are no longer trusted.
- **0.20.1** Gaps in a song show a little space instead of a note symbol (the marker came back in 0.20.2).
- **0.20.0** Bluetooth device pills with the device's picture (speaker, headphones, controller, keyboard, mouse, phone, watch).
  *Only show them in Bloop*: Windows' own notification pop-ups are switched off while Bloop runs, and restored when it quits.

## 0.19.x - the settings window, tidied
- **0.19.3** *Show a test notification* ignores Do Not Disturb (it only tests the look).
- **0.19.2** Page and theme changes are smooth; black areas after opening or resizing the window are fixed.
- **0.19.1** A tidy two-column grid; only the changed parts of the window are redrawn.
- **0.19.0** Every on/off setting is a card with a switch; the choices under *Maximized window* are cards with a round dot.

## 0.18.x - redesign
- The settings window rebuilt from scratch: the live island on top, a dock of round page buttons, settings as things you touch
  (switches, box sliders, colour orbs). Save / Discard appear when something changed.

## 0.17.x and earlier
- A logo that lets bubbles float up, a gliding page highlight, stretchy switches, sliders with a value bubble, themes that fade into
  each other, per-status sound effects, home view with a notification log, self-update from GitHub Releases, system tray icon.
- Bloop began as an Electron app and was rewritten in Rust (no web engine) with the same look.
