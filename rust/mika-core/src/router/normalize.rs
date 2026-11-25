//! Transcript normalization for deterministic routing (`docs/10-execution-loop.md` §2).

const FILLER_PREFIXES: &[&str] = &[
    "hey mika",
    "ok mika",
    "okay mika",
    "hi mika",
    "mika",
    "please",
    "can you please",
    "could you please",
    "would you please",
    "can you",
    "could you",
    "would you",
    "will you",
];

const FILLER_SUFFIXES: &[&str] = &["please", "thanks", "thank you", "now"];

/// Normalizes a spoken or typed command for fast-path and macro matching.
///
/// Lowercases, trims, strips polite fillers and wake-word prefixes, collapses
/// whitespace, and expands common spoken numbers (`zero`..`hundred`).
pub fn normalize(raw: &str) -> String {
    let mut s = raw.trim().to_lowercase();
    // Strip trailing punctuation like '.', '?', '!'
    s = s.trim_end_matches(['.', '?', '!', ',']).trim().to_string();

    // Collapse internal whitespace.
    let collapsed: Vec<&str> = s.split_whitespace().collect();
    s = collapsed.join(" ");

    // Repeatedly strip leading fillers (e.g., "hey mika please ...").
    loop {
        let mut changed = false;
        for prefix in FILLER_PREFIXES {
            if s == *prefix {
                return String::new();
            }
            if let Some(rest) = s.strip_prefix(prefix) {
                if rest.starts_with(' ') || rest.starts_with(',') {
                    s = rest.trim_start_matches([',', ' ']).to_string();
                    changed = true;
                    break;
                }
            }
        }
        if !changed {
            break;
        }
    }

    // Strip trailing fillers.
    loop {
        let mut changed = false;
        for suffix in FILLER_SUFFIXES {
            if let Some(rest) = s.strip_suffix(suffix) {
                if rest.ends_with(' ') || rest.ends_with(',') {
                    s = rest.trim_end_matches([',', ' ']).to_string();
                    changed = true;
                    break;
                }
            }
        }
        if !changed {
            break;
        }
    }

    expand_spoken_numbers(&s)
}

fn expand_spoken_numbers(input: &str) -> String {
    let tokens: Vec<&str> = input.split_whitespace().collect();
    let mut out = Vec::with_capacity(tokens.len());
    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i].trim_end_matches('%');
        let had_pct = tokens[i].ends_with('%');
        if let Some(n) = word_to_number(tok) {
            // Handle compound like "forty two" -> 42.
            if n >= 20 && n % 10 == 0 && i + 1 < tokens.len() {
                let next_tok = tokens[i + 1].trim_end_matches('%');
                if let Some(unit) = word_to_number(next_tok) {
                    if (1..=9).contains(&unit) {
                        let pct = if tokens[i + 1].ends_with('%') {
                            "%"
                        } else {
                            ""
                        };
                        out.push(format!("{}{}", n + unit, pct));
                        i += 2;
                        continue;
                    }
                }
            }
            let pct = if had_pct { "%" } else { "" };
            out.push(format!("{n}{pct}"));
        } else {
            out.push(tokens[i].to_string());
        }
        i += 1;
    }
    out.join(" ")
}

fn word_to_number(w: &str) -> Option<u32> {
    match w {
        "zero" => Some(0),
        "one" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
        "eight" => Some(8),
        "nine" => Some(9),
        "ten" => Some(10),
        "eleven" => Some(11),
        "twelve" => Some(12),
        "thirteen" => Some(13),
        "fourteen" => Some(14),
        "fifteen" => Some(15),
        "sixteen" => Some(16),
        "seventeen" => Some(17),
        "eighteen" => Some(18),
        "nineteen" => Some(19),
        "twenty" => Some(20),
        "thirty" => Some(30),
        "forty" => Some(40),
        "fifty" => Some(50),
        "sixty" => Some(60),
        "seventy" => Some(70),
        "eighty" => Some(80),
        "ninety" => Some(90),
        "hundred" => Some(100),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_wake_phrase_and_fillers() {
        assert_eq!(
            normalize("  Hey Mika, can you please open Settings?! "),
            "open settings"
        );
        assert_eq!(normalize("OK Mika, go back please."), "go back");
    }

    #[test]
    fn expands_spoken_numbers() {
        assert_eq!(
            normalize("Set brightness to forty two"),
            "set brightness to 42"
        );
        assert_eq!(normalize("brightness fifty"), "brightness 50");
    }
}
