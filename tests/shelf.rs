//! The file shelf: files dragged onto the island stay there; the island opens into the shelf, files can be opened, removed and taken out.
use island::settings::Settings;
use island::ui::{Hit, MediaInfo, Mode, Ui, TOP, W};

fn calm(s: &Settings) -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(s);
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    ui
}

fn secs(ui: &mut Ui, s: f32) {
    for _ in 0..(s * 60.0) as i32 {
        ui.tick(1.0 / 60.0);
    }
}

fn shot(ui: &mut Ui, name: &str) {
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/{name}.png"));
    }
}

fn files() -> Vec<String> {
    ["C:\\Users\\me\\Documents\\Report 2026.pdf", "C:\\Users\\me\\Pictures\\holiday.jpg", "D:\\work\\build.zip", "C:\\a very long name for a file that goes on and on.docx", "notes.txt"].iter().map(|s| s.to_string()).collect()
}

fn playing(ui: &mut Ui) {
    ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
    secs(ui, 1.5);
}

#[test]
fn files_over_the_island_open_the_shelf_and_a_drop_keeps_them() {
    let mut ui = calm(&Settings::default());
    assert_eq!(ui.mode(), Mode::Idle);
    ui.shelf_drag(true);
    secs(&mut ui, 1.0);
    assert_eq!(ui.mode(), Mode::Open, "the island opens for the files");
    assert!(ui.shelf_showing());
    shot(&mut ui, "shelf_empty_drag");
    assert_eq!(ui.shelf_add(files()), 5);
    ui.shelf_drag(false);
    secs(&mut ui, 1.0);
    // it stays a moment after the drop, to show what happened, then goes
    assert_eq!(ui.mode(), Mode::Open);
    shot(&mut ui, "shelf_five");
    secs(&mut ui, 3.0);
    assert_ne!(ui.mode(), Mode::Open);
    assert_eq!(ui.shelf_items().len(), 5);
    // the same file twice is one
    assert_eq!(ui.shelf_add(vec!["notes.txt".into(), "NOTES.TXT".into()]), 0);
    // only the newest eight stay
    ui.shelf_add((0..12).map(|i| format!("C:\\x\\f{i}.txt")).collect());
    assert_eq!(ui.shelf_items().len(), 8);
    assert_eq!(ui.shelf_items().last().unwrap().name, "f11.txt");
}

#[test]
fn what_is_on_the_shelf_can_be_opened_removed_and_cleared() {
    let mut ui = calm(&Settings::default());
    ui.shelf_add(files());
    ui.shelf_open_now();
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    secs(&mut ui, 1.0);
    assert!(ui.shelf_showing());
    let r = ui.rect_px();
    // the first file: its left top is at (18, 54) inside the island
    let at = |dx: f32, dy: f32| (r.0 + dx, r.1 + dy);
    let (x, y) = at(18.0 + 40.0, 54.0 + 50.0);
    assert_eq!(ui.hit(x, y), Hit::ShelfItem(0));
    let (x, y) = at(18.0 + 88.0 + 40.0, 54.0 + 50.0);
    assert_eq!(ui.hit(x, y), Hit::ShelfItem(1));
    let (x, y) = at(18.0 + 3.0 * 88.0 + 40.0, 54.0 + 50.0);
    assert_eq!(ui.hit(x, y), Hit::ShelfItem(3), "the fourth is the last of the first row");
    let (x, y) = at(18.0 + 40.0, 54.0 + 84.0 + 50.0);
    assert_eq!(ui.hit(x, y), Hit::ShelfItem(4), "the fifth starts the second row");
}

