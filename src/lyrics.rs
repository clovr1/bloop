//! Lyrics: parsing LRC (time-stamped) text and choosing the best match from LRCLIB's answer. No network and no Windows in here.

use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// seconds from the start of the song (0 for plain, unsynced lyrics)
    pub t: f32,
    pub text: String,
}

impl Line {
    pub fn plain(t: f32, text: String) -> Line {
        Line { t, text }
    }
}

#[derive(Clone, Debug)]
pub struct Found {
    pub synced: bool,
    pub lines: Vec<Line>,
}

/// "[01:23.45] some text" -> (83.45, "some text"); a line may carry several time stamps.
pub fn parse_lrc(text: &str) -> Vec<Line> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let mut rest = raw.trim_start();
        let mut stamps = Vec::new();
        while let Some(stripped) = rest.strip_prefix('[') {
            let Some(end) = stripped.find(']') else { break };
            let tag = &stripped[..end];
            match parse_stamp(tag) {
                Some(t) => stamps.push(t),
                None => break, // [ar:..] [ti:..] and other tags carry no time stamp
            }
            rest = stripped[end + 1..].trim_start();
        }
        if stamps.is_empty() {
            continue;
        }
        let txt = strip_word_times(rest);
        for t in stamps {
            out.push(Line { t, text: txt.clone() });
        }
    }
    out.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    out.truncate(600);
    out
}

