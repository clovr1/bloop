//! Finds a one-time code (the six digits a bank, a shop or a login sends) in the text of a notification, so one click can copy it.
//! Portable: it only looks at the text. A code is a group of 4 to 8 digits that stands alone (not part of a longer number, a price, a
//! date or a time), in a message that also says it is a code.

const WORDS: [&str; 14] = ["code", "otp", "passcode", "password", "verification", "verify", "kode", "pin", "token", "one-time", "one time", "security", "login", "sign in"];

/// The code in `text`, if the text is about a code and holds one.
pub fn find_code(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    if !WORDS.iter().any(|w| lower.contains(w)) {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut best: Option<String> = None;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let n = i - start;
            let before = if start > 0 { chars[start - 1] } else { ' ' };
            let after = if i < chars.len() { chars[i] } else { ' ' };
            // (a digit group inside a decimal, a price, a time, a date or a phone number is not a code)
            let digit_at = |k: isize| k >= 0 && (k as usize) < chars.len() && chars[k as usize].is_ascii_digit();
            let glued = matches!(before, ':' | '/' | '-' | '+' | '$' | '€' | '£')
                || matches!(after, ':' | '/' | '%')
                || (matches!(before, '.' | ',') && digit_at(start as isize - 2))
                || (matches!(after, '.' | ',') && digit_at(i as isize + 1));
            let word_glued = before.is_alphabetic() || after.is_alphabetic();
            if (4..=8).contains(&n) && !glued && !word_glued {
                let s: String = chars[start..i].iter().collect();
                // (a year is not a code when something better is around: keep the first group that is not 19xx / 20xx, else the first)
                let year = n == 4 && (s.starts_with("19") || s.starts_with("20"));
                if best.is_none() || (!year && best.as_ref().map_or(false, |b| b.len() == 4 && (b.starts_with("19") || b.starts_with("20")))) {
                    best = Some(s);
                }
            }
        } else {
            i += 1;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_finds_the_usual_codes() {
        assert_eq!(find_code("Your verification code is 482913. Do not share it."), Some("482913".into()));
        assert_eq!(find_code("G-482913 is your Google verification code"), None); // (glued to a dash: not safe to guess)
        assert_eq!(find_code("Kode OTP: 5521 berlaku 5 menit"), Some("5521".into()));
        assert_eq!(find_code("123456 is your login code"), Some("123456".into()));
        assert_eq!(find_code("Use 7788 to sign in"), Some("7788".into()));
    }

    #[test]
    fn it_leaves_other_numbers_alone() {
        assert_eq!(find_code("Dinner at 19:30, bring 2000 dollars"), None, "no word about a code");
        assert_eq!(find_code("Your code is ready. Total: 1234.56"), None, "a price");
        assert_eq!(find_code("Your PIN changed on 12/05/2024"), None, "a date");
        assert_eq!(find_code("Call +62 8123456789 for the code"), None, "too long");
        assert_eq!(find_code("Security alert: new sign in"), None, "no digits");
    }

    #[test]
    fn it_prefers_the_code_over_a_year() {
        assert_eq!(find_code("In 2025 your code is 664201"), Some("664201".into()));
    }
}