#[test]
fn clicks_and_presses() {
    let mut ui = calm(&Settings::default());
    ui.shelf_add(files());
    ui.shelf_open_now();
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    secs(&mut ui, 1.0);
    let r = ui.rect_px();
    let p = |dx: f32, dy: f32| (r.0 + dx, r.1 + dy);
    // pressing a file: it is what a drag would take out
    let (x, y) = p(18.0 + 40.0, 54.0 + 50.0);
    assert_eq!(ui.mouse_down(x, y), Hit::ShelfItem(0));
    assert_eq!(ui.pressed_shelf_item(), Some(0));
    ui.cancel_press();
    assert_eq!(ui.pressed_shelf_item(), None);
    // a click on the little x takes it off
    let (x, y) = p(18.0 + 80.0 - 10.0, 54.0 + 10.0);
    ui.mouse_down(x, y);
    assert_eq!(ui.mouse_up(x, y), Hit::ShelfRemove(0));
    ui.shelf_remove(0);
    assert_eq!(ui.shelf_items().len(), 4);
    // Clear and Back are in the header
    let w = r.2;
    let (x, y) = p(w - 50.0, 30.0);
    ui.mouse_down(x, y);
    assert_eq!(ui.mouse_up(x, y), Hit::ShelfClear);
    ui.shelf_clear();
    assert!(ui.shelf_items().is_empty());
    // the left dot leads back to the first page
    let (x, y) = (r.0 + r.2 / 2.0 - 7.0, r.1 + r.3 - 9.0);
    assert_eq!(ui.hit(x, y), Hit::Page(0));
    ui.mouse_down(x, y);
    assert_eq!(ui.mouse_up(x, y), Hit::Page(0));
    ui.shelf_back();
    assert!(!ui.shelf_showing());
}

#[test]
fn the_pages_slide_and_two_dots_and_the_wheel_lead_to_the_shelf() {
    let mut ui = calm(&Settings::default());
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    secs(&mut ui, 1.0);
    assert_eq!(ui.mode(), Mode::Open);
    assert!(!ui.shelf_showing(), "hovering opens the home view, as before");
    shot(&mut ui, "page_home");
    let r = ui.rect_px();
    // the right dot goes to the shelf
    let (x, y) = (r.0 + r.2 / 2.0 + 7.0, r.1 + r.3 - 9.0);
    assert_eq!(ui.hit(x, y), Hit::Page(1));
    ui.mouse_down(x, y);
    assert_eq!(ui.mouse_up(x, y), Hit::Page(1));
    ui.shelf_open_now();
    // half way the pages are in the middle of a slide: something of each
    secs(&mut ui, 0.1);
    shot(&mut ui, "page_sliding_a");
    secs(&mut ui, 0.12);
    shot(&mut ui, "page_sliding_b");
    secs(&mut ui, 1.0);
    assert!(ui.shelf_showing());
    shot(&mut ui, "page_shelf");
    // the wheel turns the page back and forth
    ui.wheel(1.0);
    secs(&mut ui, 1.0);
    assert!(!ui.shelf_showing());
    ui.wheel(-1.0);
    secs(&mut ui, 1.0);
    assert!(ui.shelf_showing());
    // with music playing it is the same
    let mut ui = calm(&Settings::default());
    playing(&mut ui);
    ui.shelf_add(files());
    secs(&mut ui, 4.0);
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    secs(&mut ui, 1.2);
    assert_eq!(ui.mode(), Mode::Open);
    shot(&mut ui, "page_player");
    let r = ui.rect_px();
    assert_eq!(ui.hit(r.0 + r.2 / 2.0 + 7.0, r.1 + r.3 - 9.0), Hit::Page(1));
    ui.wheel(-1.0);
    secs(&mut ui, 0.12);
    shot(&mut ui, "page_player_sliding");
    secs(&mut ui, 1.0);
    assert!(ui.shelf_showing());
    shot(&mut ui, "shelf_over_music");
    // what is kept comes back
    let text = ui.take_shelf().expect("it changed");
    assert_eq!(text.lines().count(), 5);
    assert!(ui.take_shelf().is_none());
    let mut other = calm(&Settings::default());
    other.set_shelf(&text);
    assert_eq!(other.shelf_items().len(), 5);
    assert!(other.take_shelf().is_none(), "what is put back is not a change");
    assert_eq!(other.shelf_items()[0].ext, "pdf");
}

#[test]
fn it_can_be_switched_off() {
    let mut s = Settings::default();
    s.shelf = false;
    let mut ui = calm(&s);
    ui.shelf_drag(true);
    secs(&mut ui, 1.0);
    assert_ne!(ui.mode(), Mode::Open);
    assert_eq!(ui.shelf_add(files()), 0);
}

