//! Deterministic local-only PII scrubber & restorer.
//!
//! Replaces emails, phone numbers, and optional user-supplied sensitive tokens with
//! reversible placeholders (`[EMAIL_1]`, `[PHONE_1]`, `[TOKEN_1]`) so users can
//! share logs, drafts, or bug reports without leaking personal contact details.
//!
//! Adapted in concept from career-ops `pii-workspace.mjs` (MIT).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PiiMap {
    /// placeholder -> original value
    pub mappings: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScrubResult {
    pub scrubbed: String,
    pub replacements: usize,
    pub map: PiiMap,
}

fn is_email_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-' | '%')
}

fn extract_emails(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'@' {
            let mut start = i;
            while start > 0 && is_email_char(bytes[start - 1] as char) {
                start -= 1;
            }
            let mut end = i + 1;
            while end < bytes.len() && (is_email_char(bytes[end] as char) || bytes[end] == b'-') {
                end += 1;
            }
            let candidate = text[start..end].trim_matches('.');
            if let Some((local, domain)) = candidate.split_once('@') {
                if !local.is_empty()
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
                    && domain.len() >= 4
                    && !found.contains(&candidate.to_string())
                {
                    found.push(candidate.to_string());
                }
            }
            i = end;
        } else {
            i += 1;
        }
    }
    found
}

fn is_iso_date_like(raw: &str) -> bool {
    let b = raw.as_bytes();
    // YYYY-MM-DD or YYYY-MM-DD HH...
    b.len() >= 10
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
}

fn next_free_placeholder(text: &str, map: &PiiMap, prefix: &str, start_idx: usize) -> String {
    let mut n = start_idx.max(1);
    loop {
        let candidate = format!("[{prefix}_{n}]");
        if !text.contains(&candidate) && !map.mappings.contains_key(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

fn extract_phones(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut idx = 0usize;
    while idx < chars.len() {
        let (byte_start, ch) = chars[idx];
        if ch == '+' || ch.is_ascii_digit() {
            let mut end_idx = idx + 1;
            while end_idx < chars.len() {
                let c = chars[end_idx].1;
                if c.is_ascii_digit() || matches!(c, ' ' | '-' | '(' | ')' | '.') {
                    end_idx += 1;
                } else {
                    break;
                }
            }
            let byte_end = if end_idx < chars.len() {
                chars[end_idx].0
            } else {
                text.len()
            };
            let raw = text[byte_start..byte_end].trim_end_matches([' ', '-', '.']);
            let digit_count = raw.chars().filter(|c| c.is_ascii_digit()).count();
            let has_sep = raw.contains('+') || raw.contains('-') || raw.contains(' ') || raw.contains('(');
            // Require >=10 digits (and <=15 per E.164) and at least one phone separator
            // or leading '+' so bare IDs/timestamps/ISO dates are not falsely scrubbed.
            if (10..=15).contains(&digit_count)
                && has_sep
                && !is_iso_date_like(raw)
                && !found.contains(&raw.to_string())
            {
                found.push(raw.to_string());
            }
            idx = end_idx;
        } else {
            idx += 1;
        }
    }
    found
}

/// Scrub emails, phone numbers, and optional exact sensitive tokens.
pub fn scrub_pii(input: &str, custom_tokens: &[String]) -> ScrubResult {
    let mut out = input.to_string();
    let mut map = PiiMap::default();
    let mut replacements = 0usize;

    for (idx, token) in custom_tokens.iter().filter(|t| !t.trim().is_empty()).enumerate() {
        if out.contains(token.as_str()) {
            let placeholder = next_free_placeholder(&out, &map, "TOKEN", idx + 1);
            let count = out.matches(token.as_str()).count();
            out = out.replace(token.as_str(), &placeholder);
            map.mappings.insert(placeholder, token.clone());
            replacements += count;
        }
    }

    for (idx, email) in extract_emails(&out).into_iter().enumerate() {
        let placeholder = next_free_placeholder(&out, &map, "EMAIL", idx + 1);
        let count = out.matches(&email).count();
        out = out.replace(&email, &placeholder);
        map.mappings.insert(placeholder, email);
        replacements += count;
    }

    for (idx, phone) in extract_phones(&out).into_iter().enumerate() {
        let placeholder = next_free_placeholder(&out, &map, "PHONE", idx + 1);
        let count = out.matches(&phone).count();
        out = out.replace(&phone, &placeholder);
        map.mappings.insert(placeholder, phone);
        replacements += count;
    }

    ScrubResult {
        scrubbed: out,
        replacements,
        map,
    }
}

/// Restore placeholders back to their original values using a local `PiiMap`.
pub fn restore_pii(scrubbed: &str, map: &PiiMap) -> String {
    let mut out = scrubbed.to_string();
    for (placeholder, original) in &map.mappings {
        out = out.replace(placeholder, original);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_emails_phones_and_tokens() {
        let input = "Contact Jane Doe at jane.doe@example.org or +91 98765-43210. Alt: jane.doe@example.org";
        let res = scrub_pii(input, &["Jane Doe".to_string()]);
        assert!(!res.scrubbed.contains("jane.doe@example.org"));
        assert!(!res.scrubbed.contains("+91 98765-43210"));
        assert!(!res.scrubbed.contains("Jane Doe"));
        assert_eq!(res.map.mappings.len(), 3);
        let restored = restore_pii(&res.scrubbed, &res.map);
        assert_eq!(restored, input);
    }

    #[test]
    fn leaves_clean_text_and_bare_ids_untouched() {
        let input = "Applied to Backend Engineer (req 2026122012) at Acme Corp on 2026-12-20 1230.";
        let res = scrub_pii(input, &[]);
        assert_eq!(res.scrubbed, input);
        assert_eq!(res.replacements, 0);
    }

    #[test]
    fn avoids_placeholder_collisions_with_literal_markers() {
        let input = "Literal [EMAIL_1] alongside real user@example.org";
        let res = scrub_pii(input, &[]);
        assert!(res.scrubbed.contains("[EMAIL_1]"));
        assert!(res.scrubbed.contains("[EMAIL_2]"));
        assert!(!res.scrubbed.contains("user@example.org"));
        assert_eq!(restore_pii(&res.scrubbed, &res.map), input);
    }
}
