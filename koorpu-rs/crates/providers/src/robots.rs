//! Robots gate for the Rust engine (D-A4, implemented 2026-12-11).
//!
//! Mirrors TS `packages/core/src/robots.ts` semantics: only `*` groups
//! apply, longest match wins, equal specificity resolves to Disallow
//! (caution over Google's Allow tie-break), policies cached per origin
//! for 1h, and an unreadable/unreachable policy is a refusal — never a
//! stale permission. The gate sits in `send_public_with_retry`, the one
//! helper every provider fetch flows through, so no board can bypass it.

use reqwest::Client;
use std::collections::HashMap;

use super::gated_get;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const ROBOTS_TTL: Duration = Duration::from_secs(3600);
const MAX_ROBOTS_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RobotsRules {
    pub allow: Vec<String>,
    pub disallow: Vec<String>,
}

/// Parse the `*` groups out of a robots.txt (RFC 9309), TS semantics:
/// blank lines don't end a group; a directive before any User-agent is
/// attributed to `*`; empty or non-`/`/`*`-prefixed patterns are skipped.
pub fn parse_robots(text: &str) -> RobotsRules {
    let mut rules = RobotsRules::default();
    let mut has_agent = false;
    let mut saw_rule = false;
    let mut applies = false;
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let Some((field_raw, value)) = line.split_once(':') else { continue };
        let field = field_raw.trim().to_lowercase();
        let value = value.trim();
        match field.as_str() {
            "sitemap" => continue,
            "user-agent" => {
                if saw_rule {
                    saw_rule = false;
                    applies = false;
                }
                has_agent = true;
                if value == "*" {
                    applies = true;
                }
            }
            "allow" | "disallow" => {
                saw_rule = true;
                if !has_agent {
                    applies = true;
                }
                if !applies || value.is_empty() || !(value.starts_with('/') || value.starts_with('*')) {
                    continue;
                }
                if field == "allow" {
                    rules.allow.push(value.to_string());
                } else {
                    rules.disallow.push(value.to_string());
                }
            }
            _ => continue,
        }
    }
    rules
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn specificity(pattern: &str) -> usize {
    percent_decode(pattern).trim_end_matches('$').chars().count()
}

/// RFC 9309 §2.2.2 matching: `*` any sequence, trailing `$` anchors.
fn pattern_matches(pattern: &str, path: &str) -> bool {
    let decoded = percent_decode(pattern);
    let anchored = decoded.ends_with('$');
    let body = if anchored { &decoded[..decoded.len() - 1] } else { &decoded[..] };
    // parts split on '*'; match sequentially like a glob prefix match.
    let mut rest = path;
    let mut parts = body.split('*');
    let first = parts.next().unwrap_or("");
    if !rest.starts_with(first) {
        return false;
    }
    rest = &rest[first.len()..];
    let tail: Vec<&str> = parts.collect();
    if tail.is_empty() {
        return !anchored || rest.is_empty();
    }
    for (idx, part) in tail.iter().enumerate() {
        let is_last = idx == tail.len() - 1;
        if is_last && anchored {
            return rest.ends_with(part);
        }
        match rest.find(part) {
            Some(pos) => rest = &rest[pos + part.len()..],
            None => return false,
        }
    }
    true
}

/// Longest match wins; equal specificity resolves to Disallow.
pub fn is_allowed_by(rules: &RobotsRules, target: &str) -> bool {
    let path = percent_decode(target);
    let mut allowed_at: Option<usize> = None;
    let mut denied_at: Option<usize> = None;
    for p in &rules.allow {
        if pattern_matches(p, &path) {
            allowed_at = Some(allowed_at.map_or(specificity(p), |a| a.max(specificity(p))));
        }
    }
    for p in &rules.disallow {
        if pattern_matches(p, &path) {
            denied_at = Some(denied_at.map_or(specificity(p), |a| a.max(specificity(p))));
        }
    }
    match denied_at {
        None => true,
        Some(d) => allowed_at.map(|a| a > d).unwrap_or(false),
    }
}

const DIRECTIVES: &[&str] = &["user-agent", "allow", "disallow", "sitemap", "crawl-delay", "host"];

pub fn looks_like_robots(text: &str) -> bool {
    if text.trim().is_empty() {
        return true; // empty body is a valid allow-all (RFC 9309)
    }
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim().to_lowercase();
        if let Some((field, _)) = line.split_once(':') {
            if DIRECTIVES.contains(&field.trim()) {
                return true;
            }
        }
    }
    false
}

const MAX_ROBOTS_CACHE_ENTRIES: usize = 256;

fn cache() -> &'static Mutex<HashMap<String, (Instant, RobotsRules)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (Instant, RobotsRules)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn origin_of(url: &url::Url) -> String {
    match url.port() {
        Some(port) => format!("{}://{}:{port}", url.scheme(), url.host_str().unwrap_or("")),
        None => format!("{}://{}", url.scheme(), url.host_str().unwrap_or("")),
    }
}

