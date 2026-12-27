//! The user's settings: a small text file (`key = value` lines) that is easy to read and to repair by hand.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MaxMode {
    /// under a maximized window the island becomes a slim notch (music) / hides (nothing playing)
    Notch,
    /// under a maximized window the island always hides (the top edge brings it back)
    Hide,
    /// ignore maximized windows: the island stays as it is
    Normal,
}

/// The looks of the island: a name and three colours that drift over each other (a flat colour when they are the same). The last one,
/// "Cover", takes its colours from the cover of the song that plays; the colours here are only for the picture of it in Settings.
/// All of them are dark enough for the island's white text.
pub const LOOKS: [(&str, [[u8; 3]; 3]); 6] = [
    ("Black", [[0, 0, 0], [0, 0, 0], [0, 0, 0]]),
    ("Aurora", [[6, 78, 88], [58, 26, 120], [14, 96, 58]]),
    ("Sunset", [[134, 38, 24], [104, 24, 94], [140, 78, 14]]),
    ("Ocean", [[8, 48, 120], [6, 100, 120], [46, 28, 118]]),
    ("Berry", [[120, 24, 84], [70, 24, 130], [132, 40, 62]]),
    ("Cover", [[130, 64, 40], [110, 34, 90], [60, 44, 120]]),
];

/// What a program's notifications get.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AppRule {
    Normal,
    /// never shown as a card or bubble (they are still listed in the island's home view)
    Mute,
    /// a card stays twice as long
    Long,
}

impl AppRule {
    pub fn next(self) -> AppRule {
        match self {
            AppRule::Normal => AppRule::Mute,
            AppRule::Mute => AppRule::Long,
            AppRule::Long => AppRule::Normal,
        }
    }
}

