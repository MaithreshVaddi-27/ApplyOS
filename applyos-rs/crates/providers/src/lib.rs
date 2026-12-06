//! Unified ATS & job-board providers (native Rust + external `--format json` portal bridge).

pub mod ats;
pub mod boards;
pub mod enterprise;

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
use applyos_core::validate_public_url;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;

pub const CANONICAL_USER_AGENT: &str = "ApplyOS/1.0 (personal job search CLI; polite rate-limited requests)";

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

/// Shared polite HTTP client enforcing timeouts and public-URL SSRF checks.
pub fn build_http_client() -> Result<Client> {
    Ok(Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(CANONICAL_USER_AGENT)
        .build()?)
}

/// SSRF-checked HTTP GET returning raw response text.
pub async fn fetch_public_json_text(client: &Client, raw_url: &str) -> Result<String> {
    let valid = validate_public_url(raw_url).map_err(|e| anyhow::anyhow!(e))?;
    let resp = client.get(valid).send().await?;
    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {status} from {raw_url}");
    }
    Ok(resp.text().await?)
}

/// SSRF-checked HTTP POST returning raw response text.
pub async fn post_public_json_text(
    client: &Client,
    raw_url: &str,
    json_body: &str,
    referer: Option<&str>,
) -> Result<String> {
    let valid = validate_public_url(raw_url).map_err(|e| anyhow::anyhow!(e))?;
    let mut req = client
        .post(valid)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json");
    if let Some(r) = referer {
        req = req.header("Referer", r);
    }
    let resp = req.body(json_body.to_string()).send().await?;
    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {status} from {raw_url}");
    }
    Ok(resp.text().await?)
}

/// Normalize blank strings to `None` so absent locations never appear as `""`.
pub fn clean_opt_text(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim).filter(|s| !s.is_empty()).map(ToString::to_string)
}

/// Extract ISO `YYYY-MM-DD` prefix if present.
pub fn iso_date_prefix(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    if s.len() >= 10 {
        let head = &s[..10];
        let b = head.as_bytes();
        if b[4] == b'-' && b[7] == b'-' && b[0..4].iter().all(u8::is_ascii_digit) {
            return Some(head.to_string());
        }
    }
    None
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

/// Decode entities FIRST and strip tags + collapse whitespace cleanly (ATS/HTML bodies).
pub fn strip_ats_html(html: &str) -> String {
    let decoded = decode_html_entities(html);
    strip_tags_only(&decoded)
}

/// Strip HTML tags BEFORE decoding entities once (WWR RSS rule: keeps literal `<script>` safe).
pub fn strip_tags_then_decode(html: &str) -> String {
    let stripped = strip_tags_only(html);
    decode_html_entities(&stripped)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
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
