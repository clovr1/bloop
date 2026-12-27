# Changelog

All notable changes to Bloop. Newest first. A version is released when its tag is pushed to GitHub: that is decided by hand, so what is made in between is collected under *Unreleased*.

## Unreleased
<!-- Collected here as things are made. When a version is released (a tag such as v1.0.0 is pushed), the release workflow uses this section
as the notes of the release, and the website's "What's new" shows them. Afterwards give the section its version number as heading. -->
**A dynamic island for your Windows desktop.** Bloop turns the top of your screen into a small, lively pill: your music with synced lyrics,
your notifications, and Wi-Fi, Bluetooth and battery changes, in one place that moves like water. One small file, no installer, free.


### Music and lyrics
- A small pill with the cover and an equalizer while a song plays; hover it to open the player (progress, buttons, volume).
- **Synced lyrics** from LRCLIB, in three styles: *Smooth*, *Focus* (the sung line grows, the others shrink and fade) and *Colour* (the sung line, in the
  small pill too, takes the colour of the cover).
- **More songs get their lyrics.** When LRCLIB does not know the title as the player gives it, Bloop tries it cleaned up ("(Official Video)", "feat. ...",
  "Lyrics", "- Topic", "VEVO" taken away), as "Artist - Song" read out of a video's title, and by title alone (only answers by the same artist count). A search that
  fails on the network is tried once more.
- **A song that does not fit?** Hold **Ctrl** and turn the mouse wheel over the lyrics: that song's words move earlier or later, and Bloop remembers it.
- Album art that arrives late, or as WebP, GIF or BMP, is found.

### Pills for what happens on your PC
- Notifications as a card or a small bubble; the *Copied* pill; the *Download* pill with progress; Wi-Fi, Bluetooth, airplane mode, battery, energy
  saver, night light, hotspot and Do Not Disturb; Bluetooth device pills with the device's picture.
- **Microphone and camera:** a pill with a microphone (or camera) picture and the program's name says who started listening; then a small dot capsule
  stays beside the island for as long as it lasts.

### A face
- When nothing plays the pill has a little face: its eyes follow your mouse anywhere on the screen, it blinks, smiles after a notification, falls
  asleep after a while (closed eyes and a *z*) and wakes with a start.

### Settings you can understand at a glance
- A settings window with a **live island** on a pretend desktop on the left: press *Message*, *Wi-Fi*, *Device*, *Microphone*,
  *Download* or *Copied* under the stage to see what happens, or switch the pretend window to *Maximized* or *Full screen*. Change a setting and the island answers at once.
- The settings are cards on the right, one page for each of *General*, *Music*, *Alerts*, *Screen*, *Look* and *Updates*. A bar at the bottom says what the
  setting under the mouse does, the top bar says whether there is something unsaved (Save and Discard light up only then), and **How to use** plays a
  four-step tour (it also opens by itself the first time).
- **Save and Discard sit at the bottom, next to the work:** they come up (with a soft glow on Save) in the bar at the bottom as soon as something is waiting to be saved,
  and "Saved" gets a green tick. The top bar is just the logo. *Quit Bloop* lives on the General page and asks in the bottom bar before closing.