/// The text of a line without the times of its words ("enhanced" LRC): "<00:12.00>Hel<00:12.30>lo <00:12.80>world<00:13.40>" -> "Hello world".
fn strip_word_times(rest: &str) -> String {
    let mut text = String::new();
    let mut r = rest;
    while let Some(i) = r.find('<') {
        let Some(j) = r[i..].find('>') else { break };
        if parse_stamp(&r[i + 1..i + j]).is_none() {
            // not a time: part of the words
            text.push_str(&r[..i + 1]);
            r = &r[i + 1..];
            continue;
        }
        text.push_str(&r[..i]);
        r = &r[i + j + 1..];
    }
    text.push_str(r);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_stamp(tag: &str) -> Option<f32> {
    let (m, rest) = tag.split_once(':')?;
    let m: f32 = m.trim().parse().ok()?;
    if !tag.chars().next()?.is_ascii_digit() {
        return None;
    }
    let (s, frac) = match rest.split_once(|c| c == '.' || c == ':') {
        Some((s, f)) => (s, Some(f)),
        None => (rest, None),
    };
    let s: f32 = s.trim().parse().ok()?;
    let f: f32 = frac.map(|f| format!("0.{}", f.trim()).parse().unwrap_or(0.0)).unwrap_or(0.0);
    Some(m * 60.0 + s + f)
}

pub fn parse_plain(text: &str) -> Vec<Line> {
    text.lines().map(|l| Line::plain(0.0, l.trim().to_string())).take(600).collect()
}

/// "Song (feat. X) - Remastered 2011" -> "Song"
pub fn clean_title(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in s.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    if let Some(i) = out.find(" - ") {
        out.truncate(i);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "A, B & C" -> "A"
pub fn first_artist(s: &str) -> String {
    let lower = s.to_lowercase();
    let mut cut = s.len();
    for sep in [",", "&", ";", " feat. ", " feat ", " ft. ", " ft ", " x "] {
        if let Some(i) = lower.find(sep) {
            cut = cut.min(i);
        }
    }
    s[..cut].trim().to_string()
}

/// Pick the best LRCLIB result: synced lyrics first (else plain), the one whose length is closest to the song's.
pub fn pick_best(list: &Value, duration: f64) -> Option<Found> {
    let all = list.as_array()?;
    // Many uploads at LRCLIB are one and the same timed text with another length written on it. Timing that runs on past the end of the
    // song that plays is for a longer recording (the album version of a song that streams as its radio edit ...): it would be late all song.
    let fitting: Vec<Value> = all
        .iter()
        .map(|x| {
            let mut x = x.clone();
            let too_long = duration > 0.0
                && x.get("syncedLyrics").and_then(|v| v.as_str()).and_then(|s| parse_lrc(s).last().map(|l| l.t as f64)).map(|last| last > duration + 3.0).unwrap_or(false);
            if too_long {
                if let Some(o) = x.as_object_mut() {
                    o.remove("syncedLyrics");
                }
            }
            x
        })
        .collect();
    let arr = &fitting;
    let field = |x: &Value, k: &str| x.get(k).and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let rank = |key: &str| -> Option<String> {
        let mut c: Vec<&Value> = arr.iter().filter(|x| field(x, key).is_some()).collect();
        if c.is_empty() {
            return None;
        }
        if duration > 0.0 {
            let diff = |x: &Value| (x.get("duration").and_then(|v| v.as_f64()).unwrap_or(0.0) - duration).abs();
            c.sort_by(|a, b| diff(a).partial_cmp(&diff(b)).unwrap_or(std::cmp::Ordering::Equal));
            if key == "syncedLyrics" {
                // Many people upload timed lyrics for the same song, and the ones for a recording of the same length can still differ by a few
                // tenths of a second per line. Of those about as close as the best one, the one in the form the music apps themselves show is
                // taken: with the backing vocals in brackets, "(yeah)", and with the most words in all.
                let best = diff(c[0]);
                let close = c.iter().take_while(|x| diff(x) <= best + 1.5).count();
                let score = |x: &Value| -> (usize, usize) {
                    let s = field(x, key).unwrap_or_default();
                    let brackets = s.lines().filter(|l| l.contains('(') && l.contains(')')).count();
                    (brackets, s.len())
                };
                c[..close].sort_by(|a, b| {
                    let (sa, sb) = (score(a), score(b));
                    sb.0.cmp(&sa.0).then(sb.1.cmp(&sa.1)).then(diff(a).partial_cmp(&diff(b)).unwrap_or(std::cmp::Ordering::Equal))
                });
            }
        }
        field(c[0], key)
    };
    // timed lyrics only count when they are for a recording of about this length: another version (a live one, a remix) has other timing
    let off = |key: &str| -> f64 {
        let mut best = f64::MAX;
        for x in arr {
            if field(x, key).is_some() {
                let d = (x.get("duration").and_then(|v| v.as_f64()).unwrap_or(0.0) - duration).abs();
                best = best.min(d);
            }
        }
        best
    };
    let synced_ok = duration <= 0.0 || off("syncedLyrics") <= 4.0 || rank("plainLyrics").is_none();
    if synced_ok {
        if let Some(s) = rank("syncedLyrics") {
            let lines = parse_lrc(&s);
            if !lines.is_empty() {
                return Some(Found { synced: true, lines });
            }
        }
    }
    if let Some(p) = rank("plainLyrics") {
        let lines = parse_plain(&p);
        if !lines.is_empty() {
            return Some(Found { synced: false, lines });
        }
    }
    None
}

/// What tells two versions apart: how many lines, the first words, and when the last one comes.
fn signature(f: &Found) -> (bool, usize, String, i32) {
    (f.synced, f.lines.len(), f.lines.first().map(|l| l.text.clone()).unwrap_or_default(), f.lines.last().map(|l| l.t as i32).unwrap_or(0))
}

/// The best version first (see `pick_best`), then the other versions that could be this song, closest in length first (timed ones before plain ones),
/// each different from the others. For the button that tries the next version when the words do not fit the singing. At most `MAX_VERSIONS`.
pub const MAX_VERSIONS: usize = 8;

pub fn versions(list: &Value, duration: f64) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    let Some(best) = pick_best(list, duration) else { return out };
    out.push(best);
    let Some(all) = list.as_array() else { return out };
    let text = |x: &Value, k: &str| x.get(k).and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let diff = |x: &Value| if duration > 0.0 { (x.get("duration").and_then(|v| v.as_f64()).unwrap_or(0.0) - duration).abs() } else { 0.0 };
    let mut rows: Vec<(bool, f64, Found)> = Vec::new();
    for x in all {
        // timing for a recording of another length (or one that runs past the end of this song) is not offered: it would be wrong all song
        let timed = text(x, "syncedLyrics").map(|s| parse_lrc(&s)).filter(|l| !l.is_empty()).filter(|l| duration <= 0.0 || (diff(x) <= 4.0 && l.last().map(|e| e.t as f64 <= duration + 3.0).unwrap_or(true)));
        if let Some(lines) = timed {
            rows.push((false, diff(x), Found { synced: true, lines }));
        } else if let Some(lines) = text(x, "plainLyrics").map(|s| parse_plain(&s)).filter(|l| !l.is_empty()) {
            rows.push((true, diff(x), Found { synced: false, lines }));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)));
    for (_, _, f) in rows {
        if out.len() >= MAX_VERSIONS {
            break;
        }
        if !out.iter().any(|o| signature(o) == signature(&f)) {
            out.push(f);
        }
    }
    out
}

pub fn url_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{:02X}", b));
        }
    }
    o
}

