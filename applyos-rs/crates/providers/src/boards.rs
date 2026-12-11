//! Native parsers & async fetchers for Lever, SmartRecruiters, Ashby, RemoteOK, Remotive,
//! and Arbeitnow + seeded employer board discovery from `registry.yaml` + concurrent fan-in.

use crate::{
    ats, clean_opt_text, encode_path_segment, enterprise, fetch_public_json_text, find_ascii_ci,
    iso_date_prefix, post_public_json_text, strip_ats_html, PostingDetail, ProviderRow,
    SUPPORTED_NATIVE_BOARDS,
};
use applyos_core::{detect_board_host, validate_public_url, BoardKind};
use std::sync::Arc;
use tokio::sync::Semaphore;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;
use std::path::Path;

fn iso_from_epoch_ms(ms: i64) -> Option<String> {
    DateTime::<Utc>::from_timestamp_millis(ms).map(|dt| dt.format("%Y-%m-%d").to_string())
}

fn iso_from_epoch_secs(secs: i64) -> Option<String> {
    DateTime::<Utc>::from_timestamp(secs, 0).map(|dt| dt.format("%Y-%m-%d").to_string())
}

// ---------------------------------------------------------------------------
// Lever
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLeverPosting {
    id: Option<String>,
    text: Option<String>,
    hosted_url: Option<String>,
    categories: Option<RawLeverCategories>,
    description: Option<String>,
    created_at: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct RawLeverCategories {
    location: Option<String>,
}

pub fn parse_lever(company: &str, slug: &str, json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let list: Vec<RawLeverPosting> = serde_json::from_str(json_text).context("invalid lever JSON")?;
    let q = query.trim().to_lowercase();
    Ok(list
        .into_iter()
        .filter_map(|p| {
            let id = clean_opt_text(p.id.as_deref())?;
            let title = clean_opt_text(p.text.as_deref()).unwrap_or_else(|| "Untitled".into());
            let loc = clean_opt_text(p.categories.as_ref().and_then(|c| c.location.as_deref()));
            if !q.is_empty() && !title.to_lowercase().contains(&q) && !loc.as_deref().unwrap_or("").to_lowercase().contains(&q) {
                return None;
            }
            let desc = clean_opt_text(p.description.as_deref().map(strip_ats_html).as_deref());
            Some(ProviderRow {
                id: format!("lever:{slug}:{id}"),
                title,
                company: company.to_string(),
                location: loc,
                date: p.created_at.and_then(iso_from_epoch_ms),
                url: p.hosted_url.unwrap_or_else(|| format!("https://jobs.lever.co/{slug}/{id}")),
                portal: "lever".into(),
                description: desc,
            })
        })
        .collect())
}

// ---------------------------------------------------------------------------
// SmartRecruiters
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSrFeed {
    content: Option<Vec<RawSrPosting>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSrPosting {
    id: Option<String>,
    name: Option<String>,
    location: Option<RawSrLoc>,
    released_date: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawSrLoc {
    city: Option<String>,
    country: Option<String>,
}

pub fn parse_smartrecruiters(company: &str, slug: &str, json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: RawSrFeed = serde_json::from_str(json_text).context("invalid smartrecruiters JSON")?;
    let q = query.trim().to_lowercase();
    Ok(feed
        .content
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| {
            let id = clean_opt_text(p.id.as_deref())?;
            let title = clean_opt_text(p.name.as_deref()).unwrap_or_else(|| "Untitled".into());
            let loc = p.location.and_then(|l| {
                let parts: Vec<&str> = [l.city.as_deref(), l.country.as_deref()]
                    .into_iter()
                    .flatten()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect();
                if parts.is_empty() { None } else { Some(parts.join(", ")) }
            });
            if !q.is_empty() && !title.to_lowercase().contains(&q) && !loc.as_deref().unwrap_or("").to_lowercase().contains(&q) {
                return None;
            }
            Some(ProviderRow {
                id: format!("smartrecruiters:{slug}:{id}"),
                title,
                company: company.to_string(),
                location: loc,
                date: iso_date_prefix(p.released_date.as_deref()),
                url: format!("https://jobs.smartrecruiters.com/{slug}/{id}"),
                portal: "smartrecruiters".into(),
                description: None,
            })
        })
        .collect())
}

// ---------------------------------------------------------------------------
// Ashby
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct RawAshbyFeed {
    jobs: Option<Vec<RawAshbyPosting>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAshbyPosting {
    id: Option<String>,
    title: Option<String>,
    location: Option<String>,
    job_url: Option<String>,
    published_at: Option<String>,
    description_plain: Option<String>,
}

pub fn parse_ashby(company: &str, slug: &str, json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: RawAshbyFeed = serde_json::from_str(json_text).context("invalid ashby JSON")?;
    let q = query.trim().to_lowercase();
    Ok(feed
        .jobs
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| {
            let id = clean_opt_text(p.id.as_deref())?;
            let title = clean_opt_text(p.title.as_deref()).unwrap_or_else(|| "Untitled".into());
            let loc = clean_opt_text(p.location.as_deref());
            let desc = clean_opt_text(p.description_plain.as_deref());
            if !q.is_empty()
                && !title.to_lowercase().contains(&q)
                && !loc.as_deref().unwrap_or("").to_lowercase().contains(&q)
                && !desc.as_deref().unwrap_or("").to_lowercase().contains(&q)
            {
                return None;
            }
            Some(ProviderRow {
                url: p.job_url.unwrap_or_else(|| format!("https://jobs.ashbyhq.com/{slug}/{id}")),
                id: format!("ashby:{slug}:{id}"),
                title,
                company: company.to_string(),
                location: loc,
                date: iso_date_prefix(p.published_at.as_deref()),
                portal: "ashby".into(),
                description: desc,
            })
        })
        .collect())
}

// ---------------------------------------------------------------------------
// RemoteOK
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct RawRemoteOkItem {
    id: Option<serde_json::Value>,
    slug: Option<String>,
    position: Option<String>,
    company: Option<String>,
    location: Option<String>,
    date: Option<String>,
    url: Option<String>,
    description: Option<String>,
    tags: Option<Vec<String>>,
}

pub fn parse_remoteok(json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let list: Vec<RawRemoteOkItem> = serde_json::from_str(json_text).context("invalid remoteok JSON")?;
    let q = query.trim().to_lowercase();
    Ok(list
        .into_iter()
        .filter_map(|item| {
            let id_val = item.id?;
            let id = id_val.as_str().map(ToString::to_string).unwrap_or_else(|| id_val.to_string());
            let title = clean_opt_text(item.position.as_deref())?;
            let slug = clean_opt_text(item.slug.as_deref()).unwrap_or_default();
            let url = clean_opt_text(item.url.as_deref()).or_else(|| {
                if slug.is_empty() { None } else { Some(format!("https://remoteok.com/remote-jobs/{slug}")) }
            })?;
            let company = clean_opt_text(item.company.as_deref()).unwrap_or_default();
            let loc = clean_opt_text(item.location.as_deref());
            let desc = clean_opt_text(item.description.as_deref().map(strip_ats_html).as_deref());
            let tags_joined = item.tags.unwrap_or_default().join(" ");
            let hay = format!(
                "{title} {company} {} {tags_joined} {}",
                loc.as_deref().unwrap_or(""),
                desc.as_deref().unwrap_or("")
            )
            .to_lowercase();
            if !q.is_empty() && !q.split_whitespace().all(|tok| hay.contains(tok)) {
                return None;
            }
            Some(ProviderRow {
                id: format!("remoteok:{id}"),
                title,
                company,
                location: loc,
                date: iso_date_prefix(item.date.as_deref()),
                url,
                portal: "remoteok".into(),
                description: desc,
            })
        })
        .collect())
}

// ---------------------------------------------------------------------------
// Remotive
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct RawRemotiveFeed {
    jobs: Option<Vec<RawRemotiveItem>>,
}

#[derive(Debug, Deserialize)]
struct RawRemotiveItem {
    id: Option<serde_json::Value>,
    title: Option<String>,
    company_name: Option<String>,
    candidate_required_location: Option<String>,
    publication_date: Option<String>,
    url: Option<String>,
    description: Option<String>,
}

pub fn parse_remotive(json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: RawRemotiveFeed = serde_json::from_str(json_text).context("invalid remotive JSON")?;
    let q = query.trim().to_lowercase();
    Ok(feed
        .jobs
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            let id_val = item.id?;
            let id = id_val.as_str().map(ToString::to_string).unwrap_or_else(|| id_val.to_string());
            let title = clean_opt_text(item.title.as_deref())?;
            let company = clean_opt_text(item.company_name.as_deref()).unwrap_or_default();
            let loc = clean_opt_text(item.candidate_required_location.as_deref());
            let desc = clean_opt_text(item.description.as_deref().map(strip_ats_html).as_deref());
            if !q.is_empty()
                && !format!("{title} {company} {} {}", loc.as_deref().unwrap_or(""), desc.as_deref().unwrap_or(""))
                    .to_lowercase()
                    .contains(&q)
            {
                return None;
            }
            let url = clean_opt_text(item.url.as_deref()).unwrap_or_else(|| format!("https://remotive.com/remote-jobs/{id}"));
            Some(ProviderRow {
                id: format!("remotive:{id}"),
                title,
                company,
                location: loc,
                date: iso_date_prefix(item.publication_date.as_deref()),
                url,
                portal: "remotive".into(),
                description: desc,
            })
        })
        .collect())
}

