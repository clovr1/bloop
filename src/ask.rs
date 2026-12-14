//! "Ask screen", the part that knows nothing about Windows: what to tell the AI service, how to read its answer, and how to say it in
//! the island. A hotkey takes a picture of the screen (see askwin.rs), this module builds the request around it and turns the reply
//! into a short plain-text answer or a short error. Nothing here touches the network or the screen, so it all builds and tests anywhere.
//!
//! Two services are understood: Google's Gemini API and Anthropic's Claude API. They differ only in the address, the headers and
//! the shape of the JSON, which is why those three things (and nothing else) are chosen by `AskProvider`.
//!
//! The shapes of the requests and replies below are written from the services' public documentation as remembered when this was
//! written. They must be checked against the current documentation the first time the feature is tried with a real key.

use crate::settings::AskProvider;
use serde_json::{json, Value};

/// What the AI is told. The user types nothing, so everything the question would have said is said here once.
pub const INSTRUCTION: &str = "The picture is the user's screen. Find the question, exercise, error message or task the user is \
dealing with and answer it directly, without asking anything back. Reply in the language of the text on the screen. Be brief: \
at most about 60 words, plain text only (no markdown, no headings, no bullet symbols). If several things could be meant, take the \
one that stands out most. If there is nothing to answer, say so in one short sentence.";

/// The short line that goes with the picture (some services want some text next to an image).
pub const USER_TEXT: &str = "Answer what is on my screen.";

/// How many tokens an answer may use. With thinking switched off an answer of 60 words needs about 120; when thinking could not be
/// switched off (see `build_request_with`) the model spends some of them thinking, so it gets more.
const MAX_TOKENS_GEMINI_FAST: u32 = 512;
const MAX_TOKENS_GEMINI: u32 = 2048;
const MAX_TOKENS_CLAUDE: u32 = 600;

/// The longest side of the picture that is sent, in pixels (bigger pictures are scaled down by the service anyway).
pub const MAX_SIDE: u32 = 1280;

impl AskProvider {
    pub fn host(self) -> &'static str {
        match self {
            AskProvider::Gemini => "generativelanguage.googleapis.com",
            AskProvider::Claude => "api.anthropic.com",
        }
    }

    /// The quick one, which is what an empty model setting means: a question about the screen needs a fast answer more than a deep one.
    /// ("latest" aliases follow the newest version, so the name does not go out of date.)
    pub fn default_model(self) -> &'static str {
        match self {
            AskProvider::Gemini => "gemini-flash-lite-latest",
            AskProvider::Claude => "claude-haiku-5-5",
        }
    }

    /// The slower, more careful one (the "Careful" choice in the settings).
    pub fn careful_model(self) -> &'static str {
        match self {
            AskProvider::Gemini => "gemini-flash-latest",
            AskProvider::Claude => "claude-sonnet-5-5",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AskProvider::Gemini => "Gemini",
            AskProvider::Claude => "Claude",
        }
    }

    /// The path of the request. The model name was cleaned by `Settings::clamp` (letters, digits and - _ . : only).
    pub fn path(self, model: &str) -> String {
        match self {
            AskProvider::Gemini => format!("/v1beta/models/{}:generateContent", self.model_or_default(model)),
            AskProvider::Claude => "/v1/messages".to_string(),
        }
    }

    /// The headers, key included. The key never goes into the address, so it cannot end up in a log of addresses.
    pub fn headers(self, key: &str) -> Vec<(&'static str, String)> {
        match self {
            AskProvider::Gemini => vec![("x-goog-api-key", key.to_string()), ("Content-Type", "application/json".into())],
            AskProvider::Claude => vec![("x-api-key", key.to_string()), ("anthropic-version", "2023-06-01".into()), ("Content-Type", "application/json".into())],
        }
    }

    pub fn model_or_default<'a>(self, model: &'a str) -> &'a str {
        if model.trim().is_empty() {
            self.default_model()
        } else {
            model.trim()
        }
    }
}