/// A program's name as it is kept in the rules: no separators, not too long.
fn clean_app(name: &str) -> String {
    name.chars().filter(|c| !c.is_control() && *c != ';' && *c != '=').take(60).collect::<String>().trim().to_string()
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub show_music_pill: bool,
    pub hide_when_player_front: bool,
    pub notifications: bool,
    pub use_bubble: bool,
    /// seconds a notification card stays (2..=20)
    pub card_secs: u32,
    pub lyrics_button: bool,
    /// lyrics timing: 0..=60, 30 = on time; each step is a tenth of a second (+ = the lines come later)
    /// how the lyrics move: 0 smooth, 1 focus, 2 colour (the lit line takes the colour of the cover)
    pub lyrics_anim: u8,
    pub maximized: MaxMode,
    pub fullscreen_hide: bool,
    /// size of the whole island, percent (80..=140)
    pub scale_pct: u32,
    /// animation speed, percent (50..=200)
    pub speed_pct: u32,
    /// how deep or light the picture of the Cover look is (percent, 100 as designed)
    pub cover_light: u32,
    /// equalizer in the cover's colour (false = white)
    pub accent_eq: bool,
    pub check_updates: bool,
    /// "owner/repo" on GitHub that new versions are published to
    pub update_repo: String,
    /// the island's look: an index into `LOOKS` (0 is the black island as it always was)
    pub theme: u8,
    /// quick-setting and battery pills (Wi-Fi, Bluetooth, charging ...)
    pub status_pills: bool,
    /// notifications stay quiet (only listed) while Windows' Do Not Disturb is on
    pub dnd_quiet: bool,
    /// a pill with the device's picture when a Bluetooth device connects
    pub device_pills: bool,
    /// a small pill when something is copied (what kind of thing, never its content)
    pub copied_pill: bool,
    /// a little face in the resting pill (nothing playing)
    pub mascot: bool,
    /// a dot beside the island while a program uses the microphone or the camera (and a pill when it starts)
    pub privacy_dots: bool,
    /// a pill with the file's name while something is downloaded into the Downloads folder
    pub download_pill: bool,
    /// while a game or another full-screen app is in front, pause the animations, the sounds and the watching
    pub pause_in_games: bool,
    /// while Bloop runs, Windows' own notification banners are off (the island shows them instead)
    pub hide_windows_popups: bool,
    /// soft sound effects (opening, closing, notifications)
    pub sounds: bool,
    /// 0..=100
    pub volume: u32,
    /// a volume slider for the music in the open player
    pub player_volume: bool,
    /// rules for single programs' notifications (name, rule); the programs that are not listed are Normal
    pub app_rules: Vec<(String, AppRule)>,
    /// a slim pill with the volume when it is changed (volume keys, the mixer)
    pub volume_pill: bool,
    /// the file shelf: files dragged onto the island stay there until they are dragged out again
    pub shelf: bool,
    /// a slim pill when Caps Lock is turned on or off
    pub caps_pill: bool,
    /// a slim pill when Num Lock is turned on or off
    pub num_pill: bool,
    /// while a program uses the microphone or the camera (a call), notifications are only listed in the home view
    pub call_quiet: bool,
    /// cards and the list show only which program wrote, not what the message says (for a shared screen)
    pub hide_text: bool,
    /// the island opens only when it is clicked (not by hovering)
    pub click_open: bool,
    /// the music pauses when a program starts using the microphone (a call)
    pub pause_on_call: bool,
    /// where the island sits along the top edge: 0 far left .. 50 centre .. 100 far right
    pub pos_x: u32,
    /// which screen the island lives on: 1 = the main screen, 2 = the next one, ... (the main one if there is no such screen)
    pub monitor: u32,
    /// the battery pills (plugged in, unplugged, low, full)
    pub battery_pill: bool,
    /// "Low Battery" shows at this percentage
    pub low_battery_pct: u32,
    /// between two hours of the day (local time) notifications are only listed
    pub quiet_hours: bool,
    pub quiet_from: u32,
    pub quiet_to: u32,
    /// a click on a card with a one-time code copies the code
    pub copy_codes: bool,
    /// a pill with the cover, title and artist when a new song begins while the player is closed
    pub song_pill: bool,
    /// how long the mouse rests on the island before it opens (milliseconds)
    pub open_delay_ms: u32,
    /// the equalizer bars follow the sound that is playing (otherwise they dance by themselves)
    pub real_eq: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            show_music_pill: true,
            hide_when_player_front: true,
            notifications: true,
            use_bubble: true,
            card_secs: 3,
            lyrics_button: true,
            lyrics_anim: 0,
            maximized: MaxMode::Notch,
            fullscreen_hide: true,
            scale_pct: 100,
            speed_pct: 100,
            cover_light: 100,
            accent_eq: true,
            check_updates: true,
            update_repo: "clovr1/bloop".to_string(),
            theme: 0,
            status_pills: true,
            dnd_quiet: true,
            device_pills: true,
            copied_pill: true,
            mascot: true,
            privacy_dots: true,
            download_pill: true,
            pause_in_games: true,
            hide_windows_popups: true,
            sounds: true,
            volume: 30,
            player_volume: true,
            app_rules: Vec::new(),
            volume_pill: true,
            shelf: true,
            caps_pill: true,
            num_pill: false,
            call_quiet: false,
            hide_text: false,
            click_open: false,
            pause_on_call: false,
            pos_x: 50,
            monitor: 1,
            battery_pill: true,
            low_battery_pct: 20,
            quiet_hours: false,
            quiet_from: 22,
            quiet_to: 7,
            copy_codes: true,
            song_pill: true,
            open_delay_ms: 60,
            real_eq: true,
        }
    }
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.trim().to_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn parse_rules(v: &str) -> Vec<(String, AppRule)> {
    let mut out: Vec<(String, AppRule)> = Vec::new();
    for part in v.split(';').take(60) {
        if let Some((n, r)) = part.rsplit_once('=') {
            let rule = match r.trim() {
                "mute" => AppRule::Mute,
                "long" => AppRule::Long,
                _ => continue,
            };
            let n = clean_app(n);
            if !n.is_empty() && !out.iter().any(|(o, _)| o.eq_ignore_ascii_case(&n)) {
                out.push((n, rule));
            }
        }
    }
    out
}