#[test]
fn the_dots_are_there_before_anything_is_on_the_shelf() {
    let mut ui = calm(&Settings::default());
    playing(&mut ui);
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    secs(&mut ui, 1.2);
    assert_eq!(ui.mode(), Mode::Open);
    let r = ui.rect_px();
    let right = (r.0 + r.2 / 2.0 + 7.0, r.1 + r.3 - 9.0);
    assert_eq!(ui.hit(right.0, right.1), Hit::Page(1));
    ui.mouse_down(right.0, right.1);
    assert_eq!(ui.mouse_up(right.0, right.1), Hit::Page(1));
    ui.shelf_open_now();
    secs(&mut ui, 1.0);
    assert!(ui.shelf_showing());
    shot(&mut ui, "shelf_empty_open");
    // switched off: no dots, no wheel
    let mut s = Settings::default();
    s.shelf = false;
    let mut off = calm(&s);
    playing(&mut off);
    off.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    secs(&mut off, 1.2);
    let r = off.rect_px();
    assert_ne!(off.hit(r.0 + r.2 / 2.0 + 7.0, r.1 + r.3 - 9.0), Hit::Page(1));
    off.wheel(-1.0);
    secs(&mut off, 1.0);
    assert!(!off.shelf_showing());
}

#[test]
fn an_image_on_the_shelf_gets_its_own_small_picture() {
    use island::ui::ArtData;
    let mut ui = calm(&Settings::default());
    ui.shelf_add(vec!["C:\\p\\holiday.JPG".into(), "C:\\p\\notes.txt".into(), "C:\\p\\logo.png".into()]);
    let want = ui.take_thumb_requests();
    assert_eq!(want, vec!["C:\\p\\holiday.JPG".to_string(), "C:\\p\\logo.png".to_string()], "only the images ask");
    assert!(ui.take_thumb_requests().is_empty());
    ui.shelf_open_now();
    secs(&mut ui, 1.5);
    let before = ui.render().clone();
    // a picture of 40 x 30 (not square) with a gradient
    let (w, h) = (40u32, 30u32);
    let mut rgba = Vec::new();
    for y in 0..h {
        for x in 0..w {
            rgba.extend_from_slice(&[(x * 6) as u8, (y * 8) as u8, 200, 255]);
        }
    }
    ui.set_shelf_thumb("C:\\p\\holiday.JPG", ArtData { w, h, rgba });
    // (a picture for a file that is not on the shelf is ignored)
    ui.set_shelf_thumb("C:\\elsewhere.png", ArtData { w: 2, h: 2, rgba: vec![255; 16] });
    secs(&mut ui, 0.2);
    let after = ui.render().clone();
    shot(&mut ui, "shelf_thumb");
    assert_ne!(before.data(), after.data());
    // taken off the shelf, the picture is forgotten, and a new one is asked for when it comes back
    ui.shelf_remove(0);
    ui.shelf_add(vec!["C:\\p\\holiday.JPG".into()]);
    assert_eq!(ui.take_thumb_requests(), vec!["C:\\p\\holiday.JPG".to_string()]);
}

#[test]
fn pressing_the_shelf_button_keeps_the_island_under_the_mouse() {
    use island::ui::{MediaInfo, Mode, Hit};
    {
        let mut ui = Ui::new(1.0);
        ui.set_settings(&Settings::default());
        ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
        secs(&mut ui, 1.5);
        ui.set_cursor(Some((235.0, 28.0)));
        secs(&mut ui, 1.5);
        assert_eq!(ui.mode(), Mode::Open);
        let (x, y, w, h) = ui.rect_px();
        // the round arrow at the right of the two dots
        let (bx, by) = (x + w / 2.0 + 31.0, y + h - 12.0);
        shot(&mut ui, "page_button_main");
        assert_eq!(ui.hit(bx, by), Hit::PageNext);
        ui.set_cursor(Some((bx, by)));
        ui.mouse_down(bx, by);
        assert_eq!(ui.mouse_up(bx, by), Hit::PageNext);
        ui.shelf_open_now();
        // the mouse stays where it was pressed, as it does for a user
        for _ in 0..180 {
            ui.set_cursor(Some((bx, by)));
            ui.tick(1.0 / 60.0);
        }
        assert_eq!(ui.mode(), Mode::Open, "still open");
        assert!(ui.shelf_showing(), "and on the shelf");
        let (x2, y2, w2, h2) = ui.rect_px();
        assert!(bx > x2 && bx < x2 + w2 && by > y2 && by < y2 + h2, "the mouse is still on the island: {bx},{by} in {x2},{y2},{w2},{h2}");
        assert!(h2 >= h - 0.5 && w2 >= w - 0.5, "it did not shrink: {w}x{h} -> {w2}x{h2}");
        shot(&mut ui, "page_button_shelf");
        // the arrow at the left leads back
        let (lx, ly) = (x2 + w2 / 2.0 - 31.0, y2 + h2 - 12.0);
        assert_eq!(ui.hit(lx, ly), Hit::PagePrev);
        ui.set_cursor(Some((lx, ly)));
        ui.mouse_down(lx, ly);
        assert_eq!(ui.mouse_up(lx, ly), Hit::PagePrev);
        ui.shelf_back();
        for _ in 0..120 {
            ui.set_cursor(Some((lx, ly)));
            ui.tick(1.0 / 60.0);
        }
        assert_eq!(ui.mode(), Mode::Open);
        assert!(!ui.shelf_showing());
    }
}