/// One search at LRCLIB. A `loose` one (by title alone) can return other people's songs of the same name: its answer is checked with `plausible`.
#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub path: String,
    pub loose: bool,
}

/// Words that videos and stores add to a title and that no lyrics site has.
const NOISE: [&str; 12] = ["official", "video", "music video", "lyrics", "lyric video", "audio", "hd", "4k", "visualizer", "remastered", "remaster", "mv"];

/// "Song feat. X", "Song ft. X" -> "Song"; "Song | Official Video" -> "Song"; trailing noise words are dropped.
fn strip_extras(title: &str) -> String {
    let mut t = title.to_string();
    let lower = t.to_lowercase();
    for sep in [" feat. ", " feat ", " ft. ", " ft ", " featuring ", " | ", " // ", " · "] {
        if let Some(i) = lower.find(sep) {
            t.truncate(i);
            break;
        }
    }
    loop {
        let lower = t.to_lowercase();
        let Some(w) = NOISE.iter().find(|w| lower.trim_end().ends_with(*w) && lower.trim_end().len() > w.len() && lower.trim_end()[..lower.trim_end().len() - w.len()].ends_with(' ')) else { break };
        let keep = lower.trim_end().len() - w.len();
        t.truncate(keep);
        t = t.trim_end().to_string();
    }
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "Artist - Topic", "ArtistVEVO", "Artist Official" -> "Artist" (what YouTube-like players call the channel).
fn clean_artist(a: &str) -> String {
    let mut t = a.trim().to_string();
    for suf in [" - Topic", " – Topic", " - topic", "VEVO", "Vevo", " Official", " official", " Music", " Records"] {
        if let Some(x) = t.strip_suffix(suf) {
            if !x.trim().is_empty() {
                t = x.trim().to_string();
            }
        }
    }
    t
}

/// The (title, artist) pairs worth searching for, best first: what the player says; the same cleaned up; and, when the title is "Artist - Song"
/// (a video's title, the player's artist being the channel), the pair read out of the title.
pub fn variants(title: &str, artist: &str) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = Vec::new();
    let mut add = |t: String, a: String| {
        let t = t.trim().to_string();
        if !t.is_empty() && !v.iter().any(|(x, y)| x.eq_ignore_ascii_case(&t) && y.eq_ignore_ascii_case(&a)) {
            v.push((t, a.trim().to_string()));
        }
    };
    let art = clean_artist(&first_artist(artist));
    add(title.to_string(), artist.to_string());
    let ct = clean_title(title);
    add(if ct.is_empty() { title.to_string() } else { ct.clone() }, art.clone());
    add(strip_extras(&clean_title(title)), art.clone());
    add(strip_extras(title), art.clone());
    // "Artist - Song (Official Video)" in the title
    if let Some((l, r)) = title.split_once(" - ") {
        let (l, r) = (clean_title(l), strip_extras(&clean_title(r)));
        if !l.is_empty() && !r.is_empty() {
            add(r.clone(), first_artist(&l));
            add(r, art.clone());
        }
    }
    v
}