/// The JSON body for one question: the picture (already JPEG, then base64) and the standing instruction.
pub fn build_request(provider: AskProvider, model: &str, jpeg_base64: &str) -> String {
    build_request_with(provider, model, jpeg_base64, Think::Minimal)
}

/// How much Gemini may think before it answers. Most of the waiting time of a "flash" model is its thinking, and a screen question does
/// not need it. The newer models want a *level* (`thinkingLevel`), the older ones a *budget* (`thinkingBudget`), and a model answers HTTP 400
/// to the kind it does not know: so the kinds are tried one after the other (`next`), from the least thinking to the model's own default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Think {
    /// `thinkingLevel: "minimal"`
    Minimal,
    /// `thinkingBudget: 0`
    Off,
    /// nothing is said: the model decides
    Default,
}

impl Think {
    pub fn next(self) -> Option<Think> {
        match self {
            Think::Minimal => Some(Think::Off),
            Think::Off => Some(Think::Default),
            Think::Default => None,
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    pub fn from_index(i: u8) -> Think {
        match i {
            0 => Think::Minimal,
            1 => Think::Off,
            _ => Think::Default,
        }
    }
}

/// `think`: see `Think`. If the model refuses it (HTTP 400, see `rejects_thinking_setting`) the question is sent again with `think.next()`.
/// Claude does not think unless asked, so it is not affected.
pub fn build_request_with(provider: AskProvider, model: &str, jpeg_base64: &str, think: Think) -> String {
    let model = provider.model_or_default(model);
    match provider {
        AskProvider::Gemini => json!({
            "systemInstruction": { "parts": [ { "text": INSTRUCTION } ] },
            "contents": [ { "role": "user", "parts": [
                { "inline_data": { "mime_type": "image/jpeg", "data": jpeg_base64 } },
                { "text": USER_TEXT }
            ] } ],
            "generationConfig": match think {
                Think::Minimal => json!({ "maxOutputTokens": MAX_TOKENS_GEMINI_FAST, "temperature": 0.3, "thinkingConfig": { "thinkingLevel": "minimal" } }),
                Think::Off => json!({ "maxOutputTokens": MAX_TOKENS_GEMINI_FAST, "temperature": 0.3, "thinkingConfig": { "thinkingBudget": 0 } }),
                Think::Default => json!({ "maxOutputTokens": MAX_TOKENS_GEMINI, "temperature": 0.3 }),
            }
        })
        .to_string(),
        AskProvider::Claude => json!({
            "model": model,
            "max_tokens": MAX_TOKENS_CLAUDE,
            "system": INSTRUCTION,
            "messages": [ { "role": "user", "content": [
                { "type": "image", "source": { "type": "base64", "media_type": "image/jpeg", "data": jpeg_base64 } },
                { "type": "text", "text": USER_TEXT }
            ] } ]
        })
        .to_string(),
    }
}

/// Did the service refuse the "do not think" setting? (HTTP 400 that talks about thinking: some models cannot run without it.)
pub fn rejects_thinking_setting(status: u32, body: &[u8]) -> bool {
    status == 400 && String::from_utf8_lossy(body).to_lowercase().contains("thinking")
}

/// Why there is no answer. Each one has a short line for the island's status pill (`pill`).
#[derive(Clone, Debug, PartialEq)]
pub enum AskError {
    /// no key has been added yet (decided before anything is sent)
    NoKey,
    /// the service did not accept the key
    BadKey,
    /// too many questions, or the free allowance is used up
    Quota,
    /// the service is overloaded or down: worth trying again
    Busy,
    /// no answer came (no internet, or too slow)
    Offline,
    /// the picture was too big for the service
    TooBig,
    /// the service would not answer this one
    Refused,
    /// the service answered with nothing
    Empty,
    /// the screen could not be read (a black picture: protected video, an exclusive full-screen game)
    BlackScreen,
    /// anything else; carries what the service said, cut short
    Other(String),
}

impl AskError {
    /// One short line for the status pill (it must fit in about 22 characters at the pill's size).
    pub fn pill(&self) -> &'static str {
        match self {
            AskError::NoKey => "Add a key in Settings",
            AskError::BadKey => "The key was refused",
            AskError::Quota => "Limit reached, wait",
            AskError::Busy => "Busy, try again",
            AskError::Offline => "No connection",
            AskError::TooBig => "Screen too large",
            AskError::Refused => "Can't answer this",
            AskError::Empty => "No answer came back",
            AskError::BlackScreen => "Can't read this window",
            AskError::Other(_) => "Something went wrong",
        }
    }
}

/// Reads a reply. `status` is the HTTP status; `body` is what came back.
pub fn parse_response(provider: AskProvider, status: u32, body: &[u8]) -> Result<String, AskError> {
    let v: Option<Value> = serde_json::from_slice(body).ok();
    if status != 200 {
        return Err(classify_error(status, v.as_ref()));
    }
    let v = v.ok_or_else(|| AskError::Other("the reply was not JSON".into()))?;
    let text = match provider {
        AskProvider::Gemini => {
            let cand = v.pointer("/candidates/0");
            let Some(cand) = cand else {
                // no candidate at all: the question itself was blocked
                return Err(if v.pointer("/promptFeedback/blockReason").is_some() { AskError::Refused } else { AskError::Empty });
            };
            let text = join_texts(cand.pointer("/content/parts"), |p| p.get("text").and_then(Value::as_str).filter(|_| p.get("thought").and_then(Value::as_bool) != Some(true)));
            if text.trim().is_empty() {
                let why = cand.get("finishReason").and_then(Value::as_str).unwrap_or("");
                return Err(if matches!(why, "SAFETY" | "PROHIBITED_CONTENT" | "BLOCKLIST" | "SPII" | "RECITATION" | "IMAGE_SAFETY") { AskError::Refused } else { AskError::Empty });
            }
            text
        }
        AskProvider::Claude => {
            if v.get("stop_reason").and_then(Value::as_str) == Some("refusal") {
                return Err(AskError::Refused);
            }
            let text = join_texts(v.get("content"), |b| if b.get("type").and_then(Value::as_str) == Some("text") { b.get("text").and_then(Value::as_str) } else { None });
            if text.trim().is_empty() {
                return Err(AskError::Empty);
            }
            text
        }
    };
    let clean = clean_text(&text);
    if clean.is_empty() {
        Err(AskError::Empty)
    } else {
        Ok(clean)
    }
}

fn join_texts(parts: Option<&Value>, pick: impl Fn(&Value) -> Option<&str>) -> String {
    let mut out = String::new();
    if let Some(arr) = parts.and_then(Value::as_array) {
        for p in arr {
            if let Some(t) = pick(p) {
                out.push_str(t);
            }
        }
    }
    out
}

/// A failed reply: the HTTP status says most, the service's own message settles the rest (Gemini answers a wrong key with 400).
fn classify_error(status: u32, v: Option<&Value>) -> AskError {
    let msg = v
        .and_then(|v| v.pointer("/error/message").or_else(|| v.pointer("/error/error/message")))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let kind = v.and_then(|v| v.pointer("/error/type").or_else(|| v.pointer("/error/status"))).and_then(Value::as_str).unwrap_or("");
    let low = msg.to_lowercase();
    if status == 401 || status == 403 || low.contains("api key") || low.contains("api_key") || kind == "authentication_error" || kind == "permission_error" || kind == "UNAUTHENTICATED" || kind == "PERMISSION_DENIED" {
        return AskError::BadKey;
    }
    match status {
        413 => AskError::TooBig,
        429 => AskError::Quota,
        500 | 502 | 503 | 504 | 529 => AskError::Busy,
        _ if kind == "overloaded_error" || kind == "UNAVAILABLE" => AskError::Busy,
        _ if kind == "rate_limit_error" || kind == "RESOURCE_EXHAUSTED" => AskError::Quota,
        _ => AskError::Other(msg.chars().take(120).collect()),
    }
}

/// Plain text for the island: the AI is asked for plain text but sometimes answers in markdown anyway. Bold marks, backticks, heading
/// marks and the symbol of a bullet are taken off; empty lines are squeezed; the text is trimmed.
pub fn clean_text(s: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for raw in s.replace("\r\n", "\n").lines() {
        let mut l = raw.trim().to_string();
        l = l.trim_start_matches('#').trim_start().to_string();
        for bullet in ["- ", "* ", "• "] {
            if let Some(rest) = l.strip_prefix(bullet) {
                l = format!("- {}", rest.trim_start());
                break;
            }
        }
        l = l.replace("**", "").replace("__", "").replace('`', "");
        if l.is_empty() && lines.last().map(|p| p.is_empty()).unwrap_or(true) {
            continue;
        }
        lines.push(l);
    }
    while lines.last().map(|l| l.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    lines.join("\n")
}

/// How long the answer card stays: at least the usual card time, and long enough to read it (5 words a second, plus a moment), but never
/// more than 20 seconds: the answer is also kept in the home list, and a click on the card (or Ctrl+Alt+Space again) is not needed to close it.
pub fn hold_secs(answer: &str, card_secs: u32) -> f32 {
    let words = answer.split_whitespace().count() as f32;
    (words / 5.0 + 2.5).max(card_secs as f32).min(20.0)
}

/// The key combination that asks about the screen: Ctrl, Alt and/or Shift (at least one, so that no ordinary typing is taken over) and one key.
/// It is kept in the settings as text such as `Ctrl+Alt+Space`. (The Windows key is left out on purpose: Windows keeps most of those for itself.)
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// a Windows virtual-key code
    pub vk: u32,
}

pub const DEFAULT_HOTKEY: &str = "Ctrl+Alt+Space";

/// The keys that may be used: (name, virtual-key code).
fn key_table() -> Vec<(String, u32)> {
    let mut t: Vec<(String, u32)> = Vec::new();
    t.extend((b'A'..=b'Z').map(|c| ((c as char).to_string(), c as u32)));
    t.extend((b'0'..=b'9').map(|c| ((c as char).to_string(), c as u32)));
    t.extend((1..=12u32).map(|n| (format!("F{n}"), 0x6F + n)));
    for (n, v) in [("Space", 0x20), ("Insert", 0x2D), ("Delete", 0x2E), ("Home", 0x24), ("End", 0x23), ("PageUp", 0x21), ("PageDown", 0x22), ("Left", 0x25), ("Up", 0x26), ("Right", 0x27), ("Down", 0x28)] {
        t.push((n.to_string(), v));
    }
    t
}

impl Hotkey {
    /// Read `Ctrl+Alt+Space` (any case, any order of the modifiers). None when it is not a usable combination.
    pub fn parse(text: &str) -> Option<Hotkey> {
        let parts: Vec<&str> = text.split('+').map(|p| p.trim()).collect();
        let (key, mods) = parts.split_last()?;
        let (mut ctrl, mut alt, mut shift) = (false, false, false);
        for m in mods {
            match m.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => ctrl = true,
                "alt" => alt = true,
                "shift" => shift = true,
                _ => return None,
            }
        }
        let vk = key_table().into_iter().find(|(n, _)| n.eq_ignore_ascii_case(key))?.1;
        Hotkey::new(ctrl, alt, shift, vk)
    }