/// May `raw_url` be fetched? Err (with a `robots …` message) means no:
/// disallowed by policy, or policy could not be read (never cached then).
pub async fn check_robots(_client: &Client, raw_url: &str) -> Result<(), String> {
    let url = url::Url::parse(raw_url).map_err(|e| format!("robots-unparseable-url:{e}"))?;
    let origin = origin_of(&url);
    let target = {
        let mut t = url.path().to_string();
        if t.is_empty() {
            t.push('/');
        }
        if let Some(q) = url.query() {
            t.push('?');
            t.push_str(q);
        }
        t
    };

    let fresh = {
        // Poison recovery: a prior panic must not cascade into every fetch.
        let map = cache().lock().unwrap_or_else(|e| e.into_inner());
        map.get(&origin).and_then(|(at, rules)| {
            if at.elapsed() < ROBOTS_TTL {
                Some(rules.clone())
            } else {
                None
            }
        })
    };
    let rules = match fresh {
        Some(r) => r,
        None => {
            let robots_url = format!("{origin}/robots.txt");
            // Phase G+: robots fetch goes through the same DNS-gated,
            // IP-pinned, manually-followed transport as every other fetch.
            let mut resp = gated_get(&robots_url, Duration::from_secs(10))
                .await
                .map_err(|e| format!("robots-unreachable:{e}"))?;
            let status = resp.status().as_u16();
            let rules = if status == 404 || status == 410 {
                RobotsRules::default()
            } else if status != 200 {
                return Err(format!("robots-unreachable:HTTP {status}"));
            } else {
                let mut body: Vec<u8> = Vec::new();
                while body.len() < MAX_ROBOTS_BYTES {
                    match resp.chunk().await {
                        Ok(Some(bytes)) => {
                            let remaining = MAX_ROBOTS_BYTES - body.len();
                            let take = bytes.len().min(remaining);
                            body.extend_from_slice(&bytes[..take]);
                        }
                        _ => break,
                    }
                }
                let text = String::from_utf8_lossy(&body).into_owned();
                if !looks_like_robots(&text) {
                    return Err("robots-unreadable".to_string());
                }
                parse_robots(&text)
            };
            {
                let mut map = cache().lock().unwrap_or_else(|e| e.into_inner());
                if map.len() >= MAX_ROBOTS_CACHE_ENTRIES {
                    map.retain(|_, (at, _)| at.elapsed() < ROBOTS_TTL);
                }
                if map.len() >= MAX_ROBOTS_CACHE_ENTRIES {
                    if let Some(oldest_key) = map
                        .iter()
                        .min_by_key(|(_, (at, _))| *at)
                        .map(|(k, _)| k.clone())
                    {
                        map.remove(&oldest_key);
                    }
                }
                map.insert(origin.clone(), (Instant::now(), rules.clone()));
            }
            rules
        }
    };

    if is_allowed_by(&rules, &target) {
        Ok(())
    } else {
        Err(format!("robots disallow: {raw_url}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowed(body: &str, path: &str) -> bool {
        is_allowed_by(&parse_robots(body), path)
    }

    #[test]
    fn mirrors_ts_fixture_semantics() {
        // blank lines inside a record do not end it
        assert!(!allowed("User-agent: *\n\n\nAllow: /\n\nDisallow: /cs/\n", "/cs/"));
        assert!(allowed("User-agent: *\nAllow: /\nDisallow: /cs/\n", "/careers/"));
        // longest match wins over file order
        assert!(!allowed("User-agent: *\nAllow: /\nDisallow: /cs/\n", "/cs/deep/page"));
        // longer Allow unblocks a root Disallow; the rest still applies
        assert!(allowed("User-agent: *\nDisallow: /\nAllow: /jobs/\n", "/jobs/x"));
        assert!(!allowed("User-agent: *\nDisallow: /\nAllow: /jobs/\n", "/other"));
        // equal specificity: Disallow wins either order (cautious tie-break)
        assert!(!allowed("User-agent: *\nDisallow: /a\nAllow: /a\n", "/a"));
        assert!(!allowed("User-agent: *\nAllow: /a\nDisallow: /a\n", "/a"));
        // wildcard prefix covers the query string
        assert!(!allowed("User-agent: *\nDisallow: /search*\n", "/search?q=x"));
        // $ anchor: matches extension exactly, not longer URLs
        assert!(!allowed("User-agent: *\nDisallow: /*.pdf$\n", "/a/b.pdf"));
        assert!(allowed("User-agent: *\nDisallow: /*.pdf$\n", "/a/b.pdfx"));
    }

    #[test]
    fn percent_decode_handles_non_ascii_without_panicking() {
        assert_eq!(percent_decode("%aé"), "%aé");
        assert_eq!(percent_decode("/jobs/%2F1"), "/jobs//1");
    }

    #[test]
    fn named_agents_are_ignored_and_orphans_attributed_to_star() {
        assert!(allowed("User-agent: BadBot\nDisallow: /\n", "/anything"));
        assert!(!allowed("Disallow: /admin/\n", "/admin/panel"));
        assert!(allowed("User-agent: *\nDisallow:\n", "/everything")); // empty = allow all
    }

    #[test]
    fn looks_like_robots_distinguishes_error_pages() {
        assert!(looks_like_robots(""));
        assert!(looks_like_robots("User-agent: *\nDisallow: /x\n"));
        assert!(!looks_like_robots("<html><head><title>404</title></head></html>"));
    }

    #[tokio::test]
    async fn unreachable_policy_denies() {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        let err = check_robots(&client, "http://127.0.0.1:9/jobs").await.unwrap_err();
        assert!(err.starts_with("robots-unreachable"), "{err}");
    }
}