// ---------------------------------------------------------------------------
// Arbeitnow (created_at is Unix seconds; absent location stays None even when remote=true)
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct RawArbeitnowFeed {
    data: Option<Vec<RawArbeitnowItem>>,
}

#[derive(Debug, Deserialize)]
struct RawArbeitnowItem {
    slug: Option<String>,
    title: Option<String>,
    company_name: Option<String>,
    location: Option<String>,
    created_at: Option<serde_json::Value>,
    url: Option<String>,
    description: Option<String>,
}

pub fn parse_arbeitnow(json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: RawArbeitnowFeed = serde_json::from_str(json_text).context("invalid arbeitnow JSON")?;
    let q = query.trim().to_lowercase();
    Ok(feed
        .data
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            let slug = clean_opt_text(item.slug.as_deref())?;
            let title = clean_opt_text(item.title.as_deref())?;
            let company = clean_opt_text(item.company_name.as_deref()).unwrap_or_default();
            let loc = clean_opt_text(item.location.as_deref());
            let desc = clean_opt_text(item.description.as_deref().map(strip_ats_html).as_deref());
            let date = match item.created_at {
                Some(serde_json::Value::Number(n)) => n.as_i64().and_then(iso_from_epoch_secs),
                Some(serde_json::Value::String(s)) => iso_date_prefix(Some(&s)),
                _ => None,
            };
            if !q.is_empty()
                && !format!("{title} {company} {} {}", loc.as_deref().unwrap_or(""), desc.as_deref().unwrap_or(""))
                    .to_lowercase()
                    .contains(&q)
            {
                return None;
            }
            let url = clean_opt_text(item.url.as_deref())?;
            Some(ProviderRow {
                id: format!("arbeitnow:{slug}"),
                title,
                company,
                location: loc,
                date,
                url,
                portal: "arbeitnow".into(),
                description: desc,
            })
        })
        .collect())
}

