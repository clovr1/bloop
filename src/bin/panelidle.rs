use island::panel::Panel;
use island::settings::Settings;
fn main() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    for _ in 0..120 { p.tick(1.0 / 60.0); let _ = p.frame(); }
    for _ in 0..20 { p.tick(1.0 / 60.0); let _ = p.frame(); }
}