fn rules_text(rules: &[(String, AppRule)]) -> String {
    rules.iter().map(|(n, r)| format!("{}={}", n, if *r == AppRule::Mute { "mute" } else { "long" })).collect::<Vec<_>>().join(";")
}

impl Settings {
    /// Lenient: unknown lines are ignored, bad values fall back to the default, numbers are kept in their range.
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim().to_lowercase(), v.trim());
            let b = parse_bool(v);
            let n = v.parse::<u32>().ok();
            match k.as_str() {
                "show_music_pill" => s.show_music_pill = b.unwrap_or(s.show_music_pill),
                "hide_when_player_front" => s.hide_when_player_front = b.unwrap_or(s.hide_when_player_front),
                "notifications" => s.notifications = b.unwrap_or(s.notifications),
                "use_bubble" => s.use_bubble = b.unwrap_or(s.use_bubble),
                "card_secs" => s.card_secs = n.unwrap_or(s.card_secs),
                "lyrics_button" => s.lyrics_button = b.unwrap_or(s.lyrics_button),
                "maximized" => {
                    s.maximized = match v.to_lowercase().as_str() {
                        "notch" => MaxMode::Notch,
                        "hide" => MaxMode::Hide,
                        "normal" => MaxMode::Normal,
                        _ => s.maximized,
                    }
                }
                "fullscreen_hide" => s.fullscreen_hide = b.unwrap_or(s.fullscreen_hide),
                "scale_pct" => s.scale_pct = n.unwrap_or(s.scale_pct),
                "speed_pct" => s.speed_pct = n.unwrap_or(s.speed_pct),
                "cover_light" => s.cover_light = n.unwrap_or(s.cover_light),
                "accent_eq" => s.accent_eq = b.unwrap_or(s.accent_eq),
                "check_updates" => s.check_updates = b.unwrap_or(s.check_updates),
                "update_repo" => s.update_repo = v.to_string(),
                "status_pills" => s.status_pills = parse_bool(v).unwrap_or(s.status_pills),
                "sounds" => s.sounds = parse_bool(v).unwrap_or(s.sounds),
                "player_volume" => s.player_volume = parse_bool(v).unwrap_or(s.player_volume),
                "app_rules" => s.app_rules = parse_rules(v),
                "volume_pill" => s.volume_pill = parse_bool(v).unwrap_or(s.volume_pill),
                "shelf" => s.shelf = parse_bool(v).unwrap_or(s.shelf),
                "num_pill" => s.num_pill = parse_bool(v).unwrap_or(s.num_pill),
                "caps_pill" => s.caps_pill = parse_bool(v).unwrap_or(s.caps_pill),
                "call_quiet" => s.call_quiet = parse_bool(v).unwrap_or(s.call_quiet),
                "hide_text" => s.hide_text = parse_bool(v).unwrap_or(s.hide_text),
                "click_open" => s.click_open = parse_bool(v).unwrap_or(s.click_open),
                "pause_on_call" => s.pause_on_call = parse_bool(v).unwrap_or(s.pause_on_call),
                "battery_pill" => s.battery_pill = parse_bool(v).unwrap_or(s.battery_pill),
                "low_battery_pct" => s.low_battery_pct = v.trim().parse::<u32>().map(|d| d.clamp(5, 50)).unwrap_or(20),
                "quiet_hours" => s.quiet_hours = parse_bool(v).unwrap_or(s.quiet_hours),
                "quiet_from" => s.quiet_from = v.trim().parse::<u32>().map(|d| d.min(23)).unwrap_or(22),
                "quiet_to" => s.quiet_to = v.trim().parse::<u32>().map(|d| d.min(23)).unwrap_or(7),
                "copy_codes" => s.copy_codes = parse_bool(v).unwrap_or(s.copy_codes),
                "song_pill" => s.song_pill = parse_bool(v).unwrap_or(s.song_pill),
                "monitor" => s.monitor = v.trim().parse::<u32>().map(|d| d.clamp(1, 4)).unwrap_or(1),
                "pos_x" => s.pos_x = v.trim().parse::<u32>().map(|d| d.min(100)).unwrap_or(50),
                "open_delay_ms" => s.open_delay_ms = v.trim().parse::<u32>().map(|d| d.clamp(30, 800)).unwrap_or(60),
                "real_eq" => s.real_eq = parse_bool(v).unwrap_or(s.real_eq),
                "volume" => s.volume = v.trim().parse().unwrap_or(30),
                "hide_windows_popups" => s.hide_windows_popups = parse_bool(v).unwrap_or(s.hide_windows_popups),
                "lyrics_style" => s.lyrics_anim = v.trim().parse().unwrap_or(0),
                "device_pills" => s.device_pills = parse_bool(v).unwrap_or(s.device_pills),
                "copied_pill" => s.copied_pill = parse_bool(v).unwrap_or(s.copied_pill),
                "mascot" => s.mascot = parse_bool(v).unwrap_or(s.mascot),
                "privacy_dots" => s.privacy_dots = parse_bool(v).unwrap_or(s.privacy_dots),
                "download_pill" => s.download_pill = parse_bool(v).unwrap_or(s.download_pill),
                "pause_in_games" => s.pause_in_games = parse_bool(v).unwrap_or(s.pause_in_games),
                "dnd_quiet" => s.dnd_quiet = parse_bool(v).unwrap_or(s.dnd_quiet),
                "theme" => s.theme = v.trim().parse().unwrap_or(0),
                _ => {}
            }
        }
        s.clamp();
        s
    }

    /// The rule for a program (by its name, capitals do not matter).
    pub fn rule_for(&self, app: &str) -> AppRule {
        self.app_rules.iter().find(|(n, _)| n.eq_ignore_ascii_case(app)).map(|(_, r)| *r).unwrap_or(AppRule::Normal)
    }

    /// Set a program's rule (Normal removes it).
    pub fn set_rule(&mut self, app: &str, rule: AppRule) {
        let app = clean_app(app);
        if app.is_empty() {
            return;
        }
        self.app_rules.retain(|(n, _)| !n.eq_ignore_ascii_case(&app));
        if rule != AppRule::Normal {
            self.app_rules.push((app, rule));
        }
    }

    pub fn clamp(&mut self) {
        self.app_rules.truncate(60);
        self.card_secs = self.card_secs.clamp(2, 20);
        self.scale_pct = self.scale_pct.clamp(80, 140);
        self.speed_pct = self.speed_pct.clamp(50, 200);
        self.cover_light = self.cover_light.clamp(40, 180);
        self.pos_x = self.pos_x.min(100);
        self.monitor = self.monitor.clamp(1, 4);
        self.quiet_from = self.quiet_from.min(23);
        self.quiet_to = self.quiet_to.min(23);
        self.low_battery_pct = self.low_battery_pct.clamp(5, 50);
        self.open_delay_ms = self.open_delay_ms.clamp(30, 800);
        // (a look this build does not know falls back to black)
        if self.theme as usize >= LOOKS.len() {
            self.theme = 0;
        }
        self.volume = self.volume.min(100);
        // (older files had a `lyrics_anim` key with karaoke among its styles: it is not read any more)
        self.lyrics_anim = self.lyrics_anim.min(2);
        // an "owner/repo" is letters, digits, - _ . and one slash; anything else is dropped
        let ok = self.update_repo.split('/').count() == 2 && self.update_repo.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c));
        // the project's old name (a settings file made by an early version has it): updates come from where the releases are now
        if !ok || self.update_repo.eq_ignore_ascii_case("clovr1/dynamic-island-win") {
            // an empty or odd value (an old settings file) falls back to the project's own repository
            self.update_repo = Settings::default().update_repo;
        }
    }

    pub fn to_text(&self) -> String {
        let b = |v: bool| if v { "yes" } else { "no" };
        format!(
            "# Bloop settings (you can edit this file; the island reads it when it starts)\n\
             show_music_pill = {}\nhide_when_player_front = {}\nnotifications = {}\nuse_bubble = {}\ncard_secs = {}\nlyrics_button = {}\n\
             maximized = {}\nfullscreen_hide = {}\nscale_pct = {}\nspeed_pct = {}\naccent_eq = {}\ncheck_updates = {}\nupdate_repo = {}\ntheme = {}\nstatus_pills = {}\ndnd_quiet = {}\nsounds = {}\nvolume = {}\nplayer_volume = {}\ndevice_pills = {}\nhide_windows_popups = {}\nlyrics_style = {}\ncopied_pill = {}\nmascot = {}\nprivacy_dots = {}\ndownload_pill = {}\npause_in_games = {}\nreal_eq = {}\nvolume_pill = {}\napp_rules = {}\ncover_light = {}\nshelf = {}\ncaps_pill = {}\ncall_quiet = {}\nhide_text = {}\nclick_open = {}\nopen_delay_ms = {}\npause_on_call = {}\npos_x = {}\nbattery_pill = {}\nlow_battery_pct = {}\nquiet_hours = {}\nquiet_from = {}\nquiet_to = {}\ncopy_codes = {}\nnum_pill = {}\nsong_pill = {}\nmonitor = {}\n",
            b(self.show_music_pill),
            b(self.hide_when_player_front),
            b(self.notifications),
            b(self.use_bubble),
            self.card_secs,
            b(self.lyrics_button),
            match self.maximized {
                MaxMode::Notch => "notch",
                MaxMode::Hide => "hide",
                MaxMode::Normal => "normal",
            },
            b(self.fullscreen_hide),
            self.scale_pct,
            self.speed_pct,
            b(self.accent_eq),
            b(self.check_updates),
            self.update_repo,
            self.theme,
            b(self.status_pills),
            b(self.dnd_quiet),
            b(self.sounds),
            self.volume,
            b(self.player_volume),
            b(self.device_pills),
            b(self.hide_windows_popups),
            self.lyrics_anim,
            b(self.copied_pill),
            b(self.mascot),
            b(self.privacy_dots),
            b(self.download_pill),
            b(self.pause_in_games),
            b(self.real_eq),
            b(self.volume_pill),
            rules_text(&self.app_rules),
            self.cover_light,
            b(self.shelf),
            b(self.caps_pill),
            b(self.call_quiet),
            b(self.hide_text),
            b(self.click_open),
            self.open_delay_ms,
            b(self.pause_on_call),
            self.pos_x,
            b(self.battery_pill),
            self.low_battery_pct,
            b(self.quiet_hours),
            self.quiet_from,
            self.quiet_to,
            b(self.copy_codes),
            b(self.num_pill),
            b(self.song_pill),
            self.monitor
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut s = Settings::default();
        s.card_secs = 9;
        s.maximized = MaxMode::Hide;
        s.scale_pct = 115;
        s.update_repo = "someone/dynamic-island".into();
        s.accent_eq = false;
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn the_old_name_of_the_project_is_updated_to_the_new_one() {
        let s = Settings::parse("update_repo = clovr1/dynamic-island-win\n");
        assert_eq!(s.update_repo, "clovr1/bloop");
        let t = Settings::parse("update_repo = Clovr1/Dynamic-Island-Win\n");
        assert_eq!(t.update_repo, "clovr1/bloop");
        // another repository somebody chose on purpose stays
        assert_eq!(Settings::parse("update_repo = someone/else\n").update_repo, "someone/else");
    }

    #[test]
    fn bad_input_is_harmless() {
        let s = Settings::parse("card_secs = 9999\nscale_pct = 5\nmaximized = sideways\nupdate_repo = ../../etc\nnonsense\nnotifications = maybe\n");
        assert_eq!(s.card_secs, 20);
        assert_eq!(s.scale_pct, 80);
        assert_eq!(s.maximized, MaxMode::Notch);
        assert_eq!(s.update_repo, Settings::default().update_repo);
        assert!(s.notifications);
    }
}