// ---------------------------------------------------------------------------
// Async fetchers + seeded company discovery from registry.yaml
// ---------------------------------------------------------------------------
pub async fn fetch_lever(client: &Client, company: &str, slug: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let (host, raw_slug) = if let Some(rest) = slug.trim().strip_prefix("eu:") {
        ("api.eu.lever.co", rest)
    } else if std::env::var("APPLYOS_LEVER_REGION").is_ok_and(|v| v.trim().eq_ignore_ascii_case("eu")) {
        ("api.eu.lever.co", slug.trim())
    } else {
        ("api.lever.co", slug.trim())
    };
    let safe = encode_path_segment(raw_slug);
    let url = format!("https://{host}/v0/postings/{safe}?mode=json");
    parse_lever(company, raw_slug, &fetch_public_json_text(client, &url).await?, query)
}

pub async fn fetch_smartrecruiters(client: &Client, company: &str, slug: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let safe = encode_path_segment(slug.trim());
    let url = format!("https://api.smartrecruiters.com/v1/companies/{safe}/postings?limit=50&offset=0");
    parse_smartrecruiters(company, slug, &fetch_public_json_text(client, &url).await?, query)
}

pub async fn fetch_ashby(client: &Client, company: &str, slug: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let safe = encode_path_segment(slug.trim());
    let url = format!("https://api.ashbyhq.com/non-authed/posting-api/job-board/{safe}");
    let txt = post_public_json_text(client, &url, "{}", None).await?;
    parse_ashby(company, slug, &txt, query)
}

