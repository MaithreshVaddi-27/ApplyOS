//! Remaining 7 native ATS/board providers achieving full 16/16 parity with
//! `applyos/packages/provider/registry.yaml`:
//! `freehire`, `unstop`, `weworkremotely`, `workday`, `amazon`, `salesforce`, and `eightfold`.

use crate::{
    clean_opt_text, decode_html_entities, encode_path_segment, fetch_public_json_text,
    find_ascii_ci, iso_date_prefix, matches_query, post_public_json_text, strip_ats_html,
    strip_tags_then_decode, validate_subdomain_slug, ProviderRow,
};
use anyhow::{Context, Result};
use chrono::{DateTime, Duration, Utc};
use reqwest::Client;
use serde::Deserialize;

pub const FREEHIRE_DEFAULT_BASE_URL: &str = "https://freehire.me";
pub const UNSTOP_BASE_URL: &str = "https://unstop.com";
pub const WWR_MAIN_FEED: &str = "https://weworkremotely.com/remote-jobs.rss";
pub const WORKDAY_MAX_PAGE: usize = 20;
pub const AMAZON_RESULT_LIMIT: usize = 100;
pub const SALESFORCE_WIDGET_URL: &str = "https://salesforce.my.site.com/tpAppTK__JobSearch";

// ---------------------------------------------------------------------------
// 1. Freehire (/api/v1/agent/jobs/search)
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct FreehireEnvelope {
    #[serde(default)]
    data: Vec<RawFreehireJob>,
}

#[derive(Debug, Deserialize)]
struct RawFreehireJob {
    public_slug: Option<String>,
    id: Option<serde_json::Value>,
    url: Option<String>,
    title: Option<String>,
    company: Option<String>,
    location: Option<String>,
    description: Option<String>,
    posted_at: Option<String>,
    date: Option<String>,
    created_at: Option<String>,
}

pub fn parse_freehire(json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let env: FreehireEnvelope = serde_json::from_str(json_text).context("invalid freehire JSON")?;
    Ok(env
        .data
        .into_iter()
        .filter_map(|j| {
            let id_raw = j.public_slug.clone().or_else(|| j.id.map(|v| v.to_string().trim_matches('"').to_string()))?;
            let id_clean = clean_opt_text(Some(&id_raw))?;
            let title = clean_opt_text(j.title.as_deref()).unwrap_or_else(|| "Untitled".into());
            let company = clean_opt_text(j.company.as_deref()).unwrap_or_else(|| "Unknown".into());
            let loc = clean_opt_text(j.location.as_deref());
            let desc = clean_opt_text(j.description.as_deref().map(strip_ats_html).as_deref());
            if !matches_query(&[&title, &company, loc.as_deref().unwrap_or(""), desc.as_deref().unwrap_or("")], query) {
                return None;
            }
            let date = iso_date_prefix(
                j.posted_at
                    .as_deref()
                    .or(j.date.as_deref())
                    .or(j.created_at.as_deref()),
            );
            let url = clean_opt_text(j.url.as_deref())
                .unwrap_or_else(|| format!("{FREEHIRE_DEFAULT_BASE_URL}/jobs/{id_clean}"));
            Some(ProviderRow {
                id: format!("freehire:{id_clean}"),
                title,
                company,
                location: loc,
                date,
                url,
                portal: "freehire".into(),
                description: desc,
            })
        })
        .collect())
}

pub async fn fetch_freehire(client: &Client, query: &str) -> Result<Vec<ProviderRow>> {
    let base = std::env::var("FREEHIRE_API_URL")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| FREEHIRE_DEFAULT_BASE_URL.to_string());
    let mut url = format!(
        "{base}/api/v1/agent/jobs/search?limit=25&offset=0&semantic_ratio=0&include_description=true&description_format=markdown"
    );
    if !query.trim().is_empty() {
        url.push_str("&q=");
        url.push_str(&encode_path_segment(query.trim()));
    }
    parse_freehire(&fetch_public_json_text(client, &url).await?, query)
}