    /// A key that was pressed while the modifiers were held. None when the key is not one that may be used (a modifier on its own, Esc, Enter
    /// ...) or no modifier is held.
    pub fn new(ctrl: bool, alt: bool, shift: bool, vk: u32) -> Option<Hotkey> {
        if !(ctrl || alt || shift) || !key_table().iter().any(|(_, v)| *v == vk) {
            return None;
        }
        Some(Hotkey { ctrl, alt, shift, vk })
    }

    /// The same combination as text, the way it is shown and kept: `Ctrl+Alt+Shift+Key`.
    pub fn text(&self) -> String {
        let mut s = String::new();
        for (on, name) in [(self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.shift, "Shift")] {
            if on {
                s.push_str(name);
                s.push('+');
            }
        }
        s.push_str(&key_table().into_iter().find(|(_, v)| *v == self.vk).map(|(n, _)| n).unwrap_or_default());
        s
    }
}

/// A picture that is (almost) all black cannot be read: protected video and exclusive full-screen games come out black.
/// `luma` is one brightness value per sampled pixel (0..=255).
pub fn looks_black(luma: &[u8]) -> bool {
    !luma.is_empty() && luma.iter().filter(|&&v| v > 12).count() * 200 < luma.len()
}

/// The size a picture is scaled to so that its longest side is at most `MAX_SIDE` (never enlarged).
pub fn scaled_size(w: u32, h: u32) -> (u32, u32) {
    let longest = w.max(h);
    if longest <= MAX_SIDE || longest == 0 {
        return (w.max(1), h.max(1));
    }
    let k = MAX_SIDE as f64 / longest as f64;
    (((w as f64 * k).round() as u32).max(1), ((h as f64 * k).round() as u32).max(1))
}

