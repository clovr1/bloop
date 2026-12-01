//! Lyrics: parsing LRC (time-stamped) text and choosing the best match from LRCLIB's answer. No network and no Windows in here.

use serde_json::Value;

/// A piece of a line that has its own start time (a word, or a syllable), from "enhanced" LRC: `[00:12.00] <00:12.00>Hel<00:12.30>lo <00:12.80>world`.
#[derive(Clone, Debug, PartialEq)]
pub struct Seg {
    /// seconds from the start of the song
    pub t: f32,
    /// how many letters (not counting spaces) it holds
    pub n: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// seconds from the start of the song (0 for plain, unsynced lyrics)
    pub t: f32,
    pub text: String,
    /// the times of the line's own pieces, when the file has them (else empty: the singing is estimated, see `sung_chars`)
    pub segs: Vec<Seg>,
    /// when the line's last piece ends, when the file says so
    pub end: Option<f32>,
}

impl Line {
    pub fn plain(t: f32, text: String) -> Line {
        Line { t, text, segs: Vec::new(), end: None }
    }

    /// How many letters the line has, not counting spaces.
    pub fn letters(&self) -> usize {
        self.text.chars().filter(|c| !c.is_whitespace()).count()
    }

    /// How many of the line's letters (spaces not counted; a part of a letter when the singer is in the middle of it) have been sung at `pos`
    /// seconds. `next_t` is when the next line starts.
    ///
    /// With times for the pieces of the line (enhanced LRC) the singing follows them. Without, a plain synced file only says where a line
    /// starts, so how long it takes to sing is estimated from its length and never more than the gap to the next line, and it is spread over
    /// the words by their syllables (a long word takes longer than a short one, a comma leaves a breath, the last word is often held).
    pub fn sung_chars(&self, next_t: f32, pos: f32, rate: f32) -> f32 {
        if self.segs.len() >= 2 {
            return self.sung_timed(next_t, pos);
        }
        let words: Vec<&str> = self.text.split_whitespace().collect();
        if words.is_empty() {
            return 0.0;
        }
        let letters = self.letters() as f32;
        let gap = (next_t - self.t).max(0.3);
        let est = (letters * rate + 0.25).max(0.8);
        // (a line followed soon by the next is sung over the whole gap, so when the singer slows down the wipe slows with them; after a longer
        // pause the estimate is used, and the wipe waits for the next line)
        let sung = if gap <= est * 2.0 { gap * 0.93 } else { est.min(gap * 0.93) };
        // (a little ahead of the clock: a wipe that is behind the voice looks late, one a little ahead looks right)
        let pos = pos + 0.25;
        let at = |p: f32| -> f32 { self.spread(&words, letters, ((p - self.t) / sung).clamp(0.0, 1.0)) };
        // the speed changes from word to word, and a wipe that jerks on every word looks stuck: it is smoothed over a short stretch of time on
        // both sides of now (the stretch shrinks towards the two ends of the line, so that it starts at nothing and ends with all of it)
        let u = ((pos - self.t) / sung).clamp(0.0, 1.0);
        let h = (0.09f32).min(u).min(1.0 - u);
        if h <= 0.0005 {
            return at(pos).min(letters);
        }
        let mut acc = 0.0;
        for k in -4..=4 {
            acc += self.spread(&words, letters, (u + h * k as f32 / 4.0).clamp(0.0, 1.0));
        }
        let _ = at;
        (acc / 9.0).min(letters)
    }

    /// How many letters of the line are sung when `u` (0..1) of its singing time has gone: each word takes a share of the time that is partly
    /// its share of the letters and partly its share of the syllables (so a long word takes longer than a short one, but not so much that
    /// the wipe crawls over "I" and races over "tumbling").
    fn spread(&self, words: &[&str], letters: f32, u: f32) -> f32 {
        let syl_total: f32 = words.iter().map(|w| syllables(w)).sum();
        let n_total: f32 = words.iter().map(|w| w.chars().count() as f32).sum::<f32>().max(1.0);
        let _ = letters;
        // (the last word of a line is often held: it gets a bit more of the time, so the wipe does not rush to the end)
        let last = words.len() - 1;
        let raw = |i: usize, w: &&str| -> f32 {
            let n = w.chars().count() as f32;
            (0.65 * n / n_total + 0.35 * syllables(w) / syl_total.max(1.0)) * if i == last { 1.3 } else { 1.0 }
        };
        let share_total: f32 = words.iter().enumerate().map(|(i, w)| raw(i, w)).sum::<f32>().max(0.0001);
        let mut cum = 0.0f32;
        let mut chars = 0.0f32;
        for (i, w) in words.iter().enumerate() {
            let n = w.chars().count() as f32;
            let share = raw(i, w) / share_total;
            if u >= cum + share {
                chars += n;
                cum += share;
            } else {
                chars += n * ((u - cum) / share).clamp(0.0, 1.0);
                break;
            }
        }
        chars
    }

