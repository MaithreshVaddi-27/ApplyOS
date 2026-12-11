//! Unified ATS & job-board providers (native Rust + external `--format json` portal bridge).

pub mod ats;
pub mod boards;
pub mod enterprise;
pub mod robots;

pub use robots::check_robots;

/// All 16 native providers matching `applyos/packages/provider/registry.yaml`.
pub const SUPPORTED_NATIVE_BOARDS: &[&str] = &[
    "remoteok",
    "remotive",
    "freehire",
    "unstop",
    "weworkremotely",
    "arbeitnow",
    "greenhouse",
    "lever",
    "smartrecruiters",
    "workday",
    "amazon",
    "ashby",
    "salesforce",
    "eightfold",
    "darwinbox",
    "keka",
];

use anyhow::Result;
use applyos_core::{any_disallowed_ip, classify_liveness, validate_public_url, LivenessResult};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;

pub const CANONICAL_USER_AGENT: &str = "ApplyOS/1.0 (personal job search CLI; polite rate-limited requests)";
const MAX_HTTP_BODY_BYTES: usize = 8 * 1024 * 1024;
const MAX_HTTP_ATTEMPTS: usize = 3;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProviderRow {
    pub id: String,
    pub title: String,
    pub company: String,
    /// Honest `None` when the board omits a location (never `""` or `"Unknown"`).
    pub location: Option<String>,
    /// ISO `YYYY-MM-DD`, or `None`.
    pub date: Option<String>,
    pub url: String,
    pub portal: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostingDetail {
    pub row: ProviderRow,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PluginEnvelope {
    pub results: Vec<PluginRawRow>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PluginRawRow {
    pub id: String,
    pub title: String,
    pub company: String,
    pub location: Option<String>,
    pub date: Option<String>,
    pub url: String,
}

/// Shared polite HTTP client enforcing timeouts, redirect hop caps, and SSRF checks on every redirect.
pub fn build_http_client() -> Result<Client> {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("too many HTTP redirects");
        }
        if let Err(reason) = validate_public_url(attempt.url().as_str()) {
            return attempt.error(format!("blocked SSRF redirect target: {reason}"));
        }
        attempt.follow()
    });
    Ok(Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(policy)
        .user_agent(CANONICAL_USER_AGENT)
        .build()?)
}

/// Phase G SSRF DNS gate: a public hostname must not resolve into
/// private/metadata address space. Literal-IP hosts skip resolution (already
/// validated). Resolution failure is fail-closed. Residual (documented):
/// redirect hops are string-validated only (the redirect policy is sync), and
/// a rebinding resolver could swap answers between this check and connect.
pub async fn dns_gate(raw_url: &str) -> std::result::Result<(), String> {
    let u = validate_public_url(raw_url)?;
    let host = u.host_str().ok_or_else(|| "missing hostname".to_string())?;
    if host.parse::<std::net::IpAddr>().is_ok() {
        return Ok(());
    }
    let host_clean = host.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = u.port().unwrap_or(if u.scheme() == "https" { 443 } else { 80 });
    let resolved = tokio::time::timeout(
        Duration::from_secs(5),
        tokio::net::lookup_host((host_clean.as_str(), port)),
    )
    .await
    .map_err(|_| format!("blocked SSRF dns-gate: lookup timed out for {host}"))?
    .map_err(|e| format!("blocked SSRF dns-gate: lookup failed for {host} ({e})"))?;
    let ips: Vec<std::net::IpAddr> = resolved.map(|a| a.ip()).collect();
    if ips.is_empty() {
        return Err(format!("blocked SSRF dns-gate: no addresses for {host}"));
    }
    if any_disallowed_ip(&ips) {
        return Err(format!("blocked SSRF dns-gate: {host} resolves to a private/metadata IP"));
    }
    Ok(())
}