/// base64 (RFC 4648, with padding): the picture goes into the JSON as text. Written here to keep the program free of another library.
pub fn base64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(A[(n >> 18) as usize & 63] as char);
        out.push(A[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_rfc_examples() {
        for (plain, coded) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(plain.as_bytes()), coded);
        }
        assert_eq!(base64(&[0xff, 0xfe, 0xfd]), "//79");
    }

    #[test]
    fn gemini_request_has_the_picture_the_instruction_and_no_key() {
        let body = build_request(AskProvider::Gemini, "", "QUJD");
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v.pointer("/contents/0/parts/0/inline_data/mime_type").unwrap(), "image/jpeg");
        assert_eq!(v.pointer("/contents/0/parts/0/inline_data/data").unwrap(), "QUJD");
        assert_eq!(v.pointer("/systemInstruction/parts/0/text").unwrap(), INSTRUCTION);
        assert!(v.pointer("/generationConfig/maxOutputTokens").is_some());
        // the model is in the address for Gemini, the key only in a header
        assert_eq!(AskProvider::Gemini.path(""), "/v1beta/models/gemini-flash-lite-latest:generateContent");
        assert_eq!(AskProvider::Gemini.path(AskProvider::Gemini.careful_model()), "/v1beta/models/gemini-flash-latest:generateContent");
        assert_eq!(AskProvider::Gemini.path("gemini-x"), "/v1beta/models/gemini-x:generateContent");
        assert!(!body.contains("KEY123"));
        assert!(AskProvider::Gemini.headers("KEY123").iter().any(|(k, v)| *k == "x-goog-api-key" && v == "KEY123"));
        assert!(!AskProvider::Gemini.path("").contains("key"));
    }

    #[test]
    fn claude_request_has_the_picture_the_instruction_and_the_model() {
        let body = build_request(AskProvider::Claude, "", "QUJD");
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["model"], "claude-haiku-5-5");
        assert_eq!(v["system"], INSTRUCTION);
        assert_eq!(v.pointer("/messages/0/content/0/source/data").unwrap(), "QUJD");
        assert_eq!(v.pointer("/messages/0/content/0/source/media_type").unwrap(), "image/jpeg");
        assert_eq!(AskProvider::Claude.path("anything"), "/v1/messages");
        let h = AskProvider::Claude.headers("K");
        assert!(h.iter().any(|(k, v)| *k == "x-api-key" && v == "K"));
        assert!(h.iter().any(|(k, _)| *k == "anthropic-version"));
    }

    #[test]
    fn gemini_answer_is_read_and_the_thinking_is_left_out() {
        let body = br#"{"candidates":[{"content":{"parts":[{"text":"hidden thoughts","thought":true},{"text":"The answer is "},{"text":"**42**."}]},"finishReason":"STOP"}]}"#;
        assert_eq!(parse_response(AskProvider::Gemini, 200, body).unwrap(), "The answer is 42.");
    }

    #[test]
    fn claude_answer_is_read() {
        let body = br#"{"content":[{"type":"text","text":"Use a semicolon."}],"stop_reason":"end_turn"}"#;
        assert_eq!(parse_response(AskProvider::Claude, 200, body).unwrap(), "Use a semicolon.");
        let refusal = br#"{"content":[],"stop_reason":"refusal"}"#;
        assert_eq!(parse_response(AskProvider::Claude, 200, refusal), Err(AskError::Refused));
    }

    #[test]
    fn blocked_and_empty_gemini_replies_are_told_apart() {
        let blocked = br#"{"promptFeedback":{"blockReason":"SAFETY"}}"#;
        assert_eq!(parse_response(AskProvider::Gemini, 200, blocked), Err(AskError::Refused));
        let filtered = br#"{"candidates":[{"finishReason":"SAFETY"}]}"#;
        assert_eq!(parse_response(AskProvider::Gemini, 200, filtered), Err(AskError::Refused));
        let cut = br#"{"candidates":[{"content":{"parts":[{"text":"   "}]},"finishReason":"MAX_TOKENS"}]}"#;
        assert_eq!(parse_response(AskProvider::Gemini, 200, cut), Err(AskError::Empty));
        assert_eq!(parse_response(AskProvider::Gemini, 200, b"{}"), Err(AskError::Empty));
        assert!(matches!(parse_response(AskProvider::Gemini, 200, b"<html>"), Err(AskError::Other(_))));
    }

    #[test]
    fn errors_become_the_right_short_line() {
        let g = AskProvider::Gemini;
        // Gemini answers a wrong key with 400 and a message about the key
        let wrong = br#"{"error":{"code":400,"message":"API key not valid. Please pass a valid API key.","status":"INVALID_ARGUMENT"}}"#;
        assert_eq!(parse_response(g, 400, wrong), Err(AskError::BadKey));
        assert_eq!(parse_response(g, 403, b"{}"), Err(AskError::BadKey));
        let quota = br#"{"error":{"code":429,"message":"Quota exceeded","status":"RESOURCE_EXHAUSTED"}}"#;
        assert_eq!(parse_response(g, 429, quota), Err(AskError::Quota));
        assert_eq!(parse_response(g, 503, b"{}"), Err(AskError::Busy));
        assert_eq!(parse_response(g, 413, b""), Err(AskError::TooBig));
        let c = AskProvider::Claude;
        let auth = br#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#;
        assert_eq!(parse_response(c, 401, auth), Err(AskError::BadKey));
        let over = br#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#;
        assert_eq!(parse_response(c, 529, over), Err(AskError::Busy));
        let odd = br#"{"error":{"message":"something odd"}}"#;
        assert_eq!(parse_response(c, 400, odd), Err(AskError::Other("something odd".into())));
        // every line fits a status pill
        for e in [AskError::NoKey, AskError::BadKey, AskError::Quota, AskError::Busy, AskError::Offline, AskError::TooBig, AskError::Refused, AskError::Empty, AskError::BlackScreen, AskError::Other(String::new())] {
            assert!(e.pill().len() <= 24, "{}", e.pill());
        }
    }

    #[test]
    fn markdown_is_taken_off() {
        assert_eq!(clean_text("## Answer\n\n**Paris** is the capital.\n\n\n* one\n- two\n• three\n`x = 1`\n"), "Answer\n\nParis is the capital.\n\n- one\n- two\n- three\nx = 1");
        assert_eq!(clean_text("   \n\n "), "");
        assert_eq!(clean_text("a\r\nb"), "a\nb");
    }

    #[test]
    fn a_long_answer_stays_longer_but_never_forever() {
        assert_eq!(hold_secs("ok", 5), 5.0);
        let sixty = vec!["word"; 60].join(" ");
        assert_eq!(hold_secs(&sixty, 5), 14.5);
        let huge = vec!["word"; 5000].join(" ");
        assert_eq!(hold_secs(&huge, 5), 20.0);
    }

    #[test]
    fn hotkeys_are_read_and_written_the_same_way() {
        let h = Hotkey::parse("ctrl + ALT+space").unwrap();
        assert_eq!(h, Hotkey { ctrl: true, alt: true, shift: false, vk: 0x20 });
        assert_eq!(h.text(), "Ctrl+Alt+Space");
        assert_eq!(Hotkey::parse(DEFAULT_HOTKEY).unwrap().text(), DEFAULT_HOTKEY);
        assert_eq!(Hotkey::parse("Shift+Ctrl+f9").unwrap().text(), "Ctrl+Shift+F9");
        assert_eq!(Hotkey::parse("Alt+7").unwrap().vk, 0x37);
        assert_eq!(Hotkey::parse("Ctrl+Q").unwrap().vk, b'Q' as u32);
    }

    #[test]
    fn a_hotkey_needs_a_modifier_and_a_known_key() {
        assert_eq!(Hotkey::parse("Space"), None, "a key on its own would take over typing");
        assert_eq!(Hotkey::parse("A"), None);
        assert_eq!(Hotkey::parse("Ctrl+"), None);
        assert_eq!(Hotkey::parse("Ctrl+Enter"), None);
        assert_eq!(Hotkey::parse("Win+Space"), None);
        assert_eq!(Hotkey::parse("Ctrl+Alt+Nonsense"), None);
        assert_eq!(Hotkey::parse(""), None);
        assert_eq!(Hotkey::new(true, false, false, 0x10), None, "Shift itself is no key");
        assert_eq!(Hotkey::new(false, false, false, b'A' as u32), None);
        assert!(Hotkey::new(false, true, false, 0x70).is_some());
    }

    #[test]
    fn a_black_picture_is_noticed() {
        assert!(looks_black(&[0; 5000]));
        assert!(looks_black(&[3; 5000]));
        assert!(!looks_black(&[90; 5000]));
        // a mostly dark window with some text is still a window
        let mut v = vec![5u8; 5000];
        for i in 0..400 {
            v[i] = 200;
        }
        assert!(!looks_black(&v));
        assert!(!looks_black(&[]));
    }

    #[test]
    fn pictures_are_scaled_down_never_up() {
        assert_eq!(scaled_size(800, 600), (800, 600));
        assert_eq!(scaled_size(1280, 720), (1280, 720));
        assert_eq!(scaled_size(2560, 1440), (1280, 720));
        assert_eq!(scaled_size(1080, 3840), (360, 1280));
        assert_eq!(scaled_size(0, 0), (1, 1));
    }

    #[test]
    fn gemini_does_not_think_unless_it_has_to() {
        let get = |t| serde_json::from_str::<serde_json::Value>(&build_request_with(AskProvider::Gemini, "", "QUJD", t)).unwrap();
        let (min, off, def) = (get(Think::Minimal), get(Think::Off), get(Think::Default));
        assert_eq!(min["generationConfig"]["thinkingConfig"]["thinkingLevel"], "minimal");
        assert_eq!(off["generationConfig"]["thinkingConfig"]["thinkingBudget"], 0);
        assert!(def["generationConfig"].get("thinkingConfig").is_none());
        assert!(def["generationConfig"]["maxOutputTokens"].as_u64().unwrap() > off["generationConfig"]["maxOutputTokens"].as_u64().unwrap());
        assert_eq!(build_request(AskProvider::Gemini, "", "QUJD"), build_request_with(AskProvider::Gemini, "", "QUJD", Think::Minimal));
        // the kinds are tried in this order, and only once each
        assert_eq!(Think::Minimal.next(), Some(Think::Off));
        assert_eq!(Think::Off.next(), Some(Think::Default));
        assert_eq!(Think::Default.next(), None);
        assert_eq!(Think::from_index(Think::Off.index()), Think::Off);
        // Claude's request is the same whatever is asked
        assert_eq!(build_request_with(AskProvider::Claude, "", "QUJD", Think::Minimal), build_request_with(AskProvider::Claude, "", "QUJD", Think::Default));
    }

    #[test]
    fn only_a_400_about_thinking_asks_for_a_second_try() {
        assert!(rejects_thinking_setting(400, br#"{"error":{"message":"Budget 0 is invalid. This model only works in thinking mode."}}"#));
        assert!(!rejects_thinking_setting(400, br#"{"error":{"message":"API key not valid"}}"#));
        assert!(!rejects_thinking_setting(429, b"thinking"));
    }
}