pub async fn fetch_remoteok(client: &Client, query: &str) -> Result<Vec<ProviderRow>> {
    parse_remoteok(&fetch_public_json_text(client, "https://remoteok.com/api").await?, query)
}

pub async fn fetch_remotive(client: &Client, query: &str) -> Result<Vec<ProviderRow>> {
    parse_remotive(&fetch_public_json_text(client, "https://remotive.com/api/remote-jobs").await?, query)
}

pub async fn fetch_arbeitnow(client: &Client, query: &str) -> Result<Vec<ProviderRow>> {
    parse_arbeitnow(&fetch_public_json_text(client, "https://www.arbeitnow.com/api/job-board-api").await?, query)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedCompany {
    pub company: String,
    pub board: String,
    pub slug: String,
    pub region: String,
}

/// Parse the `companies:` section of `applyos/packages/provider/registry.yaml`.
pub fn load_registry_companies(registry_path: &Path) -> Result<Vec<SeedCompany>> {
    let raw = std::fs::read_to_string(registry_path)?;
    Ok(parse_registry_companies(&raw))
}

/// Parse seed companies from registry YAML text (the text half of
/// `load_registry_companies`, split out so the CLI can fall back to its
/// embedded registry copy when no checkout is present — ADR-0011 H1-02).
pub fn parse_registry_companies(raw: &str) -> Vec<SeedCompany> {
    let mut in_companies = false;
    let mut out = Vec::new();
    let mut company = String::new();
    let mut board = String::new();
    let mut slug = String::new();
    let mut region = String::new();

    let flush = |out: &mut Vec<SeedCompany>, c: &mut String, b: &mut String, s: &mut String, r: &mut String| {
        if !c.is_empty() && !b.is_empty() && !s.is_empty() {
            let reg = std::mem::take(r);
            out.push(SeedCompany {
                company: std::mem::take(c),
                board: std::mem::take(b),
                slug: std::mem::take(s),
                region: if reg.is_empty() { "global".into() } else { reg },
            });
        } else {
            c.clear();
            b.clear();
            s.clear();
            r.clear();
        }
    };

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed == "companies:" {
            in_companies = true;
            continue;
        }
        if !in_companies || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- ") {
            flush(&mut out, &mut company, &mut board, &mut slug, &mut region);
            if let Some((k, v)) = rest.split_once(':') {
                if k.trim() == "company" {
                    company = v.trim().to_string();
                }
            }
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            match k.trim() {
                "company" => company = v.trim().to_string(),
                "board" => board = v.trim().to_string(),
                "slug" => slug = v.trim().to_string(),
                "region" => region = v.trim().to_lowercase(),
                _ => {}
            }
        }
    }
    flush(&mut out, &mut company, &mut board, &mut slug, &mut region);
    out
}