/// Phase 1.3 zero-token liveness probe (Rust mirror of TS `checkLiveness`):
/// one bounded GET (10 s, SSRF-validated incl. redirects via the shared
/// client policy), body snippet capped at 8 KiB. Never errors — every
/// failure mode is a `could-not-tell` observation.
pub async fn check_liveness(client: &Client, raw_url: &str) -> LivenessResult {
    let valid = match validate_public_url(raw_url) {
        Ok(u) => u,
        Err(e) => {
            return classify_liveness(raw_url, None, None, None, Some(&e));
        }
    };
    if let Err(e) = dns_gate(raw_url).await {
        return classify_liveness(raw_url, None, None, None, Some(&e));
    }
    match client.get(valid).send().await {
        Ok(mut resp) => {
            let status = resp.status().as_u16();
            let final_url = resp.url().to_string();
            let mut snippet = Vec::new();
            while snippet.len() < 8000 {
                match resp.chunk().await {
                    Ok(Some(bytes)) => snippet.extend_from_slice(&bytes),
                    _ => break,
                }
            }
            snippet.truncate(8000);
            let body = String::from_utf8_lossy(&snippet).into_owned();
            classify_liveness(raw_url, Some(&final_url), Some(status), Some(&body), None)
        }
        Err(e) => classify_liveness(raw_url, None, None, None, Some(&e.to_string())),
    }
}

/// Client for liveness probes: same SSRF redirect policy, 10 s timeout.
pub fn build_liveness_client() -> Result<Client> {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("too many HTTP redirects");
        }
        if let Err(reason) = validate_public_url(attempt.url().as_str()) {
            return attempt.error(format!("blocked SSRF redirect target: {reason}"));
        }
        attempt.follow()
    });
    Ok(Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(policy)
        .user_agent(CANONICAL_USER_AGENT)
        .build()?)
}

async fn read_body_limited(resp: reqwest::Response, raw_url: &str) -> Result<String> {
    if let Some(len) = resp.content_length() {
        if len as usize > MAX_HTTP_BODY_BYTES {
            anyhow::bail!("response too large ({len} bytes) from {raw_url}");
        }
    }
    let bytes = resp.bytes().await?;
    if bytes.len() > MAX_HTTP_BODY_BYTES {
        anyhow::bail!("response exceeded {MAX_HTTP_BODY_BYTES} byte cap from {raw_url}");
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

async fn send_public_with_retry<F>(client: &Client, raw_url: &str, mut build: F) -> Result<String>
where
    F: FnMut(&Client, reqwest::Url) -> reqwest::RequestBuilder,
{
    // Phase G: DNS must not resolve this host into private/metadata space.
    // Runs before robots so even the robots.txt fetch is gated.
    dns_gate(raw_url).await.map_err(|e| anyhow::anyhow!(e))?;
    // Robots gate (D-A4): every provider fetch policy-checks its origin
    // first; a denial surfaces as this board's error/warning, never a fetch.
    check_robots(client, raw_url).await.map_err(|e| anyhow::anyhow!(e))?;
    let mut backoff_ms = 250u64;
    for attempt in 0..MAX_HTTP_ATTEMPTS {
        let valid = validate_public_url(raw_url).map_err(|e| anyhow::anyhow!(e))?;
        let resp = build(client, valid).send().await;
        match resp {
            Ok(r) => {
                let status = r.status();
                if status.is_success() {
                    return read_body_limited(r, raw_url).await;
                }
                let retryable = status.as_u16() == 429 || status.is_server_error();
                if !retryable || attempt + 1 == MAX_HTTP_ATTEMPTS {
                    anyhow::bail!("HTTP {status} from {raw_url}");
                }
                let wait_ms = r
                    .headers()
                    .get(reqwest::header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .map(|secs| secs.saturating_mul(1000).min(5_000))
                    .unwrap_or(backoff_ms);
                tokio::time::sleep(Duration::from_millis(wait_ms)).await;
            }
            Err(e) if attempt + 1 < MAX_HTTP_ATTEMPTS => {
                let _ = e;
                tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
            }
            Err(e) => return Err(e.into()),
        }
        backoff_ms = (backoff_ms * 2).min(2_000);
    }
    anyhow::bail!("request failed after {MAX_HTTP_ATTEMPTS} attempts: {raw_url}")
}

/// SSRF-checked HTTP GET returning raw response text with bounded size and retry/backoff on 429/5xx.
pub async fn fetch_public_json_text(client: &Client, raw_url: &str) -> Result<String> {
    send_public_with_retry(client, raw_url, |c, u| c.get(u)).await
}

/// SSRF-checked HTTP POST returning raw response text with bounded size and retry/backoff on 429/5xx.
pub async fn post_public_json_text(
    client: &Client,
    raw_url: &str,
    json_body: &str,
    referer: Option<&str>,
) -> Result<String> {
    let body_owned = json_body.to_string();
    let ref_owned = referer.map(ToString::to_string);
    send_public_with_retry(client, raw_url, move |c, u| {
        let mut req = c
            .post(u)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json");
        if let Some(ref r) = ref_owned {
            req = req.header("Referer", r);
        }
        req.body(body_owned.clone())
    })
    .await
}

/// Validate a subdomain label (`[a-zA-Z0-9-]+`) to block host/path spoofing in interpolated URLs.
pub fn validate_subdomain_slug(raw: &str) -> Result<&str> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 63
        || !trimmed.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        anyhow::bail!("invalid host subdomain slug '{raw}'");
    }
    Ok(trimmed)
}

/// Percent-encode one query or URL path segment safely.
pub fn encode_path_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// UTF-8-safe case-insensitive ASCII search operating directly on byte slices of identical length.
pub fn find_ascii_ci(haystack: &str, needle_ascii: &str) -> Option<usize> {
    let hb = haystack.as_bytes();
    let nb = needle_ascii.as_bytes();
    if nb.is_empty() || hb.len() < nb.len() {
        return None;
    }
    hb.windows(nb.len())
        .position(|w| w.eq_ignore_ascii_case(nb))
        .filter(|&pos| haystack.is_char_boundary(pos))
}

/// Normalize blank strings to `None` so absent locations never appear as `""`.
pub fn clean_opt_text(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim).filter(|s| !s.is_empty()).map(ToString::to_string)
}

