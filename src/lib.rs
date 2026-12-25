pub mod anim;
pub mod brands;
pub mod clock;
pub mod codes;
pub mod deviceicons;
pub mod gfx;
pub mod glyphs;
pub mod lyrics;
pub mod panel;
pub mod settings;
pub mod spectrum;
pub mod svgpath;
pub mod sysicons;
pub mod ui;
pub mod version;
pub mod wallpaper;
pub mod watchlogic;

#[cfg(windows)]
pub mod loopback;
#[cfg(windows)]
pub mod media;
#[cfg(windows)]
pub mod net;
#[cfg(windows)]
pub mod popups;
#[cfg(windows)]
pub mod sound;
#[cfg(windows)]
pub mod sys;
#[cfg(windows)]
pub mod volume;
#[cfg(windows)]
pub mod settings_win;
#[cfg(windows)]
pub mod shelf_win;
#[cfg(windows)]
pub mod update;
#[cfg(windows)]
pub mod notify;
#[cfg(windows)]
pub mod watch;
#[cfg(windows)]
pub mod win;