    fn sung_timed(&self, next_t: f32, pos: f32) -> f32 {
        let last = self.segs.len() - 1;
        let end = self.end.unwrap_or_else(|| {
            let n = self.segs[last].n as f32;
            (self.segs[last].t + 0.35 + n * 0.12).min((next_t - 0.05).max(self.segs[last].t + 0.2))
        });
        let mut done = 0.0;
        for (i, seg) in self.segs.iter().enumerate() {
            let e = if i < last { self.segs[i + 1].t } else { end };
            if pos >= e {
                done += seg.n as f32;
            } else {
                if pos > seg.t && e > seg.t {
                    done += seg.n as f32 * (pos - seg.t) / (e - seg.t);
                }
                break;
            }
        }
        done.min(self.letters() as f32)
    }
}

/// How long a letter takes to sing in this song (seconds): lines are mostly sung one after the other, so the time from the start of a line to the
/// start of the next, spread over its letters, says how fast this song goes. The middle value of all the lines is taken (a line before a long
/// instrumental break would give a far too slow rate, a very short one a wrong one). Few lines to go by: an ordinary pace.
pub fn sing_rate(lines: &[Line]) -> f32 {
    let mut rates: Vec<f32> = Vec::new();
    for w in lines.windows(2) {
        let gap = w[1].t - w[0].t;
        let letters = w[0].letters() as f32;
        if letters >= 6.0 && (1.0..9.0).contains(&gap) {
            rates.push(((gap * 0.93 - 0.25) / letters).max(0.0));
        }
    }
    if rates.len() < 4 {
        return 0.085;
    }
    rates.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    rates[rates.len() / 2].clamp(0.05, 0.14)
}

/// About how many syllables a word has (for spreading the singing of a line over its words): groups of vowels, a silent final e does not count,
/// and every letter of Chinese, Japanese or Korean text is one.
pub fn syllables(word: &str) -> f32 {
    let mut groups = 0u32;
    let mut in_vowel = false;
    let mut wide = 0u32;
    for c in word.chars() {
        if (c as u32) >= 0x2E80 {
            wide += 1;
            in_vowel = false;
            continue;
        }
        let v = matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y') || "áàâäãåéèêëíìîïóòôöõúùûüæœ".contains(c.to_lowercase().next().unwrap_or(' '));
        if v && !in_vowel {
            groups += 1;
        }
        in_vowel = v;
    }
    let lower = word.trim_end_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    if groups > 1 && lower.ends_with('e') && !lower.ends_with("le") && !lower.ends_with("ee") {
        groups -= 1;
    }
    ((groups + wide).max(1)) as f32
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
        let (txt, segs, end) = split_pieces(rest, stamps.first().copied().unwrap_or(0.0));
        for t in stamps {
            // (a line with several time stamps is sung again later: its pieces only fit the first one)
            out.push(Line { t, text: txt.clone(), segs: segs.clone(), end });
        }
    }
    out.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    out.truncate(600);
    out
}

