//! Lyrics: parsing LRC (time-stamped) text and choosing the best match from LRCLIB's answer. No network and no Windows in here.

use serde_json::Value;

/// One word of a line with the time it is sung, when the source knows it (seconds from the start of the song).
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub t0: f32,
    pub t1: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// seconds from the start of the song (0 for plain, unsynced lyrics)
    pub t: f32,
    pub text: String,
    /// when each word of `text` (as split at spaces) is sung; empty when the source only has the line
    pub words: Vec<Word>,
}

impl Line {
    pub fn plain(t: f32, text: String) -> Line {
        Line { t, text, words: Vec::new() }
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
            out.push(Line { t, text: txt.clone(), words: Vec::new() });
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
    let arr = list.as_array()?;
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
/// Lyrics with the time of every word, in the form the LastWave service answers
/// (`{"durationMs":..,"syncType":"word","lines":[{"start":ms,"end":ms,"text":..,"isBg":false,"words":[{"text":..,"start":ms,"end":ms}]}]}`).
/// None when it is not word-synced, or is for a recording of another length than the one that plays (`duration`, seconds; 0 = unknown).
pub fn parse_wordsync(json: &Value, title: &str, artist: &str, duration: f64) -> Option<Found> {
    if json.get("syncType").and_then(|v| v.as_str()) != Some("word") {
        return None;
    }
    if duration > 0.0 {
        let ms = json.get("durationMs").and_then(|v| v.as_f64())?;
        if (ms / 1000.0 - duration).abs() > 4.0 {
            return None;
        }
    }
    let mut lines: Vec<Line> = Vec::new();
    for l in json.get("lines")?.as_array()? {
        // (the backing vocals are sung at the same time as the lead: they would only get in the way)
        if l.get("isBg").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        let text = l.get("text").and_then(|v| v.as_str()).unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            continue;
        }
        let start = l.get("start").and_then(|v| v.as_f64())? as f32 / 1000.0;
        let mut words = Vec::new();
        for w in l.get("words").and_then(|v| v.as_array()).map(|a| a.as_slice()).unwrap_or(&[]) {
            let (Some(a), Some(b)) = (w.get("start").and_then(|v| v.as_f64()), w.get("end").and_then(|v| v.as_f64())) else { continue };
            if w.get("text").and_then(|v| v.as_str()).map(|t| t.trim().is_empty()).unwrap_or(true) {
                continue;
            }
            words.push(Word { t0: a as f32 / 1000.0, t1: b as f32 / 1000.0 });
        }
        // (the words only count when there is one for each word of the text)
        if words.len() != text.split_whitespace().count() {
            words.clear();
        }
        lines.push(Line { t: start, text, words });
    }
    // the first lines of such lyrics are often the title and the credits ("Halo - Beyonce", "A/B/C"): not sung
    let mut k = 0;
    while k < lines.len().min(4) {
        if is_credit(&lines[k].text, title, artist) {
            lines.remove(k);
        } else {
            k += 1;
        }
    }
    if lines.len() < 4 || lines.iter().filter(|l| !l.words.is_empty()).count() * 2 < lines.len() {
        return None;
    }
    lines.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    lines.truncate(600);
    Some(Found { synced: true, lines })
}

/// A line that names the song or the people who made it, not a line that is sung.
fn is_credit(text: &str, title: &str, artist: &str) -> bool {
    let lower = text.to_lowercase();
    const MARKS: [&str; 14] = ["作词", "作曲", "编曲", "制作", "written by", "composed by", "produced by", "lyrics by", "music by", "arranged by", "songwriters", "℗", "©", "lyricist"];
    if MARKS.iter().any(|m| lower.contains(m)) || text.matches('/').count() >= 2 {
        return true;
    }
    let first = |s: &str| s.split_whitespace().next().unwrap_or("").trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    let (t, a) = (title.trim().to_lowercase(), first(artist));
    !t.is_empty() && !a.is_empty() && lower.contains(" - ") && lower.contains(&t) && lower.contains(&a)
}

/// When each word of a line is sung, as (start, end) seconds from the start of the song. The lyrics from LRCLIB only say when a line starts, so
/// the words are spread over the time the line is sung: longer words take longer, a comma or a full stop leaves a small pause. A line is not
/// sung through the whole gap to the next one (there may be an instrumental), but for about as long as its letters need.
pub fn word_spans(text: &str, t0: f32, next: Option<f32>) -> Vec<(f32, f32)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let chars: usize = words.iter().map(|w| w.chars().count()).sum();
    let need = chars as f32 * 0.13 + 0.7;
    let total = match next {
        Some(n) if n > t0 => ((n - t0) * 0.92).min(need).max(0.4),
        _ => need,
    };
    let weight = |w: &str| {
        let pause = if w.ends_with(['.', '!', '?']) { 4.0 } else if w.ends_with([',', ';', ':', '-', '\u{2014}']) { 2.0 } else { 0.0 };
        (w.chars().count() as f32 + 1.0, pause)
    };
    // (the pauses count as time between words, the letters as the time of the words)
    let sum: f32 = words.iter().map(|w| { let (c, p) = weight(w); c + p }).sum();
    let mut t = t0;
    let mut out = Vec::new();
    for w in &words {
        let (c, p) = weight(w);
        let d = total * c / sum;
        out.push((t, t + d));
        t += d + total * p / sum;
    }
    out
}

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
    fn word_synced_lyrics_are_read_and_the_credits_dropped() {
        let j = json!({"id":1,"title":"Halo","artist":"Beyonc\u{e9}","durationMs":224000,"syncType":"word","source":"lastwave","lines":[
            {"start":0,"end":6530,"text":"Halo ( \u{5149} \u{73af} ) - Beyonc\u{e9} ( \u{78a7} )","isBg":false,"words":[{"text":"Halo","start":0,"end":408}]},
            {"start":8066,"end":13058,"text":"Beyonc\u{e9} Knowles/Ryan Tedder/Evan Kidd Bogart","isBg":false,"words":[]},
            {"start":26125,"end":28481,"text":"Remember those walls I built","isBg":false,"words":[{"text":"Remember","start":26125,"end":26497},{"text":"those","start":26497,"end":26920},{"text":"walls","start":26920,"end":27241},{"text":"I","start":27241,"end":27507},{"text":"built","start":27507,"end":28481}]},
            {"start":29158,"end":31444,"text":"Well baby they're tumbling down","isBg":false,"words":[{"text":"Well","start":29158,"end":29351},{"text":"baby","start":29351,"end":29615},{"text":"they're","start":29615,"end":30000},{"text":"tumbling","start":30000,"end":30500},{"text":"down","start":30500,"end":31444}]},
            {"start":29500,"end":31000,"text":"(down)","isBg":true,"words":[{"text":"(down)","start":29500,"end":31000}]},
            {"start":32000,"end":34000,"text":"And they didn't even put up a fight","isBg":false,"words":[]},
            {"start":35000,"end":37000,"text":"They didn't even make a sound","isBg":false,"words":[{"text":"They","start":35000,"end":35300},{"text":"didn't","start":35300,"end":35700},{"text":"even","start":35700,"end":36000},{"text":"make","start":36000,"end":36300},{"text":"a","start":36300,"end":36400},{"text":"sound","start":36400,"end":37000}]}
        ]});
        let f = parse_wordsync(&j, "Halo", "Beyonc\u{e9}", 225.0).expect("read");
        assert_eq!(f.lines.len(), 4, "two credit lines and the backing line are gone: {:?}", f.lines.iter().map(|l| &l.text).collect::<Vec<_>>());
        assert_eq!(f.lines[0].text, "Remember those walls I built");
        assert_eq!(f.lines[0].words.len(), 5);
        assert!((f.lines[0].words[2].t0 - 26.920).abs() < 1e-3);
        assert!(f.lines[2].words.is_empty(), "a line without word times stays a line");
        // another recording (a live version, a remix) has other timing
        assert!(parse_wordsync(&j, "Halo", "Beyonc\u{e9}", 300.0).is_none());
        assert!(parse_wordsync(&json!({"syncType":"line","lines":[]}), "x", "y", 0.0).is_none());
    }

    #[test]
    fn the_words_of_a_line_are_spread_over_the_time_it_is_sung() {
        let sp = word_spans("I belong with you, you belong with me", 10.0, Some(14.0));
        assert_eq!(sp.len(), 8);
        assert!(sp[0].0 >= 10.0 && sp.last().unwrap().1 <= 14.0, "inside the line: {sp:?}");
        assert!(sp.windows(2).all(|w| w[0].1 <= w[1].0 + 1e-4), "in order, one after the other");
        // a longer word takes longer
        assert!(word_spans("a extraordinary", 0.0, Some(5.0)).iter().map(|s| s.1 - s.0).collect::<Vec<_>>()[1] > word_spans("a extraordinary", 0.0, Some(5.0))[0].1 - 0.0);
        // a long instrumental after a short line: the line is not stretched over it
        let sp = word_spans("Hey you", 0.0, Some(40.0));
        assert!(sp.last().unwrap().1 < 3.0, "{sp:?}");
        // the last line has no next one
        assert!(!word_spans("The end", 100.0, None).is_empty());
        assert!(word_spans("   ", 0.0, None).is_empty());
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
