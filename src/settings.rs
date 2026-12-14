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

/// Which AI service "Ask screen" sends the picture of the screen to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AskProvider {
    /// Google's Gemini API (a key from Google AI Studio)
    Gemini,
    /// Anthropic's Claude API
    Claude,
}

/// What "Ask screen" takes a picture of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AskScope {
    /// only the window that is in front (less private data leaves the PC, and the text is sharper)
    Window,
    /// the whole screen the window is on
    Screen,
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
    /// how the lyrics move: 0 smooth, 1 instant, 2 focus, 3 karaoke
    pub lyrics_anim: u8,
    pub maximized: MaxMode,
    pub fullscreen_hide: bool,
    /// size of the whole island, percent (80..=140)
    pub scale_pct: u32,
    /// animation speed, percent (50..=200)
    pub speed_pct: u32,
    /// equalizer in the cover's colour (false = white)
    pub accent_eq: bool,
    pub check_updates: bool,
    /// "owner/repo" on GitHub that new versions are published to
    pub update_repo: String,
    /// colour theme of the settings window (index into panel::THEMES)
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
    /// "Ask screen": a hotkey sends a picture of the screen to an AI service and the answer appears in the island. Off until the user
    /// switches it on (and adds their own key): it is the only thing in Bloop that sends something of the screen anywhere.
    pub ask_enabled: bool,
    pub ask_provider: AskProvider,
    pub ask_scope: AskScope,
    /// the model to ask; empty = the provider's default (a hand-edited value in settings.ini is kept as it is)
    pub ask_model: String,
    /// the key combination that asks about the screen, as text (see `ask::Hotkey`)
    pub ask_hotkey: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            show_music_pill: true,
            hide_when_player_front: true,
            notifications: true,
            use_bubble: true,
            card_secs: 5,
            lyrics_button: true,
            lyrics_anim: 0,
            maximized: MaxMode::Notch,
            fullscreen_hide: true,
            scale_pct: 100,
            speed_pct: 100,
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
            ask_enabled: false,
            ask_provider: AskProvider::Gemini,
            ask_scope: AskScope::Window,
            ask_model: String::new(),
            ask_hotkey: crate::ask::DEFAULT_HOTKEY.to_string(),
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
                "accent_eq" => s.accent_eq = b.unwrap_or(s.accent_eq),
                "check_updates" => s.check_updates = b.unwrap_or(s.check_updates),
                "update_repo" => s.update_repo = v.to_string(),
                "status_pills" => s.status_pills = parse_bool(v).unwrap_or(s.status_pills),
                "sounds" => s.sounds = parse_bool(v).unwrap_or(s.sounds),
                "player_volume" => s.player_volume = parse_bool(v).unwrap_or(s.player_volume),
                "volume" => s.volume = v.trim().parse().unwrap_or(30),
                "hide_windows_popups" => s.hide_windows_popups = parse_bool(v).unwrap_or(s.hide_windows_popups),
                "lyrics_anim" => s.lyrics_anim = v.trim().parse().unwrap_or(0),
                "device_pills" => s.device_pills = parse_bool(v).unwrap_or(s.device_pills),
                "copied_pill" => s.copied_pill = parse_bool(v).unwrap_or(s.copied_pill),
                "mascot" => s.mascot = parse_bool(v).unwrap_or(s.mascot),
                "privacy_dots" => s.privacy_dots = parse_bool(v).unwrap_or(s.privacy_dots),
                "download_pill" => s.download_pill = parse_bool(v).unwrap_or(s.download_pill),
                "pause_in_games" => s.pause_in_games = parse_bool(v).unwrap_or(s.pause_in_games),
                "dnd_quiet" => s.dnd_quiet = parse_bool(v).unwrap_or(s.dnd_quiet),
                "theme" => s.theme = v.trim().parse().unwrap_or(0),
                "ask_enabled" => s.ask_enabled = parse_bool(v).unwrap_or(s.ask_enabled),
                "ask_provider" => {
                    s.ask_provider = match v.to_lowercase().as_str() {
                        "gemini" => AskProvider::Gemini,
                        "claude" => AskProvider::Claude,
                        _ => s.ask_provider,
                    }
                }
                "ask_scope" => {
                    s.ask_scope = match v.to_lowercase().as_str() {
                        "window" => AskScope::Window,
                        "screen" => AskScope::Screen,
                        _ => s.ask_scope,
                    }
                }
                "ask_model" => s.ask_model = v.to_string(),
                "ask_hotkey" => s.ask_hotkey = v.to_string(),
                _ => {}
            }
        }
        s.clamp();
        s
    }

    pub fn clamp(&mut self) {
        self.card_secs = self.card_secs.clamp(2, 20);
        self.scale_pct = self.scale_pct.clamp(80, 140);
        self.speed_pct = self.speed_pct.clamp(50, 200);
        self.theme = 0; // (there is only one look now)
        self.volume = self.volume.min(100);
        // 0 smooth, 1 karaoke (older files had four styles: karaoke was 3, the others become smooth)
        self.lyrics_anim = if self.lyrics_anim >= 3 { 1 } else if self.lyrics_anim == 1 { 1 } else { 0 };
        // a model name is letters, digits and - _ . : only (it goes into a web address); anything else means "the default"
        if self.ask_model.len() > 64 || !self.ask_model.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c)) {
            self.ask_model.clear();
        }
        // a hotkey that cannot be read (or that has no modifier) means "the usual one"; a readable one is written the usual way
        self.ask_hotkey = crate::ask::Hotkey::parse(&self.ask_hotkey).map(|h| h.text()).unwrap_or_else(|| crate::ask::DEFAULT_HOTKEY.to_string());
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
             maximized = {}\nfullscreen_hide = {}\nscale_pct = {}\nspeed_pct = {}\naccent_eq = {}\ncheck_updates = {}\nupdate_repo = {}\ntheme = {}\nstatus_pills = {}\ndnd_quiet = {}\nsounds = {}\nvolume = {}\nplayer_volume = {}\ndevice_pills = {}\nhide_windows_popups = {}\nlyrics_anim = {}\ncopied_pill = {}\nmascot = {}\nprivacy_dots = {}\ndownload_pill = {}\npause_in_games = {}\nask_enabled = {}\nask_provider = {}\nask_scope = {}\nask_model = {}\nask_hotkey = {}\n",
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
            b(self.ask_enabled),
            match self.ask_provider {
                AskProvider::Gemini => "gemini",
                AskProvider::Claude => "claude",
            },
            match self.ask_scope {
                AskScope::Window => "window",
                AskScope::Screen => "screen",
            },
            self.ask_model,
            self.ask_hotkey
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
    fn ask_screen_is_off_by_default_and_round_trips() {
        let d = Settings::default();
        assert!(!d.ask_enabled);
        assert_eq!((d.ask_provider, d.ask_scope), (AskProvider::Gemini, AskScope::Window));
        let mut s = Settings::default();
        s.ask_enabled = true;
        s.ask_provider = AskProvider::Claude;
        s.ask_scope = AskScope::Screen;
        s.ask_model = "claude-sonnet-5-5".into();
        assert_eq!(Settings::parse(&s.to_text()), s);
        // an older settings file without these lines keeps the defaults
        assert_eq!(Settings::parse("sounds = no\n").ask_enabled, false);
    }

    #[test]
    fn the_hotkey_is_kept_and_a_bad_one_becomes_the_usual_one() {
        let mut s = Settings::default();
        assert_eq!(s.ask_hotkey, "Ctrl+Alt+Space");
        s.ask_hotkey = "shift+ctrl+f9".into();
        let back = Settings::parse(&s.to_text());
        assert_eq!(back.ask_hotkey, "Ctrl+Shift+F9");
        assert_eq!(Settings::parse("ask_hotkey = Space\n").ask_hotkey, "Ctrl+Alt+Space");
        assert_eq!(Settings::parse("ask_hotkey = \n").ask_hotkey, "Ctrl+Alt+Space");
    }

    #[test]
    fn ask_screen_bad_input_is_harmless() {
        let s = Settings::parse("ask_provider = skynet\nask_scope = galaxy\nask_enabled = maybe\nask_model = ../../etc/passwd\n");
        assert_eq!(s.ask_provider, AskProvider::Gemini);
        assert_eq!(s.ask_scope, AskScope::Window);
        assert!(!s.ask_enabled);
        assert_eq!(s.ask_model, "");
        let long = format!("ask_model = {}\n", "a".repeat(200));
        assert_eq!(Settings::parse(&long).ask_model, "");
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