- **A livelier player and settings:** when the player opens, the title and artist slide in, the progress and volume bars fill, the play button pops and the
  other buttons fan out from it; the open player also glows softly in the colour of the cover. The progress bar has a bright playhead with a glow, a new song pops the cover and slides its words in,
  and the play / pause icon bounces when it flips. In Settings the dark pill behind the chosen tab glides to the next
  tab, and the cards slide in from the side the page came from, one after the other, their rows following. (The island's own growing and shrinking is unchanged.)
- **A light settings window:** white cards on a soft grey window, dark tabs and one orange accent (it was black with cream cards). The title bar is light too, and the window
  now opens with a short grow-and-fade instead of appearing at once.
- **Looks for the island:** black as it always was, or a gradient that drifts slowly like a live wallpaper (*Aurora*, *Sunset*, *Ocean*, *Berry*), or *Cover*, which drifts
  between dark shades of the song's artwork (Settings, Look). The buttons, tracks and hover patches inside the island follow the look.

### Out of the way, and light
- Under a maximized window the island becomes a slim notch; with a full-screen game it is really hidden (not drawn empty), so it cannot slow the game.
- About 1% of a processor and 25 to 30 MB while it runs; the settings window opens about ten times faster than it did and gives its memory back when closed.
- The moving gradient of the island's looks is painted about 40% cheaper, and the settings window no longer redraws everything 30 times a second just because the island on its stage moves (only the stage); its opening is a plain fade with the cards sliding in, not a scaling of the whole window (which cost ~60 ms a frame).
- The look *Cover* now shows the cover itself, blurred and turning slowly (two copies at different sizes), not only three colours taken from it.
- Lyrics whose timing runs on past the end of the song that plays (a longer album version uploaded with the wrong length) are no longer used as synced lyrics: they would be late all song. "Show" in Notifications works every time you press it, and the small bubble stays as long as a card does (it was 7 seconds).
- Trying a work in progress is one command: every push to a `v2-*` branch also updates a GitHub pre-release called "preview", and `scripts/update-preview.sh` (Git Bash) closes the running preview, fetches the newest build and starts it. The app's own updater never sees it.
- Turning the page is easier: an arrow on each side of the page dots at the bottom of the open island (the one that cannot be used is only dimmer, so the row stays still), a round plate under the arrow the mouse is on, and the dots can be pressed; the page that is shown is a short pill. The island keeps the size of the page it came from, so a press at the bottom no longer leaves the mouse outside and shuts the island. The two pages keep their brightness while they slide.
- The page slide is lighter on the computer (the first page is drawn straight onto the island, not on a picture of its own: about half the time per frame), the shelf keeps showing while the island closes on it, and its files and its text stand in the middle of the room on a tall island. The pin of a message is always shown on its row.
- The shelf comes in with a little animation (its words and files rise and fade in one after the other, a file you drop comes in on its own), and the empty shelf's text no longer sits low. The settings window has a "Good to know" card on the General page (pages, sleep timer, pins).
- The shelf page has no "Shelf" title any more (it sat in the rounded corner): only "3 files" in the middle at the top, and "Clear" at the right.
- Files on the shelf are drawn as a sheet of paper with a folded corner and a coloured band with the kind of file (TXT, PDF, ZIP ...); folders look like folders.
- A "New song" pill: when a new song begins while the player is closed, a pill shows its cover, title and artist for a moment, without a sound. Switch: Settings > Music > Pill > "New song pill".
- Second screen: Settings > Screen > Position > "Screen" chooses which screen the island lives on (the main screen, or the 2nd, 3rd, 4th as Windows lists them; the main screen if there is no such one). "Place on the screen" then works along the top edge of that screen.
- Sleep timer: one more press of the moon (after 60 minutes) stops the music when the song that plays now ends (the moon says "end"); if the list goes on by itself, it stops as soon as the next song begins.
- Countdown timer: right click the tray icon > Timer > 5, 10, 15, 25, 45 minutes or 1 hour (and "Stop the timer" with what is left). A pill says it began; when the time is up another pill and a sound. It is shown even with the status pills switched off.
- A Caps Lock pill: a slim pill (an arrow on a bar, yellow when on) when Caps Lock is turned on or off, without a sound, with its own switch in Settings > Alerts > Pills. Bloop reads the key's state about 8 times a second; it does not read what you type.
- The pager under the open island fades in a little later, so it no longer shows over the progress bar while the island is still growing.
- A "Fully Charged" pill when a plugged-in laptop reaches 100 % (once; again only after it went below 95 % or was unplugged). It follows the status pills switch.
- A click with the middle button (the wheel) on the island plays or pauses the music, without opening the player.
- "Quiet during calls" (Settings > Alerts > Privacy, off by default): while a program uses the microphone or the camera, notifications are only listed in the home view, no card or bubble pops up on a shared screen.
- "Hide what messages say" (Settings > Alerts > Privacy, off by default): cards and the list only show which program wrote ("New notification"), not the text. Good for a shared screen.
- Settings > Screen > Opening: "Open only when I click" (the island does not open when the mouse just passes over it) and "Wait before it opens" (30 to 800 ms, how long the mouse must rest on it).
- "Pause when a call starts" (Settings > Music > Player, off by default): the music pauses when a program starts using the microphone. It does not start again by itself.
- Shelf: Ctrl and a click on a file shows it in its folder (Explorer opens with the file selected) instead of opening it. (Windows only; written but not tried on Windows.)
- Settings > Screen > Position: place the island anywhere along the top edge (far left .. middle .. far right), handy on wide screens. (Windows only; not tried on Windows.)
- Settings > Alerts > Pills: a switch for the battery pills, and "Low battery at" (5 to 50 %, default 20).
- Click the speaker beside the player's volume slider to mute, and again to bring the volume back to what it was. The volume bar runs down (or up) smoothly, the waves of the speaker fade out and in, and the speaker bumps a little when pressed.
- Mouse wheel over the progress bar winds the song: 5 seconds a notch, wheel up goes forward.
- Right click on the island while music plays skips to the next song; right click on a card or bubble dismisses it without opening its program. (Windows only; not tried on Windows.)
- Settings > Alerts > Privacy: "Quiet hours" (off by default): between two hours of the day (default 22:00 to 07:00, also over midnight) notifications are only listed in the home view.
- A message with a one-time code ("Your code is 482913") says "Click to copy 482913" and one click puts the code on the clipboard, marked so that Windows' clipboard history and cloud clipboard leave it out. Switch: Settings > Alerts > Cards > "Click a code to copy it". (The copy is Windows only; not tried on Windows.)
- A Num Lock pill (a small key with a 1), like the Caps Lock one, without a sound. Off by default: Settings > Alerts > Pills > "Num Lock pill".
- Ctrl and a click on the cover or the title in the player copies "Artist - Title" to the clipboard (a "Copied  song" pill answers). (Windows only; not tried on Windows.)
- Shelf: Alt and a click on a file copies its path to the clipboard. (Windows only; not tried on Windows.)
- A sleep timer: a moon at the left end of the player's controls. A press sets 15, then 30, then 60 minutes, then off; the minutes left show under the moon and, with the player closed, beside the equalizer in the pill. When it runs out the music is paused and a pill says "Sleep timer - Music stopped" (also with the status pills off). A timer is forgotten when the music goes away, and when Bloop restarts.
- Pinned messages: in the home list a small pin at the right end of a row keeps that message at the top (three at most). "Clear" leaves pinned ones, and a click opens the app without taking the message off the list. (The list itself is not kept when Bloop restarts.)
- The shelf shows a small picture for image files (png, jpg, gif, webp, bmp; bigger than 40 MB are skipped), made in the background.
- A file shelf: drag files or folders from Explorer (or the desktop, a mail ...) onto the island and it opens into a shelf that keeps them (the newest eight, shown as small pages with the kind of file and its name). A click opens a file, the small x takes it off, "Clear" empties the shelf. Drag a file out of the shelf and drop it in any folder, mail or chat: it is copied there, the original is never moved or deleted, and it leaves the shelf. The shelf only remembers where the files are (`shelf.txt`): nothing is copied into Bloop, and a file that has gone is forgotten. The open island has two pages, the player (or the home view) and the shelf, that slide into each other: two small dots at the bottom show which one it is and lead to the other, and so does the mouse wheel (not over the lyrics, which keep the wheel for scrolling). The dots are there while the shelf is on, even when it is empty, so it can be found. Switch it off in Screen -> Shelf.
- The Bluetooth pill shows the battery of the device (a small battery and the percentage, red when it is low) when Windows knows it: it is read from the "Bluetooth battery" property of the device (headphones and earbuds with a hands-free profile set it). Without it the pill is as before.
- A pill when the microphone is muted or unmuted (the keyboard's mute key, the mixer): "Microphone - Muted" with a slashed icon, "On" in orange. No sound; it goes with the status pills' switch.
- Cover brightness (Look -> Island look): a slider that makes the picture of the Cover look deeper or lighter (40-180 %, 100 as before).
- A volume pill: a slim pill with the bar and the number when the volume changes (volume keys, the mixer), or "Muted". It changes in place while a key is held, goes after a moment and stays away from the open player (it has its own slider). Switch it off in Alerts -> Pills.
- Rules per program (Alerts -> Programs): every program that has sent a notification is listed, and a press cycles Normal -> Muted (never a card or bubble, still listed in the home view) -> Longer (its cards stay twice as long).
- The equalizer follows the sound that plays: Bloop listens to what goes to the speakers (Chrome, Spotify, any app) and measures seven bands. Only levels are measured, nothing is recorded or sent. Switch it off in Music -> Player ("Equalizer follows the sound"); the bars then dance by themselves as before.
- A demo that runs in the browser (`web/`, build with `web/build.sh`): the real settings window with its live island, compiled to WebAssembly. One HTML file, nothing to download or install.
- The look *Cover* moves more visibly again (about twice as much as in its last version, with a test), and the strip above a player that hangs from the top edge no longer shows as a darker line.
- The look *Cover* is blurred smoothly (it showed blocky shapes with a bright red cover) and keeps bright colours deeper.
- The look *Cover* keeps white and grey covers dark (they made the island a muddy grey) and gives coloured covers fuller colour.
- An open player keeps the shape it was opened in (floating or hanging from the top edge) when another window is maximized or restored; it follows the window again when it closes.
- The notification bubble now slides back into the pill when its time is up, instead of vanishing in one frame.

### Good to know
- Windows 10 and 11, 64-bit. No account. The only things that leave your PC are the lyrics lookup (when lyrics are switched on: the song's title and artist go to LRCLIB) and the check for updates.
- Updates arrive by themselves (Settings → Updates).

## Before 1.0.0 - every change on the way, one by one
- **Fix the timing of one song, once:** hold **Ctrl** and turn the mouse wheel over the lyrics: up makes this song's words come earlier, down later (a
  tenth of a second a notch; the move shows in the header for a moment). It is remembered for that song (`lyric_timing.txt` in
  `%APPDATA%\DynamicIsland`) and added to the fixed move that every song has. The timed lyrics for a song differ from
  one upload to the next by a few tenths of a second, so one move cannot fit all songs. There are no buttons: nothing is added to the island.
- **A better pick among the lyric versions:** many people upload timed lyrics for the same song. Of the versions about as close in length as the
  best one, the one in the form the music apps show (with the backing vocals in brackets, and with the most words) is now taken.
- **Website: the suggestion box opens with an animation:** it grows out of the button that was pressed, its fields rise in one after another, and it shrinks back
  into the button when it is closed (Escape, a click outside, Close, or after sending). Nothing moves with reduced motion.
- **Website: the suggestion box is live:** "Drop a suggestion" opens a small form (an idea, and an email only if the visitor wants an answer) that sends
  through Formspree to the maker; if sending fails it says so and points to GitHub.
- **Website: the scrolled island has a steadier pace:** about 10 screens of scrolling (it had grown to 13): each scene gets about a screen, and only the small
  scenes inside a step (Wi-Fi, Bluetooth, battery; the microphone and its dot; the download and the copy) change with a little scrolling.
- **Website: the scrolled island starts with the face** (the resting pill with its eyes that look about and blink, then closed eyes and a z when it sleeps),
  and a layer left over from the downloads step no longer shows over the music pill. The download pill has an archive icon (a zip folder) instead of a blue
  square.
- **Memory of the settings window:** the three Inter fonts are read once and shared (about 4 MB less when the window opens); the layers the card is drawn on (each as
  big as the window) are let go a moment after the card stops moving, and when the window is closed the memory is handed back to Windows; the kept pictures of
  letters can no longer grow without end (a size that keeps moving, like a lit lyric line that grows, asked for new ones every picture); fewer pictures of Bloop are kept.
- **Updates come from the right repository:** a settings file made by an early version has the project's old name (`clovr1/dynamic-island-win`) as the place
  updates come from; it is now changed to `clovr1/bloop` when the file is read (a repository somebody chose on purpose stays).
- **Tidying:** `bloop.log` in the temp folder starts again once it passes a megabyte; a tip in Settings → Music (under the lyric styles) explains Ctrl and the mouse
  wheel for one song's timing; the website's scrolled island shows one plain screen without JavaScript; the lyrics picture of the README and the website shows the
  taller island; the compile warnings of the program are down from 43 to 2.
- **The dot capsule comes out after the pill:** when a program starts using the microphone or the camera, the pill that says so ("Microphone  Discord") is shown
  first, and only when it has finished and gone back does the small dot capsule come out beside the island (they used to appear together). It goes at
  once when the use ends. With the pills switched off the capsule comes out straight away.
- **The microphone and camera pill has a picture:** when a program starts using the microphone or the camera, the pill that announces it now shows a
  microphone (orange) or a camera (green) instead of a plain dot; then it goes, and only the small dot capsule beside the island stays (as before).
- **Website: more in the scrolled island:** the status step now goes through Wi-Fi, a Bluetooth device and the battery as you scroll a little, the microphone
  step shows the pill with the microphone and then the small dot capsule next to the resting island, the downloads step shows the download and then a
  copied pill, and the notification has new text.
- **Website: a light / dark button** in the top bar (it follows the system until it is pressed, then remembers the choice in the browser).
- **Website: the scrolled stage has an entrance:** coming up the page, the dark screen grows from a rounded card to the whole screen, the island drops in from
  the top edge with a little bounce, and the caption and the step dots fade in once it is pinned (none of it with reduced motion).
- **Website: the island changes as you scroll:** a new part of the page keeps one island on screen, and as you scroll it turns into what Bloop does, one
  thing at a time (music, lyrics, notifications, Wi-Fi and Bluetooth, microphone and camera, downloads), with a line of text for each. The stage covers the whole screen, edge to edge (a faint desktop with two windows and a taskbar behind the island, which grows with the screen), and a
  seventh scene shows the notch: with a maximized window the island hangs from the top edge as a slim notch. It is drawn in the
  page (no video), works on a phone, in the dark theme, and with reduced motion. Also: a suggestion box that sends through Formspree once a form id is set.
- **The ring turns at 60 pictures a second:** the settings window at home drew only 25 pictures a second, and Windows' own timers make it worse: a timer
  of 16 ms comes every 31 ms unless the program asks the system for finer ticks (a 40 ms one every 47 ms). The window now asks for 1 ms ticks while it
  wants 60 pictures a second (and lets go of them when it does not), and draws 60 pictures a second at home while it is the window in use (25 a second
  behind another window or with a card open and still).
- **Lyrics follow the clock more steadily:** the words were fixed at 1 s later than the time stamps of the lyrics file (since 0.23.0); it is now 0.5 s
  later (the value that fitted when it was tried on a real PC), and a song that does not fit is moved by hand with Ctrl and the wheel (see above).
  The song's position the system reports is a little different each time, which made the lyrics jump back and forth by a fraction of a second: it is
  smoothed now, a seek is still followed at once. There is no *Lyrics timing* slider in Settings.
- **Album art that arrives late (or in another format):** the island used to try for a song's picture 8 times, which a song change's burst of events
  could use up before a browser had handed the picture over, and then stayed grey. It now keeps trying for a minute and a half (looking again every
  second or so while it is missing) and also reads WebP, GIF and BMP pictures, not only JPEG and PNG. When it cannot get one, the reason is in the
  log (`bloop.log` in the temp folder).
- **The karaoke wipe slows with the singer:** a line that is followed soon by the next one is now spread over the whole time until that line, so when the
  singer slows down or holds a note the wipe slows with them instead of finishing early; the last word of a line, which is often held, gets a little more of the time.
- **A long lyric line no longer touches the island's right edge:** the lit line is drawn a little bigger than the others, so a row that just fitted
  when small ran into the edge when lit. Rows are now broken a little earlier, so the lit line stays between the margins.
- **More room for the lyrics:** the island is 32 px taller while the lyrics are on (232 instead of 200), so there is a line before and after the lit
  one in view even when the lit line wraps into two rows.
- **A two-row lyric line no longer cuts off the next one:** when the lit line wraps into two rows, the line after it used to be cut in half by the
  island's lower edge. The view now moves up until the next line fits whole. The karaoke wipe runs a hair ahead of the clock (0.1 s).
- **Karaoke lyrics follow the words:** the bright wipe of the Karaoke lyrics style now goes letter by letter along the line, in the small pill and in
  the open player. When the lyrics file has the times of the words (the "enhanced" LRC format, `<00:12.30>` before a word or syllable) it follows
  them exactly. Otherwise, as before, only the start of each line is known, so the singing of a line is estimated, but now it is spread over the
  words partly by their syllables (a long word takes a little longer than a short one) and smoothed, so the wipe keeps a steady pace without
  stopping or racing from word to word, and it runs a hair ahead of the clock.
  How fast a line is sung is no longer a fixed guess: it is worked out from the song's own lines (lines are mostly sung one after the other, so the
  time to the next line says how fast this song goes), so a fast song gets a fast wipe and a slow one a slow wipe.
- **Bloop minds his own business when the mouse is away:** with the mouse outside the settings window he does not follow it: he looks around by
  himself now and then (and his eyes ease to where they look instead of jumping). A window that is not in front is drawn about 25 times a second
  (it was 5), so his blinks and glances stay smooth.
- **Pill face sleeps:** when nothing happens for 20 seconds the resting pill's eyes close and two small *z* float up beside them. After
  90 seconds it sleeps deeply (the z's stop moving and the island wakes up less often to save power). Move the mouse and it wakes with
  eyes that open over half a second and a short "!". While the mouse keeps moving it never falls asleep.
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
- **A new settings window, Bloop himself:** Bloop is a small pill, like the island, in the middle of the window (a thin cream rim, two tall pill eyes
  that follow the mouse, a small orange smile; peeking out from behind an open card he is a round bubble; he wobbles, blinks, and squishes when you poke him or flip a switch; when the mouse is still for 20 seconds his eyes close and a couple of z's float up, and he wakes when it moves: the eyes open over half a second, with a small squish and a short "!"), with the live island above him
  and the six pages as labels going **round him on a slow ring** (evenly spaced, no lines at all; the ring turns about once a minute and a half, and each label pulls a trail of little bubbles behind it so the direction can be seen). The ring slows to a stop while the mouse is on a label (which then holds still, easy to press) and while a page is open. Press a label and Bloop swells a little and **pops** (an oval ring and little drops fly out), a cream circle comes out of where he was and grows into the page's card (solid from the first moment, about a second in all), the labels fly outward and fade, and he forms again
  **behind the card** (centred under the island) and **peeks out from behind it**: now from the left, now from the right, from the top or
  the bottom, or from a corner (he picks a place with room, stays a few seconds, ducks back and comes out somewhere else), looking at the mouse or at the card.
  The card has tabs for its groups (*Cards / Pills / Privacy* ...), its switches as round buttons (a picture and a name, lit = orange; a lone switch is a
  row) and every slider as a **tank of water** you drag up and down (the water sloshes and bubbles rise; the value is under it). Pressing another tab
  does not move the card: the round buttons pop away one by one like bubbles and the new ones swell in, and the card eases to its new height. Options and buttons are on the card too.
  Point at a button to read what it does. *Back* (or Bloop) goes back. The island in this window is only shown, never touched: it opens by itself to
  show what you changed (lyrics, a notification, a pill ...) while the card is put away.
- **The maximized-window demo is a proper window, and it moves:** under the notch there is a window with its title bar (app icon, title, minimize / maximize / close) and the first lines of its page; it starts floating a little way down, rises and grows to the top of the screen (maximizes), and only then does the island turn into a notch. It goes back down the same way when the demonstration ends.
- **Karaoke in the pill:** with *Karaoke* chosen, the line of lyrics in the island's pill (when it is not open) now lights up word by word, left to right, as it is sung, like in the open player.
- **Fixed: buttons of the card did not react:** while Bloop floated, the list of places to press was reshuffled every picture, so one or two of the card's buttons or tabs could stop answering. They always answer now (a test clicks every label, tab and button with a real mouse).
- **Quit is easy to reach:** a small *Quit* button sits at the top right of the settings window on every page (even before a page is open); one press asks *Quit Bloop?* with *Yes, quit* and *Cancel* (a press anywhere else puts the question away). And the tray icon has a menu now: left click opens *Settings* as before, **right click** shows *Settings* and *Quit Bloop*, so closing the island never needs the settings window.
- **Fixed:** while only the island of the settings window moved, the top bar's right side (Save, Discard, Quit) was wiped in the window's internal picture (what you saw was right, but a later partial picture could be wrong).
- **Back, Discard and Save are on the card:** the way back is in the card's footer now (not far away at the bottom left of the window), and when something was changed *Discard* and *Save* are there too, right next to what you changed (they stay in the top bar when no card is open).
- **The water keeps moving:** while a tank of water is on a card its surface and bubbles move all the time (they stopped after a moment before).
- **No ghost over the island:** while the island shows something by itself (the player, a notification ...) the card shrinks away completely instead of staying as a faint shape over it, and the press ripples are not drawn over it.
- **One look, in the colours of Bloop:** the settings window is black like the island, flat (no coloured glows, no rainbow), with cream cards and one orange accent; there is no theme picker any more. The island itself stays black.
- **One switch is a row:** a group with a single switch shows it as a row of the cream card; round buttons are for two or more. Long lines of text on the card wrap instead of being cut off.
- **Soft sounds:** a page opens with a soft *bloop*, a switch goes on with a *plip* and off with a *tok*, poking Bloop makes a *bloop*. A big or maximized window keeps the whole scene in the middle.
- **The island shows it by itself:** choose *Karaoke* or *Smooth* (or switch *Lyrics button* on) and the live island shows the lyrics in its pill for a few seconds, in the style you chose, without opening and without covering the card; the volume option in the player section opens the player instead. The demo buttons under the stage are gone: nothing to start by hand.
- **Other settings are shown off too:** switch on *Status pills*, *Copied pill*, *Download pill*, *Microphone and camera dot* or *Bluetooth
  device pills* and the live island shows that pill at once; change a *Notifications* setting (or how long a card stays) and it shows a notification;
  pick a *maximized window* option or switch on *Hide for full-screen apps* and it pretends for a few seconds; switch on *Pill face* and the face
  shows; switch on *Sound effects* (or let go of the volume) and it plays a sound.
- **The website and the README follow the new window:** the picture of the settings window, the tutorial step and the texts describe Bloop and the round switches; the colour-theme picker of the demo and the words *six colour themes* are gone (the app has one look).
- **Much lighter, at the start and while it runs:**
  - Opening the settings window takes about a tenth of what it did (the six pages are no longer all drawn once up front: ~115 ms → ~10 ms here).
  - The island's own picture is about 5 times cheaper (the clipping to the island's shape was applied to the whole canvas for every picture; now only to the box round the island). That helps the island on the screen too.
  - The card's shadow and body, and Bloop's bubble, are drawn once per size and put in place instead of being drawn again every picture; the trail of bubbles is cheaper; a page with a tank of water costs about a third of before.
  - The window draws 25 pictures a second while it just sits there (60 while you use it), only a few a second while it is behind another window, and none while it is minimized.
  - Opening the audio device for the sound effects (it can take long with some drivers, a Bluetooth headset for one) no longer holds up the start of the app: it happens in the background.
- **Smoother settings window:** the satellites' pictures are kept instead of being drawn again every picture, the comet tails and the dots are
  cheaper, the card is drawn on a small layer, and the window draws 30 pictures a second while it just sits there (60 while you use it), and the mouse no longer makes the window draw hundreds of pictures a second (which also froze the orbiting while the mouse moved). Opening
  a card takes about half as long. The small planets of a satellite no longer land on top of each other.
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