/// The searches to try, in order: every variant of the title and artist by name, then the same as free text, then the title alone (loose).
pub fn search_paths(title: &str, artist: &str) -> Vec<Search> {
    let vs = variants(title, artist);
    let mut out: Vec<Search> = Vec::new();
    for (t, a) in &vs {
        out.push(Search { path: format!("/api/search?track_name={}&artist_name={}", url_encode(t), url_encode(a)), loose: false });
    }
    for (t, a) in vs.iter().take(3) {
        out.push(Search { path: format!("/api/search?q={}", url_encode(format!("{t} {a}").trim())), loose: false });
    }
    if let Some((t, _)) = vs.get(1).or(vs.first()) {
        out.push(Search { path: format!("/api/search?track_name={}", url_encode(t)), loose: true });
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|s| seen.insert(s.path.clone()));
    out
}

fn fold(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect()
}

/// Keep only the answers that can be this song: the artist (or the title) of the answer shares something with what the player says.
pub fn plausible(list: &Value, title: &str, artist: &str) -> Value {
    let Some(arr) = list.as_array() else { return Value::Array(Vec::new()) };
    let words: Vec<String> = std::iter::once(first_artist(artist)).chain(artist.split(|c: char| !c.is_alphanumeric()).map(str::to_string)).map(|w| fold(&w)).filter(|w| w.len() >= 3 && !["the", "and", "feat", "with", "official", "music", "records", "topic"].contains(&w.as_str())).collect();
    let ft = fold(&clean_title(title));
    let keep = |x: &Value| {
        let a = fold(x.get("artistName").and_then(|v| v.as_str()).unwrap_or(""));
        let t = fold(x.get("trackName").and_then(|v| v.as_str()).unwrap_or(""));
        let same_artist = !a.is_empty() && words.iter().any(|w| a.contains(w.as_str()) || w.contains(a.as_str()));
        // the player's title may hold the artist too ("Artist - Song")
        let in_title = !a.is_empty() && a.len() >= 3 && fold(title).contains(&a);
        same_artist || (in_title && !ft.is_empty() && (t.is_empty() || fold(title).contains(&t) || t.contains(&ft)))
    };
    Value::Array(arr.iter().filter(|x| keep(x)).cloned().collect())
}