/// Single dispatch entrypoint across all 16 native providers (aggregators + slugged ATS).
pub async fn fetch_board_for_slug(
    client: &Client,
    board: &str,
    company: &str,
    slug: &str,
    query: &str,
) -> Result<Vec<ProviderRow>> {
    match board {
        "remoteok" => fetch_remoteok(client, query).await,
        "remotive" => fetch_remotive(client, query).await,
        "arbeitnow" => fetch_arbeitnow(client, query).await,
        "freehire" => enterprise::fetch_freehire(client, query).await,
        "unstop" => enterprise::fetch_unstop(client, query).await,
        "weworkremotely" => enterprise::fetch_weworkremotely(client, query).await,
        "amazon" => enterprise::fetch_amazon(client, query).await,
        "salesforce" => enterprise::fetch_salesforce(client, company, query).await,
        "greenhouse" => ats::fetch_greenhouse(client, company, slug, query).await,
        "lever" => fetch_lever(client, company, slug, query).await,
        "smartrecruiters" => fetch_smartrecruiters(client, company, slug, query).await,
        "ashby" => fetch_ashby(client, company, slug, query).await,
        "workday" => enterprise::fetch_workday(client, company, slug, query).await,
        "eightfold" => enterprise::fetch_eightfold(client, company, slug, query).await,
        "darwinbox" => ats::fetch_darwinbox(client, company, slug, query).await,
        "keka" => ats::fetch_keka(client, company, slug, query).await,
        other => anyhow::bail!("unsupported native board '{other}'"),
    }
}

/// Concurrent board search fan-in returning collected rows and per-source warnings cleanly.
/// Passing `"all"` expands to all 16 native boards from `registry.yaml`.
pub async fn scrape_boards_concurrent(
    client: &Client,
    boards: &[String],
    query: &str,
    companies: &[SeedCompany],
) -> (Vec<ProviderRow>, Vec<String>) {
    let expanded: Vec<String> = if boards.iter().any(|b| b == "all") {
        SUPPORTED_NATIVE_BOARDS.iter().map(|s| (*s).to_string()).collect()
    } else {
        boards.to_vec()
    };

    let sem = Arc::new(Semaphore::new(8));
    let mut set = tokio::task::JoinSet::new();
    for board_name in expanded {
        match board_name.as_str() {
            "remoteok" | "remotive" | "arbeitnow" | "freehire" | "unstop" | "weworkremotely" | "amazon" | "salesforce" => {
                let c = client.clone();
                let q = query.to_string();
                let b = board_name.clone();
                let company = if b == "salesforce" { "Salesforce" } else if b == "amazon" { "Amazon" } else { &b }.to_string();
                let sem_c = sem.clone();
                set.spawn(async move {
                    let _permit = sem_c.acquire_owned().await.map_err(|e| format!("{b}: {e}"))?;
                    fetch_board_for_slug(&c, &b, &company, &company, &q)
                        .await
                        .map_err(|e| format!("{b}: {e}"))
                });
            }
            _ => {
                for seed in companies.iter().filter(|s| s.board == board_name) {
                    let c2 = client.clone();
                    let q2 = query.to_string();
                    let s2 = seed.clone();
                    let sem_c = sem.clone();
                    set.spawn(async move {
                        let _permit = sem_c.acquire_owned().await.map_err(|e| format!("{} ({}): {e}", s2.company, s2.board))?;
                        fetch_board_for_slug(&c2, &s2.board, &s2.company, &s2.slug, &q2)
                            .await
                            .map_err(|e| format!("{} ({}): {e}", s2.company, s2.board))
                    });
                }
            }
        }
    }

    let mut rows = Vec::new();
    let mut errors = Vec::new();
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(Ok(mut r)) => rows.append(&mut r),
            Ok(Err(err)) => errors.push(err),
            Err(join_err) => errors.push(format!("task panic: {join_err}")),
        }
    }
    (rows, errors)
}