// ---------------------------------------------------------------------------
// 2. Unstop (/api/public/opportunity/search-result)
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct UnstopEnvelope {
    data: Option<UnstopPage>,
}

#[derive(Debug, Deserialize)]
struct UnstopPage {
    #[serde(default)]
    data: Vec<RawUnstopOpp>,
}

#[derive(Debug, Deserialize)]
struct RawUnstopOpp {
    id: Option<serde_json::Value>,
    title: Option<String>,
    public_url: Option<String>,
    updated_at: Option<String>,
    details: Option<String>,
    organisation: Option<RawUnstopOrg>,
    #[serde(default)]
    locations: Vec<RawUnstopLoc>,
    #[serde(rename = "jobDetail")]
    job_detail: Option<RawUnstopJobDetail>,
}

#[derive(Debug, Deserialize)]
struct RawUnstopOrg {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawUnstopLoc {
    city: Option<String>,
    state: Option<String>,
    country: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawUnstopJobDetail {
    #[serde(default)]
    locations: Vec<String>,
}

fn unstop_location(opp: &RawUnstopOpp) -> Option<String> {
    if let Some(jd) = &opp.job_detail {
        let joined: Vec<&str> = jd.locations.iter().map(String::as_str).filter(|s| !s.trim().is_empty()).collect();
        if !joined.is_empty() {
            return Some(joined.join(", "));
        }
    }
    let parts: Vec<String> = opp
        .locations
        .iter()
        .filter_map(|l| clean_opt_text(l.city.as_deref().or(l.state.as_deref()).or(l.country.as_deref())))
        .collect();
    if parts.is_empty() { None } else { Some(parts.join(", ")) }
}

pub fn parse_unstop(json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let env: UnstopEnvelope = serde_json::from_str(json_text).context("invalid unstop JSON")?;
    let items = env.data.map(|d| d.data).unwrap_or_default();
    Ok(items
        .into_iter()
        .filter_map(|item| {
            let id_raw = item.id.as_ref()?.to_string().trim_matches('"').to_string();
            let id = clean_opt_text(Some(&id_raw))?;
            let title = clean_opt_text(item.title.as_deref()).unwrap_or_else(|| "Untitled".into());
            let company = clean_opt_text(item.organisation.as_ref().and_then(|o| o.name.as_deref()))
                .unwrap_or_else(|| "Unknown".into());
            let loc = unstop_location(&item);
            let desc = clean_opt_text(item.details.as_deref().map(strip_ats_html).as_deref());
            if !matches_query(&[&title, &company, loc.as_deref().unwrap_or(""), desc.as_deref().unwrap_or("")], query) {
                return None;
            }
            let url = match clean_opt_text(item.public_url.as_deref()) {
                Some(u) if u.starts_with("http://") || u.starts_with("https://") => u,
                Some(rel) => format!("{UNSTOP_BASE_URL}/{}", rel.trim_start_matches('/')),
                None => format!("{UNSTOP_BASE_URL}/jobs/{id}"),
            };
            Some(ProviderRow {
                id: format!("unstop:{id}"),
                title,
                company,
                location: loc,
                date: iso_date_prefix(item.updated_at.as_deref()),
                url,
                portal: "unstop".into(),
                description: desc,
            })
        })
        .collect())
}

pub async fn fetch_unstop(client: &Client, query: &str) -> Result<Vec<ProviderRow>> {
    let mut url = format!("{UNSTOP_BASE_URL}/api/public/opportunity/search-result?opportunity=jobs&page=1");
    if !query.trim().is_empty() {
        url.push_str("&searchTerm=");
        url.push_str(&encode_path_segment(query.trim()));
    }
    parse_unstop(&fetch_public_json_text(client, &url).await?, query)
}

// ---------------------------------------------------------------------------
// 3. We Work Remotely (RSS XML)
// ---------------------------------------------------------------------------
fn extract_xml_tag(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let start_open = find_ascii_ci(block, &open)?;
    let after_open = block[start_open..].find('>')? + start_open + 1;
    let end_rel = find_ascii_ci(&block[after_open..], &close)?;
    let mut inner = block[after_open..after_open + end_rel].trim();
    if let Some(stripped) = inner.strip_prefix("<![CDATA[") {
        inner = stripped.strip_suffix("]]>").unwrap_or(stripped).trim();
    }
    clean_opt_text(Some(inner))
}

fn wwr_location(region: Option<&str>, country: Option<&str>, state: Option<&str>) -> Option<String> {
    let mut loc = region.unwrap_or("").trim().to_string();
    let country = country.unwrap_or("").trim();
    let state = state.unwrap_or("").trim();
    if !country.is_empty() && country != loc {
        if loc.is_empty() || loc == "Anywhere in the World" {
            loc = country.to_string();
        } else {
            loc = format!("{loc} ({country})");
        }
    }
    if !state.is_empty() && !loc.contains(state) {
        if loc.is_empty() {
            loc = state.to_string();
        } else {
            loc = format!("{loc}, {state}");
        }
    }
    clean_opt_text(Some(&loc))
}

pub fn parse_weworkremotely_rss(xml: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let mut rows = Vec::new();
    for raw in xml.split("<item>").skip(1) {
        let block = format!("<item>{raw}");
        let raw_title = match extract_xml_tag(&block, "title") {
            Some(t) => decode_html_entities(&t),
            None => continue,
        };
        let link = match extract_xml_tag(&block, "link").or_else(|| extract_xml_tag(&block, "guid")) {
            Some(u) => u,
            None => continue,
        };
        let mut company = extract_xml_tag(&block, "dc:creator")
            .or_else(|| extract_xml_tag(&block, "author"))
            .unwrap_or_default();
        let mut title = raw_title.clone();
        if company.is_empty() {
            if let Some((head, rest)) = raw_title.split_once(':') {
                let h = head.trim();
                let r = rest.trim();
                if !r.is_empty() && h.len() <= 60 {
                    company = h.to_string();
                    title = r.to_string();
                }
            }
        }
        if company.is_empty() {
            company = "Unknown".into();
        }
        let reg = extract_xml_tag(&block, "region").map(|s| decode_html_entities(&s));
        let cty = extract_xml_tag(&block, "country").map(|s| decode_html_entities(&s));
        let st = extract_xml_tag(&block, "state").map(|s| decode_html_entities(&s));
        let loc = wwr_location(reg.as_deref(), cty.as_deref(), st.as_deref());
        if !matches_query(&[&title, &company, loc.as_deref().unwrap_or("")], query) {
            continue;
        }
        let date = extract_xml_tag(&block, "pubDate").and_then(|s| parse_rfc2822_iso(&s));
        let desc = extract_xml_tag(&block, "description")
            .as_deref()
            .map(strip_tags_then_decode)
            .and_then(|d| clean_opt_text(Some(&d)));
        let id_slug = link
            .split("remote-jobs/")
            .nth(1)
            .and_then(|s| s.split(['/', '?', '#']).next())
            .filter(|s| !s.is_empty())
            .unwrap_or(&link);
        rows.push(ProviderRow {
            id: format!("weworkremotely:{id_slug}"),
            title,
            company,
            location: loc,
            date,
            url: link,
            portal: "weworkremotely".into(),
            description: desc,
        });
    }
    Ok(rows)
}

pub async fn fetch_weworkremotely(client: &Client, query: &str) -> Result<Vec<ProviderRow>> {
    parse_weworkremotely_rss(&fetch_public_json_text(client, WWR_MAIN_FEED).await?, query)
}

// ---------------------------------------------------------------------------
// 4. Workday (POST /wday/cxs/{tenant}/{site}/jobs)
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkdayFeed {
    #[serde(default)]
    job_postings: Vec<RawWorkdayPosting>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawWorkdayPosting {
    title: Option<String>,
    external_path: Option<String>,
    bulletin_id: Option<String>,
    locations_text: Option<String>,
    posted_on: Option<String>,
}

pub fn parse_workday_slug(slug: &str) -> Result<(String, String, String)> {
    let mut parts = slug.split('/');
    let tenant = validate_subdomain_slug(parts.next().unwrap_or(""))?.to_string();
    let site = parts.next().unwrap_or("").trim();
    let inst = parts.next().map(str::trim).filter(|s| !s.is_empty()).unwrap_or("1");
    if site.is_empty() || !site.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')) {
        anyhow::bail!("invalid workday slug '{slug}' (want 'tenant/site[/n]')");
    }
    let instance = if inst.starts_with("wd") { inst.to_string() } else { format!("wd{inst}") };
    validate_subdomain_slug(&instance)?;
    Ok((tenant, site.to_string(), instance))
}

fn workday_date(posted_on: Option<&str>, now: DateTime<Utc>) -> Option<String> {
    let raw = posted_on?.trim();
    if let Some(iso) = iso_date_prefix(Some(raw)) {
        return Some(iso);
    }
    let days: i64 = raw
        .split_whitespace()
        .find_map(|tok| tok.trim_end_matches('+').parse::<i64>().ok())?;
    Some((now - Duration::days(days)).format("%Y-%m-%d").to_string())
}

pub fn parse_workday(
    company: &str,
    tenant: &str,
    instance: &str,
    site: &str,
    json_text: &str,
    query: &str,
    now: DateTime<Utc>,
) -> Result<Vec<ProviderRow>> {
    let feed: WorkdayFeed = serde_json::from_str(json_text).context("invalid workday JSON")?;
    Ok(feed
        .job_postings
        .into_iter()
        .filter_map(|p| {
            let title = clean_opt_text(p.title.as_deref()).unwrap_or_else(|| "Untitled".into());
            let r = clean_opt_text(p.external_path.as_deref().or(p.bulletin_id.as_deref()))?;
            let loc = clean_opt_text(p.locations_text.as_deref());
            if !matches_query(&[&title, company, loc.as_deref().unwrap_or("")], query) {
                return None;
            }
            let rel = r.trim_start_matches('/');
            let url = format!("https://{tenant}.{instance}.myworkdayjobs.com/en-US/{site}/{rel}");
            Some(ProviderRow {
                id: format!("workday:{tenant}:{r}"),
                title,
                company: company.to_string(),
                location: loc,
                date: workday_date(p.posted_on.as_deref(), now),
                url,
                portal: "workday".into(),
                description: None,
            })
        })
        .collect())
}

pub async fn fetch_workday(client: &Client, company: &str, slug: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let (tenant, site, instance) = parse_workday_slug(slug)?;
    let url = format!("https://{tenant}.{instance}.myworkdayjobs.com/wday/cxs/{tenant}/{site}/jobs");
    let body = serde_json::json!({
        "appliedFacets": {},
        "limit": WORKDAY_MAX_PAGE,
        "offset": 0,
        "searchText": query,
    })
    .to_string();
    let txt = post_public_json_text(client, &url, &body, None).await?;
    parse_workday(company, &tenant, &instance, &site, &txt, query, Utc::now())
}

// ---------------------------------------------------------------------------
// 5. Amazon (https://www.amazon.jobs/en/search.json)
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct AmazonFeed {
    #[serde(default)]
    jobs: Vec<RawAmazonJob>,
}

#[derive(Debug, Deserialize)]
struct RawAmazonJob {
    id: Option<serde_json::Value>,
    title: Option<String>,
    location: Option<String>,
    normalized_location: Option<String>,
    posting_date: Option<String>,
    posted_date: Option<String>,
    job_path: Option<String>,
    description: Option<String>,
    qualifications: Option<String>,
}

pub fn parse_amazon(json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: AmazonFeed = serde_json::from_str(json_text).context("invalid amazon JSON")?;
    Ok(feed
        .jobs
        .into_iter()
        .filter_map(|j| {
            let id = clean_opt_text(j.id.map(|v| v.to_string().trim_matches('"').to_string()).as_deref())?;
            let title = clean_opt_text(j.title.as_deref()).unwrap_or_else(|| "Untitled".into());
            let loc = clean_opt_text(j.location.as_deref().or(j.normalized_location.as_deref()));
            let combined = format!("{}\n\n{}", j.description.unwrap_or_default(), j.qualifications.unwrap_or_default());
            let desc = clean_opt_text(Some(&strip_ats_html(&combined)));
            if !matches_query(&[&title, "Amazon", loc.as_deref().unwrap_or(""), desc.as_deref().unwrap_or("")], query) {
                return None;
            }
            let path = clean_opt_text(j.job_path.as_deref()).unwrap_or_else(|| format!("/en/jobs/{id}"));
            let date = j
                .posting_date
                .as_deref()
                .or(j.posted_date.as_deref())
                .and_then(|d| iso_date_prefix(Some(d)).or_else(|| parse_rfc2822_iso(d)));
            Some(ProviderRow {
                id: format!("amazon:{id}"),
                title,
                company: "Amazon".into(),
                location: loc,
                date,
                url: format!("https://www.amazon.jobs{path}"),
                portal: "amazon".into(),
                description: desc,
            })
        })
        .collect())
}

pub async fn fetch_amazon(client: &Client, query: &str) -> Result<Vec<ProviderRow>> {
    let country = std::env::var("APPLYOS_COUNTRY")
        .ok()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty());
    let mut url = format!(
        "https://www.amazon.jobs/en/search.json?base_query={}&offset=0&result_limit={AMAZON_RESULT_LIMIT}&sort=recent",
        encode_path_segment(query.trim())
    );
    if let Some(c) = country {
        url.push_str("&country=");
        url.push_str(&encode_path_segment(&c));
    }
    parse_amazon(&fetch_public_json_text(client, &url).await?, query)
}

// ---------------------------------------------------------------------------
// 6. Salesforce (POST Phenom widgets endpoint)
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct SalesforceFeed {
    data: Option<SalesforceFeedData>,
}

#[derive(Debug, Deserialize)]
struct SalesforceFeedData {
    #[serde(default)]
    jobs: Vec<RawSalesforceJob>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSalesforceJob {
    id: Option<String>,
    name: Option<String>,
    location: Option<String>,
    posted_date: Option<String>,
    ts: Option<String>,
}

pub fn parse_salesforce(company: &str, json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: SalesforceFeed = serde_json::from_str(json_text).context("invalid salesforce JSON")?;
    let jobs = feed.data.map(|d| d.jobs).unwrap_or_default();
    Ok(jobs
        .into_iter()
        .filter_map(|j| {
            let id = clean_opt_text(j.id.as_deref())?;
            let title = clean_opt_text(j.name.as_deref()).unwrap_or_else(|| "Untitled".into());
            let loc = clean_opt_text(j.location.as_deref());
            if !matches_query(&[&title, company, loc.as_deref().unwrap_or("")], query) {
                return None;
            }
            let date = iso_date_prefix(j.posted_date.as_deref().or(j.ts.as_deref()));
            Some(ProviderRow {
                id: format!("salesforce:{id}"),
                title,
                company: company.to_string(),
                location: loc,
                date,
                url: format!("https://careers.salesforce.com/en/jobs/{id}/"),
                portal: "salesforce".into(),
                description: None,
            })
        })
        .collect())
}

pub async fn fetch_salesforce(client: &Client, company: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let body = serde_json::json!({
        "query": query,
        "keywords": query,
        "locationOption": "2",
        "sortBy": "POSTED_DATE",
        "page": 1,
        "limit": 20,
        "widgetFilter": ["locationMappingFilter"],
        "widget": "JobSearchResults",
        "locale": "en",
        "locationMappings": [],
    })
    .to_string();
    let txt = post_public_json_text(
        client,
        SALESFORCE_WIDGET_URL,
        &body,
        Some("https://careers.salesforce.com/en/jobs/"),
    )
    .await?;
    parse_salesforce(company, &txt, query)
}

// ---------------------------------------------------------------------------
// 7. Eightfold (/api/apply/v2/jobs)
// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct EightfoldFeed {
    #[serde(default)]
    positions: Vec<RawEightfoldPosting>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEightfoldPosting {
    id: Option<serde_json::Value>,
    name: Option<String>,
    location: Option<String>,
    canonical_position_url: Option<String>,
    #[serde(rename = "date_published")]
    date_published: Option<String>,
    #[serde(rename = "sc_city")]
    sc_city: Option<String>,
    description: Option<String>,
}

pub fn parse_eightfold(company: &str, slug: &str, json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: EightfoldFeed = serde_json::from_str(json_text).context("invalid eightfold JSON")?;
    Ok(feed
        .positions
        .into_iter()
        .filter_map(|p| {
            let id = clean_opt_text(p.id.map(|v| v.to_string().trim_matches('"').to_string()).as_deref())?;
            let title = clean_opt_text(p.name.as_deref()).unwrap_or_else(|| "Untitled".into());
            let loc = clean_opt_text(p.location.as_deref().or(p.sc_city.as_deref()));
            let desc = clean_opt_text(p.description.as_deref().map(strip_tags_then_decode).as_deref());
            if !matches_query(&[&title, company, loc.as_deref().unwrap_or(""), desc.as_deref().unwrap_or("")], query) {
                return None;
            }
            let url = clean_opt_text(p.canonical_position_url.as_deref())
                .unwrap_or_else(|| format!("https://{slug}.eightfold.ai/careers/{id}"));
            Some(ProviderRow {
                id: format!("eightfold:{slug}:{id}"),
                title,
                company: company.to_string(),
                location: loc,
                date: iso_date_prefix(p.date_published.as_deref()),
                url,
                portal: "eightfold".into(),
                description: desc,
            })
        })
        .collect())
}

pub async fn fetch_eightfold(client: &Client, company: &str, slug: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let safe_slug = validate_subdomain_slug(slug)?;
    let mut url = format!("https://{safe_slug}.eightfold.ai/api/apply/v2/jobs?domain={safe_slug}.ai&start=0&num=100");
    if !query.trim().is_empty() {
        url.push_str("&query=");
        url.push_str(&encode_path_segment(query.trim()));
    }
    parse_eightfold(company, slug, &fetch_public_json_text(client, &url).await?, query)
}

fn parse_rfc2822_iso(raw: &str) -> Option<String> {
    let s = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc2822(s) {
        return Some(dt.with_timezone(&Utc).format("%Y-%m-%d").to_string());
    }
    let after_comma = s.split_once(',').map(|(_, r)| r.trim()).unwrap_or(s);
    let mut parts = after_comma.split_whitespace();
    let dmy = format!(
        "{} {} {}",
        parts.next()?,
        parts.next()?,
        parts.next()?
    );
    chrono::NaiveDate::parse_from_str(&dmy, "%d %b %Y")
        .ok()
        .map(|d| d.format("%Y-%m-%d").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use std::path::PathBuf;

    #[test]
    fn parses_remaining_seven_providers_with_sdk_parity() {
        // 1. Freehire
        let fh = r#"{"data":[{"public_slug":"acme-rust-1","title":"Rust Engineer","company":"Acme","location":"","description":"<p>Build <b>fast</b></p>","posted_at":"2026-12-01T10:00:00Z"}]}"#;
        let fhr = parse_freehire(fh, "rust").unwrap();
        assert_eq!(fhr[0].location, None);
        assert_eq!(fhr[0].date.as_deref(), Some("2026-12-01"));

        // 2. Unstop (relative public_url resolves against unstop.com)
        let uns = r#"{"data":{"data":[{"id":1813094,"title":"SDE Intern","public_url":"jobs/sde-intern-1813094","updated_at":"2026-12-02T09:00:00Z","organisation":{"name":"Paytm"},"locations":[{"city":"Noida"}]}]}}"#;
        let unsr = parse_unstop(uns, "intern").unwrap();
        assert_eq!(unsr[0].url, "https://unstop.com/jobs/sde-intern-1813094");
        assert_eq!(unsr[0].location.as_deref(), Some("Noida"));

        // 3. WeWorkRemotely RSS (tag strip before entity decode + colon employer split)
        let rss = r#"<rss><channel><item><title>Gusto, Inc.: Rust Backend Engineer</title><region>North America</region><country>USA</country><link>https://weworkremotely.com/remote-jobs/gusto-rust</link><pubDate>Mon, 01 Dec 2026 12:00:00 +0000</pubDate><description>&lt;p&gt;Hello&lt;/p&gt; &amp;amp; world</description></item></channel></rss>"#;
        let wwrr = parse_weworkremotely_rss(rss, "rust").unwrap();
        assert_eq!(wwrr[0].company, "Gusto, Inc.");
        assert_eq!(wwrr[0].title, "Rust Backend Engineer");
        assert_eq!(wwrr[0].location.as_deref(), Some("North America (USA)"));
        assert_eq!(wwrr[0].date.as_deref(), Some("2026-12-01"));

        // 4. Workday (tenant/site/102 + Posted 30+ Days Ago)
        assert_eq!(parse_workday_slug("jiostar/JioStar/102").unwrap(), ("jiostar".into(), "JioStar".into(), "wd102".into()));
        let now = Utc.with_ymd_and_hms(2026, 12, 6, 0, 0, 0).unwrap();
        let wd = r#"{"jobPostings":[{"title":"Backend Dev","externalPath":"/job/Mumbai/Backend_1","locationsText":"Mumbai, IN","postedOn":"Posted 30+ Days Ago"}]}"#;
        let wdr = parse_workday("JioStar", "jiostar", "wd102", "JioStar", wd, "backend", now).unwrap();
        assert_eq!(wdr[0].date.as_deref(), Some("2026-11-06"));
        assert!(wdr[0].url.contains("jiostar.wd102.myworkdayjobs.com"));

        // 5. Amazon
        let amz = r#"{"jobs":[{"id":"2901","title":"SDE I","location":"Bengaluru, IND","posting_date":"2026-12-03","job_path":"/en/jobs/2901","description":"Distributed systems","qualifications":"Rust or Java"}]}"#;
        let amzr = parse_amazon(amz, "sde").unwrap();
        assert_eq!(amzr[0].company, "Amazon");
        assert!(amzr[0].description.as_deref().unwrap().contains("Distributed systems"));

        // 6. Salesforce
        let sf = r#"{"data":{"jobs":[{"id":"JR123","name":"Systems Engineer","location":"Hyderabad","ts":"2026-12-04T00:00:00Z"}]}}"#;
        let sfr = parse_salesforce("Salesforce", sf, "systems").unwrap();
        assert_eq!(sfr[0].url, "https://careers.salesforce.com/en/jobs/JR123/");

        // 7. Eightfold
        let ef = r#"{"positions":[{"id":"88","name":"ML Engineer","sc_city":"Pune","date_published":"2026-12-05T11:00:00Z"}]}"#;
        let efr = parse_eightfold("Nvidia", "nvidia", ef, "ml").unwrap();
        assert_eq!(efr[0].location.as_deref(), Some("Pune"));
    }

    #[test]
    fn registry_yaml_all_16_providers_supported_natively() {
        let reg = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..").join("..").join("..").join("applyos").join("packages").join("provider").join("registry.yaml");
        let raw = std::fs::read_to_string(reg).unwrap();
        let mut ids = Vec::new();
        for line in raw.lines() {
            let t = line.trim();
            if t == "companies:" {
                break;
            }
            if let Some(rest) = t.strip_prefix("- id:") {
                ids.push(rest.trim().to_string());
            }
        }
        assert_eq!(ids.len(), 16);
        for id in ids {
            assert!(
                crate::SUPPORTED_NATIVE_BOARDS.contains(&id.as_str()),
                "registry.yaml provider '{id}' missing from SUPPORTED_NATIVE_BOARDS"
            );
        }
    }
}