/// Index of the line being sung at `pos` seconds (-1 before the first line).
pub fn index_at(lines: &[Line], pos: f32) -> i32 {
    let mut i = -1;
    for (k, l) in lines.iter().enumerate() {
        if l.t <= pos { i = k as i32 } else { break }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn timing_that_runs_past_the_end_of_the_song_is_not_used() {
        let long = "[00:00.00] a\n[00:20.00] b\n[01:40.00] c\n[04:57.00] d\n";
        let ok = "[00:00.00] a\n[00:20.00] b\n[01:40.00] c\n[03:30.00] d\n";
        // the one with the right length written on it has the timing of a 5-minute version; the other one fits a 3:44 song
        let list = json!([
            {"duration": 224.0, "syncedLyrics": long, "plainLyrics": "a\nb\nc\nd"},
            {"duration": 226.0, "syncedLyrics": ok, "plainLyrics": "a\nb\nc\nd"}
        ]);
        let f = pick_best(&list, 224.0).unwrap();
        assert!(f.synced);
        assert!((f.lines.last().unwrap().t - 210.0).abs() < 0.01);
        // when only the too-long one exists, the words are shown without a clock rather than late
        let f = pick_best(&json!([{"duration": 224.0, "syncedLyrics": long, "plainLyrics": "a\nb\nc\nd"}]), 224.0).unwrap();
        assert!(!f.synced);
        // unknown length: nothing to compare with
        assert!(pick_best(&json!([{"duration": 224.0, "syncedLyrics": long}]), 0.0).unwrap().synced);
    }

    #[test]
    fn versions_are_the_best_first_then_the_others_without_copies_or_wrong_timing() {
        let a = "[00:00.00] a\n[00:20.00] b\n[03:30.00] c\n";
        let b = "[00:01.00] a (yeah)\n[00:21.00] b\n[03:31.00] c\n";
        let long = "[00:00.00] a\n[00:20.00] b\n[05:30.00] c\n";
        let list = json!([
            {"duration": 224.0, "syncedLyrics": a, "plainLyrics": "a\nb\nc"},
            {"duration": 224.0, "syncedLyrics": a, "plainLyrics": "a\nb\nc"},
            {"duration": 225.0, "syncedLyrics": b},
            {"duration": 224.0, "syncedLyrics": long},
            {"duration": 300.0, "syncedLyrics": b},
            {"duration": 224.0, "plainLyrics": "x\ny\nz"}
        ]);
        let v = versions(&list, 224.0);
        // the best one is what `pick_best` says; the copy of it, the one for a longer song and the one that runs on past the end are not there again
        assert_eq!(v[0].lines[0].text, pick_best(&list, 224.0).unwrap().lines[0].text);
        assert_eq!(v.iter().filter(|f| f.synced).count(), 2, "two different timed versions");
        assert!(v.iter().any(|f| !f.synced && f.lines[0].text == "x"), "and the plain one");
        assert_eq!(v.len(), 3, "{:?}", v.iter().map(|f| (f.synced, f.lines.len())).collect::<Vec<_>>());
        assert!(versions(&json!([]), 224.0).is_empty());
    }

    #[test]
    fn lrc_basic_and_multi_stamps() {
        let l = parse_lrc("[ar:Someone]\n[00:12.50] first\n[01:05.00][02:10.25]  again \n[bad] x\n");
        assert_eq!(l.len(), 3);
        assert!((l[0].t - 12.5).abs() < 1e-3 && l[0].text == "first");
        assert!((l[1].t - 65.0).abs() < 1e-3 && l[1].text == "again");
        assert!((l[2].t - 130.25).abs() < 1e-3);
    }
    #[test]
    fn enhanced_lrc_loses_the_times_of_its_words() {
        let l = parse_lrc("[00:10.00] <00:10.00>Hel<00:10.50>lo <00:11.00>world<00:12.00>\n[00:12.00] plain <3 line");
        assert_eq!(l[0].text, "Hello world");
        assert_eq!(l[1].text, "plain <3 line");
    }

    #[test]
    fn titles_and_artists() {
        assert_eq!(clean_title("Song (feat. X) - Remastered 2011"), "Song");
        assert_eq!(clean_title("Love Story [Live]"), "Love Story");
        assert_eq!(first_artist("Marshmello, Khalid"), "Marshmello");
        assert_eq!(first_artist("A & B"), "A");
        assert_eq!(first_artist("Solo Artist"), "Solo Artist");
        assert_eq!(first_artist("Drake feat. Rihanna"), "Drake");
    }
    #[test]
    fn the_variants_cover_what_players_make_of_a_title() {
        let v = variants("Blinding Lights (Official Video)", "The Weeknd - Topic");
        assert!(v.contains(&("Blinding Lights".to_string(), "The Weeknd".to_string())), "{v:?}");
        let v = variants("Drake - Hotline Bling (Official Music Video)", "DrakeVEVO");
        assert!(v.contains(&("Hotline Bling".to_string(), "Drake".to_string())), "{v:?}");
        let v = variants("Levitating feat. DaBaby", "Dua Lipa");
        assert!(v.contains(&("Levitating".to_string(), "Dua Lipa".to_string())), "{v:?}");
        let v = variants("Song Title Lyrics", "Someone");
        assert!(v.contains(&("Song Title".to_string(), "Someone".to_string())), "{v:?}");
        assert_eq!(strip_extras("Hello World"), "Hello World");
        assert_eq!(strip_extras("Lyrics"), "Lyrics", "a title that is only a noise word stays");
        // no duplicates, and the first one is exactly what the player said
        let s = search_paths("Plain", "Artist");
        assert!(s[0].path.contains("track_name=Plain&artist_name=Artist") && !s[0].loose);
        let mut paths: Vec<_> = s.iter().map(|x| x.path.clone()).collect();
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), s.len());
        assert!(s.last().unwrap().loose, "the title-only search comes last");
    }

    #[test]
    fn a_title_only_search_keeps_only_the_songs_that_can_be_this_one() {
        let list = json!([
            {"trackName": "Hello", "artistName": "Adele", "duration": 295.0},
            {"trackName": "Hello", "artistName": "Lionel Richie", "duration": 250.0},
            {"trackName": "Hello", "artistName": "Some Cover Band", "duration": 280.0},
        ]);
        let k = plausible(&list, "Hello", "Adele");
        assert_eq!(k.as_array().unwrap().len(), 1);
        // an artist written another way still matches
        assert_eq!(plausible(&list, "Hello", "Lionel Richie & Friends").as_array().unwrap().len(), 1);
        // the artist is in the title (a video)
        assert_eq!(plausible(&list, "Adele - Hello", "Xyz Channel").as_array().unwrap().len(), 1);
        assert!(plausible(&list, "Hello", "Nobody").as_array().unwrap().is_empty());
    }

    #[test]
    fn picks_synced_closest_duration() {
        let v = json!([
            {"duration": 200.0, "syncedLyrics": "", "plainLyrics": "plain far"},
            {"duration": 181.0, "syncedLyrics": "[00:01.00] near", "plainLyrics": "x"},
            {"duration": 240.0, "syncedLyrics": "[00:01.00] far", "plainLyrics": "x"},
        ]);
        let f = pick_best(&v, 180.0).unwrap();
        assert!(f.synced && f.lines[0].text == "near");
        let p = pick_best(&json!([{"duration": 10, "plainLyrics": "a\nb"}]), 0.0).unwrap();
        assert!(!p.synced && p.lines.len() == 2);
        assert!(pick_best(&json!([]), 100.0).is_none());
    }
    #[test]
    fn among_equally_close_versions_the_one_with_backing_vocals_is_taken() {
        let v = json!([
            {"duration": 129.0, "syncedLyrics": "[01:26.59] If you know me, then I'm gonna go the cheaper way"},
            {"duration": 128.5, "syncedLyrics": "[01:26.87] If you know me, then I'm gonna go the cheaper way (go the cheaper way)"},
            {"duration": 60.0, "syncedLyrics": "[00:10.00] some other cut (yeah)"},
        ]);
        let f = pick_best(&v, 129.0).unwrap();
        assert!(f.lines[0].text.contains("(go the cheaper way)"), "{:?}", f.lines[0]);
        // a version of another length is never taken just for its brackets
        let g = pick_best(&v, 60.0).unwrap();
        assert!(g.lines[0].text.contains("other cut"));
    }

    #[test]
    fn current_line() {
        let l = parse_lrc("[00:05.00] a\n[00:10.00] b");
        assert_eq!(index_at(&l, 1.0), -1);
        assert_eq!(index_at(&l, 5.0), 0);
        assert_eq!(index_at(&l, 12.0), 1);
    }
    #[test]
    fn encoding() {
        assert_eq!(url_encode("a b&é"), "a%20b%26%C3%A9");
    }

    #[test]
    fn timed_lyrics_of_another_version_are_not_trusted() {
        let list: Value = serde_json::json!([
            {"duration": 260.0, "syncedLyrics": "[00:10.00]hello\n[00:20.00]world", "plainLyrics": "hello\nworld"},
        ]);
        // the song here is 200 s long: the timed lyrics are for a 260 s recording, so only the plain words are used
        let f = pick_best(&list, 200.0).unwrap();
        assert!(!f.synced);
        // about the same length: timed lyrics
        let f = pick_best(&list, 261.5).unwrap();
        assert!(f.synced);
        // timed lyrics are all there is: used anyway
        let only: Value = serde_json::json!([{"duration": 260.0, "syncedLyrics": "[00:10.00]hello"}]);
        assert!(pick_best(&only, 200.0).unwrap().synced);
    }
}