/// Extract ISO `YYYY-MM-DD` prefix safely without slicing mid-UTF-8 characters.
pub fn iso_date_prefix(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    let head = s.get(..10)?;
    let b = head.as_bytes();
    if b[4] == b'-'
        && b[7] == b'-'
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
    {
        Some(head.to_string())
    } else {
        None
    }
}

/// Case-insensitive substring match against one or more candidate text fields.
pub fn matches_query(fields: &[&str], query: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || fields.iter().any(|f| f.to_lowercase().contains(&q))
}

/// Decode common HTML entities once (never double-decodes `&amp;amp;`).
pub fn decode_html_entities(raw: &str) -> String {
    raw.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&amp;", "&")
}

/// Decode entities FIRST, remove script/style blocks, and strip tags cleanly (ATS/HTML bodies).
pub fn strip_ats_html(html: &str) -> String {
    let no_blocks = strip_script_and_style(html);
    let decoded = decode_html_entities(&no_blocks);
    strip_tags_only(&strip_script_and_style(&decoded))
}

/// Remove `<script>/<style>` blocks and HTML tags BEFORE decoding entities once (WWR RSS rule).
pub fn strip_tags_then_decode(html: &str) -> String {
    let no_blocks = strip_script_and_style(html);
    let stripped = strip_tags_only(&no_blocks);
    decode_html_entities(&stripped)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_script_and_style(mut html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    while !html.is_empty() {
        let s_pos = find_ascii_ci(html, "<script");
        let y_pos = find_ascii_ci(html, "<style");
        let next = match (s_pos, y_pos) {
            (Some(a), Some(b)) => Some((a.min(b), if a <= b { "</script>" } else { "</style>" })),
            (Some(a), None) => Some((a, "</script>")),
            (None, Some(b)) => Some((b, "</style>")),
            (None, None) => None,
        };
        let Some((start, close_tag)) = next else {
            out.push_str(html);
            break;
        };
        out.push_str(&html[..start]);
        if let Some(end_rel) = find_ascii_ci(&html[start..], close_tag) {
            html = &html[start + end_rel + close_tag.len()..];
            out.push(' ');
        } else {
            break;
        }
    }
    out
}

fn strip_tags_only(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Execute any `.agents/skills/<portal>-search/cli/src/cli.ts --format json` plugin.
pub async fn run_external_portal_plugin(
    cli_path: &Path,
    portal_name: &str,
    query: &str,
    limit: usize,
) -> Result<Vec<ProviderRow>> {
    let out = Command::new("bun")
        .arg("run")
        .arg(cli_path)
        .arg("search")
        .arg("--query")
        .arg(query)
        .arg("--limit")
        .arg(limit.to_string())
        .arg("--format")
        .arg("json")
        .output()
        .await?;

    if !out.status.success() {
        anyhow::bail!(
            "portal plugin {} failed: {}",
            cli_path.display(),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let parsed: PluginEnvelope = serde_json::from_slice(&out.stdout)?;
    Ok(parsed
        .results
        .into_iter()
        .map(|r| ProviderRow {
            id: r.id,
            title: r.title,
            company: r.company,
            location: clean_opt_text(r.location.as_deref()),
            date: iso_date_prefix(r.date.as_deref()),
            url: r.url,
            portal: portal_name.to_string(),
            description: None,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardens_script_stripping_utf8_dates_and_slugs() {
        let html = "<div>Hello</div><script>alert('xss')</script><style>body{color:red}</style><p>Rust</p>";
        assert_eq!(strip_ats_html(html), "Hello Rust");
        assert_eq!(iso_date_prefix(Some("₹₹₹₹2026-12-01")), None);
        assert_eq!(iso_date_prefix(Some("2026-12-06T00:00:00Z")), Some("2026-12-06".into()));
        assert!(validate_subdomain_slug("acme-in").is_ok());
        assert!(validate_subdomain_slug("acme.evil.com/x").is_err());
    }

    #[tokio::test]
    async fn dns_gate_fails_closed_and_skips_literal_ips() {
        // Literal public IP: no resolution needed, already string-validated.
        assert!(dns_gate("https://93.184.216.34/jobs").await.is_ok());
        // Literal private IP: rejected by string validation before DNS.
        assert!(dns_gate("http://127.0.0.1/admin").await.is_err());
        // Unresolvable reserved TLD: fail-closed, never silently allowed.
        assert!(dns_gate("https://nonexistent.invalid/jobs").await.is_err());
        // Loopback-rebinding hostname: blocked whether DNS resolves it to
        // 127.0.0.1 (gate) or fails outright (fail-closed) — either way Err.
        assert!(dns_gate("http://127.0.0.1.nip.io/jobs").await.is_err());
        // And liveness surfaces the gate as could-not-tell, not a fetch.
        let client = build_liveness_client().expect("client");
        let r = check_liveness(&client, "https://nonexistent.invalid/jobs").await;
        assert_eq!(r.status.as_str(), "could-not-tell");
        assert!(r.reason.contains("dns-gate"), "{}", r.reason);
    }

    #[tokio::test]
    async fn liveness_refuses_private_hosts_without_fetching() {
        let client = build_liveness_client().expect("client");
        for url in ["http://127.0.0.1:8080/admin", "http://169.254.169.254/latest/meta-data"] {
            let r = check_liveness(&client, url).await;
            assert_eq!(r.status.as_str(), "could-not-tell", "{url}");
            assert!(r.reason.contains("fetch failed"), "{url}: {}", r.reason);
        }
        let bad = check_liveness(&client, "not a url").await;
        assert_eq!(bad.status.as_str(), "could-not-tell");
    }
}
