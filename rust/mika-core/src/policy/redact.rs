//! Redaction helpers for traces and UI summaries (`docs/10` §7, `docs/14`).

/// Redacts 4–8 digit OTP-like numeric sequences when `redact_text` is enabled.
pub fn redact_text_for_trace(input: &str, redact_text: bool) -> String {
    if !redact_text {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut chars = input.char_indices().peekable();
    while let Some((idx, ch)) = chars.next() {
        if ch.is_ascii_digit() {
            let start = idx;
            let mut end = idx + ch.len_utf8();
            let mut digit_count = 1usize;
            while let Some(&(next_idx, next_ch)) = chars.peek() {
                if next_ch.is_ascii_digit() {
                    end = next_idx + next_ch.len_utf8();
                    digit_count += 1;
                    chars.next();
                } else {
                    break;
                }
            }
            if (4..=8).contains(&digit_count) {
                out.push_str("[REDACTED_CODE]");
            } else {
                out.push_str(&input[start..end]);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_four_to_eight_digit_codes() {
        assert_eq!(
            redact_text_for_trace("Your OTP is 482910 for login", true),
            "Your OTP is [REDACTED_CODE] for login"
        );
        assert_eq!(
            redact_text_for_trace("Code 1234", true),
            "Code [REDACTED_CODE]"
        );
        assert_eq!(redact_text_for_trace("Step 2 of 3", true), "Step 2 of 3");
        assert_eq!(
            redact_text_for_trace("Your OTP is 482910", false),
            "Your OTP is 482910"
        );
    }
}