#[derive(Debug, Deserialize)]
struct RawGhDetail {
    id: Option<u64>,
    title: Option<String>,
    absolute_url: Option<String>,
    location: Option<RawGhDetailLoc>,
    updated_at: Option<String>,
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawGhDetailLoc {
    name: Option<String>,
}

pub fn parse_greenhouse_detail(company: &str, slug: &str, json_text: &str) -> Result<PostingDetail> {
    let raw: RawGhDetail = serde_json::from_str(json_text).context("invalid greenhouse detail JSON")?;
    let id = raw.id.map(|v| v.to_string()).unwrap_or_else(|| "unknown".into());
    let title = clean_opt_text(raw.title.as_deref()).unwrap_or_else(|| "Untitled".into());
    let location = clean_opt_text(raw.location.and_then(|l| l.name).as_deref());
    let description = clean_opt_text(raw.content.as_deref().map(strip_ats_html).as_deref())
        .unwrap_or_else(|| "(no description returned)".into());
    let url = raw
        .absolute_url
        .unwrap_or_else(|| format!("https://boards.greenhouse.io/{slug}/jobs/{id}"));
    Ok(PostingDetail {
        row: ProviderRow {
            id: format!("greenhouse:{slug}:{id}"),
            title,
            company: company.to_string(),
            location,
            date: iso_date_prefix(raw.updated_at.as_deref()),
            url,
            portal: "greenhouse".into(),
            description: Some(description.clone()),
        },
        description,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSrDetail {
    id: Option<String>,
    name: Option<String>,
    location: Option<RawSrLoc>,
    released_date: Option<String>,
    job_ad: Option<RawSrJobAd>,
}

#[derive(Debug, Deserialize)]
struct RawSrJobAd {
    sections: Option<serde_json::Map<String, serde_json::Value>>,
}

pub fn parse_smartrecruiters_detail(company: &str, slug: &str, json_text: &str) -> Result<PostingDetail> {
    let raw: RawSrDetail = serde_json::from_str(json_text).context("invalid smartrecruiters detail JSON")?;
    let id = clean_opt_text(raw.id.as_deref()).unwrap_or_else(|| "unknown".into());
    let title = clean_opt_text(raw.name.as_deref()).unwrap_or_else(|| "Untitled".into());
    let location = raw.location.and_then(|l| {
        let parts: Vec<&str> = [l.city.as_deref(), l.country.as_deref()].into_iter().flatten().filter(|s| !s.trim().is_empty()).collect();
        if parts.is_empty() { None } else { Some(parts.join(", ")) }
    });
    let mut section_texts = Vec::new();
    if let Some(ad) = raw.job_ad.and_then(|a| a.sections) {
        for val in ad.values() {
            if let Some(txt) = val.get("text").and_then(|t| t.as_str()) {
                let cleaned = strip_ats_html(txt);
                if !cleaned.is_empty() {
                    section_texts.push(cleaned);
                }
            }
        }
    }
    let description = if section_texts.is_empty() {
        "(no description returned)".into()
    } else {
        section_texts.join("\n\n")
    };
    Ok(PostingDetail {
        row: ProviderRow {
            id: format!("smartrecruiters:{slug}:{id}"),
            title,
            company: company.to_string(),
            location,
            date: iso_date_prefix(raw.released_date.as_deref()),
            url: format!("https://jobs.smartrecruiters.com/{slug}/{id}"),
            portal: "smartrecruiters".into(),
            description: Some(description.clone()),
        },
        description,
    })
}

/// Extract clean readable title + text body from any HTML job posting page safely (UTF-8 & script/style stripped).
pub fn parse_html_detail_fallback(url: &str, company: &str, portal: &str, html: &str) -> PostingDetail {
    let title = find_ascii_ci(html, "<title>")
        .and_then(|s| {
            let rest = &html[s + 7..];
            find_ascii_ci(rest, "</title>").map(|e| strip_ats_html(&rest[..e]))
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Job Posting".into());
    let text = strip_ats_html(html);
    let description: String = text.chars().take(4000).collect();
    PostingDetail {
        row: ProviderRow {
            id: format!("{portal}:{url}"),
            title,
            company: company.to_string(),
            location: None,
            date: None,
            url: url.to_string(),
            portal: portal.to_string(),
            description: Some(description.clone()),
        },
        description,
    }
}

/// SSRF-safe live posting detail fetcher dispatching across official ATS APIs and public HTML pages.
pub async fn fetch_posting_detail(client: &Client, raw_url: &str) -> Result<PostingDetail> {
    let valid = validate_public_url(raw_url).map_err(|e| anyhow::anyhow!(e))?;
    let detected = detect_board_host(raw_url);
    let segs: Vec<&str> = valid.path_segments().map(|s| s.filter(|x| !x.is_empty()).collect()).unwrap_or_default();

    match detected.board {
        BoardKind::Greenhouse => {
            let slug = detected.slug.as_deref().unwrap_or("");
            if let Some(job_id) = segs.last().filter(|s| s.chars().all(|c| c.is_ascii_digit())) {
                let api = format!(
                    "https://boards-api.greenhouse.io/v1/boards/{}/jobs/{}?content=true",
                    encode_path_segment(slug),
                    encode_path_segment(job_id)
                );
                let txt = fetch_public_json_text(client, &api).await?;
                return parse_greenhouse_detail(slug, slug, &txt);
            }
        }
        BoardKind::SmartRecruiters => {
            let slug = detected.slug.as_deref().unwrap_or("");
            if let Some(job_id) = segs.last() {
                let api = format!(
                    "https://api.smartrecruiters.com/v1/companies/{}/postings/{}",
                    encode_path_segment(slug),
                    encode_path_segment(job_id)
                );
                let txt = fetch_public_json_text(client, &api).await?;
                return parse_smartrecruiters_detail(slug, slug, &txt);
            }
        }
        BoardKind::Lever => {
            if let Some(slug) = detected.slug.as_deref() {
                let rows = fetch_lever(client, slug, slug, "").await?;
                if let Some(hit) = segs.last().and_then(|id| {
                    let expected = format!("lever:{slug}:{id}");
                    rows.into_iter().find(|r| r.id == expected || r.url.trim_end_matches('/').ends_with(&format!("/{id}")))
                }) {
                    let desc = hit.description.clone().unwrap_or_else(|| "(no description returned)".into());
                    return Ok(PostingDetail { row: hit, description: desc });
                }
            }
        }
        BoardKind::Amazon => {
            if let Some(job_id) = segs.last() {
                let rows = enterprise::fetch_amazon(client, job_id).await?;
                if let Some(hit) = rows.into_iter().find(|r| r.id == format!("amazon:{job_id}")) {
                    let desc = hit.description.clone().unwrap_or_else(|| "(no description returned)".into());
                    return Ok(PostingDetail { row: hit, description: desc });
                }
            }
        }
        _ => {}
    }

    // Arbeitnow detail pages are mostly site chrome; the board API carries
    // the clean title/company/location/description for the same slug.
    let host = valid.host_str().unwrap_or("").to_lowercase();
    if host.contains("arbeitnow.") {
        if let Some(slug_seg) = segs.last() {
            if let Ok(rows) = fetch_arbeitnow(client, "").await {
                if let Some(hit) = rows.into_iter().find(|r| {
                    r.id == format!("arbeitnow:{slug_seg}")
                        || r.url.trim_end_matches('/').ends_with(&format!("/{slug_seg}"))
                }) {
                    let desc = hit.description.clone().unwrap_or_else(|| "(no description returned)".into());
                    return Ok(PostingDetail { row: hit, description: desc });
                }
            }
        }
    }

    let portal = format!("{:?}", detected.board).to_lowercase();
    let company = detected.slug.unwrap_or_else(|| "Unknown".into());
    let html = fetch_public_json_text(client, raw_url).await?;
    Ok(parse_html_detail_fallback(raw_url, &company, &portal, &html))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parses_lever_sr_ashby_remoteok_remotive_arbeitnow_contracts() {
        let lever = r#"[{"id":"L1","text":"Rust Backend","hostedUrl":"https://jobs.lever.co/cred/L1","categories":{"location":""},"createdAt":1700000000000}]"#;
        let lr = parse_lever("CRED", "cred", lever, "rust").unwrap();
        assert_eq!(lr.len(), 1);
        assert_eq!(lr[0].location, None);
        assert_eq!(lr[0].date.as_deref(), Some("2023-11-14"));

        let sr = r#"{"content":[{"id":"SR1","name":"Data Engineer","location":{"city":"Chennai","country":"IN"},"releasedDate":"2026-12-01T12:00:00Z"}]}"#;
        assert_eq!(parse_smartrecruiters("Freshworks", "Freshworks", sr, "").unwrap()[0].location.as_deref(), Some("Chennai, IN"));

        let ashby = r#"{"jobs":[{"id":"A1","title":"Founding Engineer","location":"Remote","publishedAt":"2026-12-02","descriptionPlain":"Rust & TypeScript"}]}"#;
        assert_eq!(parse_ashby("Linear", "linear", ashby, "rust").unwrap().len(), 1);

        let rok = r#"[{"legal":"notice"},{"id":99,"position":"Rust Dev","company":"X","slug":"rust-dev","location":"Remote","date":"2026-12-04T00:00:00+00:00"}]"#;
        let rokr = parse_remoteok(rok, "rust").unwrap();
        assert_eq!(rokr.len(), 1);
        assert_eq!(rokr[0].url, "https://remoteok.com/remote-jobs/rust-dev");

        let rem = r#"{"jobs":[{"id":5,"title":"Python API","company_name":"Y","candidate_required_location":"Worldwide","url":"https://remotive.com/r/5"}]}"#;
        assert_eq!(parse_remotive(rem, "python").unwrap().len(), 1);

        // Arbeitnow: unix seconds + remote:true with blank location keeps None.
        let arb = r#"{"data":[{"slug":"s1","title":"Go Dev","company_name":"Z","location":"","remote":true,"created_at":1700000000,"url":"https://arbeitnow.com/j/s1"}]}"#;
        let ar = parse_arbeitnow(arb, "go").unwrap();
        assert_eq!(ar[0].location, None);
        assert_eq!(ar[0].date.as_deref(), Some("2023-11-14"));
    }

    #[test]
    fn reads_real_registry_yaml_seeded_companies() {
        let reg = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..").join("..").join("..").join("applyos").join("packages").join("provider").join("registry.yaml");
        let seeds = load_registry_companies(&reg).unwrap();
        assert!(seeds.iter().any(|s| s.company == "Groww" && s.board == "greenhouse"));
        assert!(seeds.iter().any(|s| s.company == "CRED" && s.board == "lever"));
    }

    #[test]
    fn parses_greenhouse_sr_and_html_detail_safely() {
        let gh = r#"{"id":42,"title":"Systems Dev","location":{"name":"Bengaluru"},"updated_at":"2026-12-03T10:00:00Z","content":"&lt;p&gt;Rust &amp; SQL&lt;/p&gt;"}"#;
        let ghd = parse_greenhouse_detail("Groww", "groww", gh).unwrap();
        assert_eq!(ghd.row.title, "Systems Dev");
        assert!(ghd.description.contains("Rust & SQL"));

        let sr = r#"{"id":"99","name":"Platform Eng","location":{"city":"Chennai","country":"IN"},"releasedDate":"2026-12-01","jobAd":{"sections":{"jobDescription":{"text":"<p>Build Go & Rust</p>"}}}}"#;
        let srd = parse_smartrecruiters_detail("Freshworks", "Freshworks", sr).unwrap();
        assert!(srd.description.contains("Build Go & Rust"));

        let html = "<html><head><title>Staff Rust Engineer - Acme</title></head><body><main>Distributed SQLite and Tokio</main></body></html>";
        let fb = parse_html_detail_fallback("https://acme.example/jobs/1", "Acme", "unknown", html);
        assert_eq!(fb.row.title, "Staff Rust Engineer - Acme");
        assert!(fb.description.contains("Distributed SQLite"));
    }
}