/// The text of a line with the times of its pieces taken out: "<00:12.00>Hel<00:12.30>lo <00:12.80>world<00:13.40>" -> ("Hello world",
/// the pieces, and the end time). Without `<..>` times the pieces are empty.
fn split_pieces(rest: &str, line_t: f32) -> (String, Vec<Seg>, Option<f32>) {
    if !rest.contains('<') {
        return (rest.trim().to_string(), Vec::new(), None);
    }
    let mut text = String::new();
    let mut segs: Vec<Seg> = Vec::new();
    let mut end = None;
    let mut start = line_t;
    let mut cur = String::new();
    let mut flush = |cur: &mut String, start: f32, segs: &mut Vec<Seg>, text: &mut String| {
        let n = cur.chars().filter(|c| !c.is_whitespace()).count() as u32;
        text.push_str(cur);
        if n > 0 {
            let t = segs.last().map(|s| s.t.max(start)).unwrap_or(start);
            segs.push(Seg { t, n });
        }
        cur.clear();
    };
    let mut r = rest;
    while let Some(i) = r.find('<') {
        let Some(j) = r[i..].find('>') else { break };
        let Some(t) = parse_stamp(&r[i + 1..i + j]) else {
            // not a time: part of the words
            cur.push_str(&r[..i + 1]);
            r = &r[i + 1..];
            continue;
        };
        cur.push_str(&r[..i]);
        flush(&mut cur, start, &mut segs, &mut text);
        start = t;
        r = &r[i + j + 1..];
    }
    cur.push_str(r);
    let tail_empty = cur.trim().is_empty();
    if tail_empty {
        // a time after the last words is when they end
        if !segs.is_empty() {
            end = Some(start);
        }
        text.push_str(&cur);
    } else {
        flush(&mut cur, start, &mut segs, &mut text);
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if segs.len() < 2 {
        return (text, Vec::new(), None);
    }
    (text, segs, end)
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

/// The searches to try, in order (same as the Electron version).
pub fn search_paths(title: &str, artist: &str) -> Vec<String> {
    let ct = clean_title(title);
    let ct = if ct.is_empty() { title.to_string() } else { ct };
    let fa = first_artist(artist);
    vec![
        format!("/api/search?track_name={}&artist_name={}", url_encode(title), url_encode(artist)),
        format!("/api/search?track_name={}&artist_name={}", url_encode(&ct), url_encode(&fa)),
        format!("/api/search?q={}", url_encode(format!("{} {}", ct, fa).trim())),
    ]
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
    fn lrc_basic_and_multi_stamps() {
        let l = parse_lrc("[ar:Someone]\n[00:12.50] first\n[01:05.00][02:10.25]  again \n[bad] x\n");
        assert_eq!(l.len(), 3);
        assert!((l[0].t - 12.5).abs() < 1e-3 && l[0].text == "first");
        assert!((l[1].t - 65.0).abs() < 1e-3 && l[1].text == "again");
        assert!((l[2].t - 130.25).abs() < 1e-3);
    }
    #[test]
    fn enhanced_lrc_gives_the_times_of_the_words() {
        let l = parse_lrc("[00:10.00] <00:10.00>Hel<00:10.50>lo <00:11.00>world<00:12.00>\n[00:12.00] plain line");
        assert_eq!(l[0].text, "Hello world");
        assert_eq!(l[0].segs.len(), 3);
        assert_eq!(l[0].segs.iter().map(|s| s.n).collect::<Vec<_>>(), vec![3, 2, 5]);
        assert_eq!(l[0].end, Some(12.0));
        assert!(l[1].segs.is_empty());
        // before the line nothing is sung, in the middle of "Hel" a part of it, at the end all ten letters
        assert_eq!(l[0].sung_chars(12.0, 9.0, 0.085), 0.0);
        assert!((l[0].sung_chars(12.0, 10.25, 0.085) - 1.5).abs() < 1e-3);
        assert!((l[0].sung_chars(12.0, 10.5, 0.085) - 3.0).abs() < 1e-3);
        assert!((l[0].sung_chars(12.0, 11.0, 0.085) - 5.0).abs() < 1e-3, "\"Hello\" is sung");
        assert!((l[0].sung_chars(12.0, 11.5, 0.085) - 7.5).abs() < 1e-3, "half way through the last word");
        assert!((l[0].sung_chars(12.0, 12.5, 0.085) - 10.0).abs() < 1e-3);
    }

    #[test]
    fn without_word_times_the_line_is_spread_over_its_words_evenly_enough() {
        let l = parse_lrc("[00:10.00] I am wandering, wandering\n[00:20.00] next");
        let n = l[0].letters() as f32;
        let sung = n * 0.105 + 0.25;
        // starts empty, ends full, never goes back
        assert_eq!(l[0].sung_chars(20.0, 9.0, 0.085), 0.0);
        let mut prev = 0.0;
        let mut speeds = Vec::new();
        for k in 1..=60 {
            let c = l[0].sung_chars(20.0, 10.0 + sung * k as f32 / 60.0 - 0.1, 0.105);
            assert!(c >= prev - 1e-4 && c <= n + 1e-4);
            speeds.push(c - prev);
            prev = c;
        }
        assert!((prev - n).abs() < 0.05, "all of it is sung when the time is up ({prev} of {n})");
        // it never stands still and never races: between the first and the last tenth, the speed stays within a factor of two of the middle's
        let mean = n / 60.0;
        for (i, sp) in speeds.iter().enumerate().skip(6).take(48) {
            assert!(*sp > mean * 0.45 && *sp < mean * 2.0, "step {i}: {sp} against {mean}");
        }
    }

    #[test]
    fn the_pace_of_a_song_is_found_from_its_lines() {
        // a fast song: 4 s lines of 48 letters, one after the other; a slow one: 4 s lines of 20 letters; and an instrumental break in the middle
        let fast: Vec<Line> = (0..10).map(|i| Line::plain(10.0 + i as f32 * 4.0, "x".repeat(48))).collect();
        let slow: Vec<Line> = (0..10).map(|i| Line::plain(10.0 + i as f32 * 4.0, "x".repeat(20))).collect();
        let (rf, rs) = (sing_rate(&fast), sing_rate(&slow));
        assert!(rf < 0.08 && rs > 0.15f32.min(0.14) - 0.02 && rf < rs, "fast {rf}, slow {rs}");
        let mut with_break = fast.clone();
        with_break[5].t += 30.0;
        for l in with_break.iter_mut().skip(6) {
            l.t += 30.0;
        }
        assert!((sing_rate(&with_break) - rf).abs() < 0.01, "a break does not change the pace");
        assert_eq!(sing_rate(&fast[..3]), 0.085, "too few lines: an ordinary pace");
    }

    #[test]
    fn syllables_of_words() {
        assert_eq!(syllables("love"), 1.0);
        assert_eq!(syllables("wandering,"), 3.0);
        assert_eq!(syllables("a"), 1.0);
        assert_eq!(syllables("beautiful"), 3.0);
        assert_eq!(syllables("\u{4f60}\u{597d}"), 2.0);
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