#[test]
fn on_a_tall_island_the_files_and_the_empty_text_stand_in_the_middle() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
    secs(&mut ui, 1.5);
    ui.set_cursor(Some((235.0, 28.0)));
    secs(&mut ui, 1.5);
    ui.shelf_add(vec!["C:\\a\\Report.pdf".into()]);
    ui.shelf_open_now();
    secs(&mut ui, 1.5);
    let (x, y, w, h) = ui.rect_px();
    // the first file: scan down the column of its first cell to see where it starts and ends
    let col = x + 18.0 + 40.0;
    let mut top = None;
    let mut bottom = 0.0;
    let mut yy = y + 40.0;
    while yy < y + h {
        if matches!(ui.hit(col, yy), Hit::ShelfItem(0) | Hit::ShelfRemove(0)) {
            top.get_or_insert(yy);
            bottom = yy;
        }
        yy += 1.0;
    }
    let (top, bottom) = (top.expect("the file can be hit") - y, bottom - y);
    // (header 46 at the top, the pager about 26 at the bottom: the file stands in between, not stuck under the header)
    let room_top = top - 46.0;
    let room_bottom = (h - 26.0) - bottom;
    assert!((room_top - room_bottom).abs() < 6.0, "centred: {room_top} above, {room_bottom} below (island {w} x {h})");
    shot(&mut ui, "shelf_centred");
}

#[test]
fn the_shelf_comes_in_with_a_little_animation() {
    let mut ui = calm(&Settings::default());
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    secs(&mut ui, 1.5);
    ui.shelf_add(vec!["C:\\a\\Report.pdf".into(), "C:\\a\\notes.txt".into()]);
    ui.shelf_open_now();
    secs(&mut ui, 0.2);
    let early = ui.render().clone();
    assert_ne!(ui.need(), island::ui::Need::Rest, "it is moving, so the window keeps drawing");
    secs(&mut ui, 1.5);
    let late = ui.render().clone();
    assert_ne!(early.data(), late.data(), "the files are still on their way at 0.2 s");
}

#[test]
fn the_shelf_dot_is_orange_while_there_are_files() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    let orange = |ui: &mut Ui| -> usize {
        let r = ui.rect_px();
        let px = ui.render().clone();
        let (w, y0, y1) = (px.width() as usize, (r.1 + r.3 - 26.0) as usize, (r.1 + r.3 - 6.0) as usize);
        let d = &px.data()[y0 * w * 4..y1 * w * 4];
        d.chunks(4).filter(|p| p[3] > 200 && p[0] > 70 && p[0] > p[2] + 40 && p[0] > p[1] + 15).count()
    };
    let before = orange(&mut ui);
    ui.shelf_add(vec!["/tmp/a.txt".to_string()]);
    for _ in 0..30 {
        ui.tick(1.0 / 60.0);
    }
    // (the island may have gone to the shelf: go back to the player's page)
    ui.go_page(0);
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/shelf_dot.png"));
    }
    let after = orange(&mut ui);
    assert!(after > before + 5, "an orange dot appeared ({before} -> {after})");
}
