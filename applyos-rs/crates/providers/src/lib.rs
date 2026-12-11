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
/// private/metadata address space. Returns the validated IPs so callers can
/// PIN the connection (`resolve_to_addrs`), closing the rebinding window
/// between check and connect. Literal-IP hosts return the literal.
/// Resolution failure is fail-closed.
pub async fn dns_gate(raw_url: &str) -> std::result::Result<Vec<std::net::IpAddr>, String> {
    let u = validate_public_url(raw_url)?;
    let host = u.host_str().ok_or_else(|| "missing hostname".to_string())?;
    if let Ok(ip) = host.trim_matches(|c| c == '[' || c == ']').parse::<std::net::IpAddr>() {
        return Ok(vec![ip]);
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
    Ok(ips)
}

enum SendFail {
    Blocked(String),
    Transport(String),
}

fn url_port(u: &reqwest::Url) -> u16 {
    u.port().unwrap_or(if u.scheme() == "https" { 443 } else { 80 })
}

fn host_clean(u: &reqwest::Url) -> String {
    u.host_str()
        .unwrap_or("")
        .trim_end_matches('.')
        .trim_matches(|c| c == '[' || c == ']')
        .to_string()
}

/// Per-hop pinned client: dials only the DNS-gated IPs for this host
/// (TLS still authenticates the URL hostname). Redirects are followed
/// manually by `gated_send`, never by reqwest's sync policy.
fn pinned_client(host: &str, ips: &[std::net::IpAddr], port: u16, timeout: Duration) -> Result<Client> {
    let addrs: Vec<std::net::SocketAddr> = ips.iter().map(|ip| std::net::SocketAddr::new(*ip, port)).collect();
    Ok(Client::builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(CANONICAL_USER_AGENT)
        .resolve_to_addrs(host, &addrs)
        .build()?)
}

/// 307/308 preserve method+body across a redirect; 301/302/303 downgrade to GET.
fn redirect_preserves_method(status: u16) -> bool {
    matches!(status, 307 | 308)
}

/// Pure hop decision: Some(next_url, preserved) to follow, None to return the
/// response as-is. String-validates the joined target; DNS gating happens in
/// the caller loop before connecting.
fn redirect_decision(
    status: u16,
    location: Option<&str>,
    current: &reqwest::Url,
    hop: usize,
) -> std::result::Result<Option<(reqwest::Url, bool)>, String> {
    if !matches!(status, 301 | 302 | 303 | 307 | 308) {
        return Ok(None);
    }
    let Some(loc) = location else { return Ok(None) };
    if hop >= 5 {
        return Err("too many HTTP redirects".to_string());
    }
    let joined = current.join(loc).map_err(|e| format!("bad redirect location: {e}"))?;
    let valid = validate_public_url(joined.as_str())?;
    Ok(Some((valid, redirect_preserves_method(status))))
}

/// Send one request, manually following redirects. Every hop (including the
/// first) is DNS-gated and IP-pinned, closing both the redirect-to-private
/// and check/connect rebinding holes. `as_get` starts true for GET builders;
/// POST builders pass false and are downgraded per redirect semantics.
async fn gated_send<F>(
    raw_url: &str,
    timeout: Duration,
    as_get: bool,
    mut build: F,
) -> std::result::Result<reqwest::Response, SendFail>
where
    F: FnMut(&Client, &reqwest::Url, bool) -> reqwest::RequestBuilder,
{
    let mut current = validate_public_url(raw_url).map_err(SendFail::Blocked)?;
    let mut as_get = as_get;
    for hop in 0..=5usize {
        let ips = dns_gate(current.as_str()).await.map_err(SendFail::Blocked)?;
        let client = pinned_client(&host_clean(&current), &ips, url_port(&current), timeout)
            .map_err(|e| SendFail::Transport(e.to_string()))?;
        let resp = build(&client, &current, as_get)
            .send()
            .await
            .map_err(|e| SendFail::Transport(e.to_string()))?;
        let status = resp.status().as_u16();
        let location = resp
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        match redirect_decision(status, location.as_deref(), &current, hop) {
            Ok(Some((next, preserved))) => {
                if !preserved {
                    as_get = true;
                }
                current = next;
            }
            Ok(None) => return Ok(resp),
            Err(e) => return Err(SendFail::Blocked(e)),
        }
    }
    Err(SendFail::Blocked("too many HTTP redirects".to_string()))
}

/// GET-only gated fetch used by the robots gate (same hop rules).
pub(crate) async fn gated_get(raw_url: &str, timeout: Duration) -> std::result::Result<reqwest::Response, String> {
    gated_send(raw_url, timeout, true, |c, u, _| c.get(u.clone()))
        .await
        .map_err(|f| match f {
            SendFail::Blocked(m) => m,
            SendFail::Transport(m) => m,
        })
}

/// Phase 1.3 zero-token liveness probe (Rust mirror of TS `checkLiveness`):
/// one bounded GET (10 s, DNS-gated + IP-pinned incl. every redirect hop),
/// body snippet capped at 8 KiB. Never errors — every failure mode is a
/// `could-not-tell` observation. The passed client is retained for API
/// compatibility; transport is built per-hop by `gated_send`.
pub async fn check_liveness(_client: &Client, raw_url: &str) -> LivenessResult {
    if let Err(e) = validate_public_url(raw_url) {
        return classify_liveness(raw_url, None, None, None, Some(&e));
    }
    match gated_send(raw_url, Duration::from_secs(10), true, |c, u, _| c.get(u.clone())).await {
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
        Err(SendFail::Blocked(m)) | Err(SendFail::Transport(m)) => {
            classify_liveness(raw_url, None, None, None, Some(&m))
        }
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

async fn send_public_with_retry<F>(client: &Client, raw_url: &str, initial_as_get: bool, mut build: F) -> Result<String>
where
    F: FnMut(&Client, &reqwest::Url, bool) -> reqwest::RequestBuilder,
{
    // Phase G: DNS must not resolve this host into private/metadata space.
    // Runs before robots so even the robots.txt fetch is gated (check_robots
    // additionally gates its own fetch per hop).
    dns_gate(raw_url).await.map_err(|e| anyhow::anyhow!(e))?;
    // Robots gate (D-A4): every provider fetch policy-checks its origin
    // first; a denial surfaces as this board's error/warning, never a fetch.
    check_robots(client, raw_url).await.map_err(|e| anyhow::anyhow!(e))?;
    let mut backoff_ms = 250u64;
    for attempt in 0..MAX_HTTP_ATTEMPTS {
        // gated_send re-validates + DNS-gates + pins every hop (incl. first),
        // so retries never reuse a stale validation.
        let resp = gated_send(raw_url, Duration::from_secs(15), initial_as_get, &mut build).await;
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
            Err(SendFail::Blocked(m)) => anyhow::bail!("{m}"),
            Err(SendFail::Transport(m)) if attempt + 1 < MAX_HTTP_ATTEMPTS => {
                let _ = m;
                tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
            }
            Err(SendFail::Transport(m)) => anyhow::bail!("{m}"),
        }
        backoff_ms = (backoff_ms * 2).min(2_000);
    }
    anyhow::bail!("request failed after {MAX_HTTP_ATTEMPTS} attempts: {raw_url}")
}

/// SSRF-checked HTTP GET returning raw response text with bounded size and retry/backoff on 429/5xx.
/// Transport is per-hop DNS-gated + IP-pinned (`gated_send`); the passed
/// client is retained for API compatibility.
pub async fn fetch_public_json_text(client: &Client, raw_url: &str) -> Result<String> {
    send_public_with_retry(client, raw_url, true, |c, u, _| c.get(u.clone())).await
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
    send_public_with_retry(client, raw_url, false, move |c, u, as_get| {
        if as_get {
            let mut req = c.get(u.clone()).header("Accept", "application/json");
            if let Some(ref r) = ref_owned {
                req = req.header("Referer", r);
            }
            return req;
        }
        let mut req = c
            .post(u.clone())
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

    #[test]
    fn redirect_decisions_gate_targets_and_cap_hops() {
        let cur: reqwest::Url = "https://boards.example.com/jobs/1".parse().unwrap();
        // Non-redirect and location-less responses pass through untouched.
        assert_eq!(redirect_decision(200, Some("/x"), &cur, 0).unwrap(), None);
        assert_eq!(redirect_decision(302, None, &cur, 0).unwrap(), None);
        // Relative join + method semantics.
        let (next, preserved) = redirect_decision(302, Some("/jobs/2"), &cur, 0).unwrap().unwrap();
        assert_eq!(next.path(), "/jobs/2");
        assert!(!preserved);
        assert!(redirect_decision(307, Some("/j"), &cur, 0).unwrap().unwrap().1);
        assert!(redirect_decision(308, Some("/j"), &cur, 0).unwrap().unwrap().1);
        assert!(redirect_preserves_method(307) && !redirect_preserves_method(301));
        // Private/metadata literal targets rejected at string stage.
        assert!(redirect_decision(302, Some("http://169.254.169.254/latest"), &cur, 0).is_err());
        assert!(redirect_decision(302, Some("http://127.0.0.1/admin"), &cur, 0).is_err());
        assert!(redirect_decision(302, Some("ftp://example.com/x"), &cur, 0).is_err());
        // Hop cap.
        assert!(redirect_decision(302, Some("/loop"), &cur, 5).is_err());
        // Cross-host public target passes string stage (DNS gate runs in loop).
        let (next, _) = redirect_decision(301, Some("https://other.example.com/x"), &cur, 0).unwrap().unwrap();
        assert_eq!(next.host_str(), Some("other.example.com"));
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
