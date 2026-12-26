//! Native ATS & public job-board payload parsers + async fetchers
//! (Greenhouse, Lever, Ashby, Darwinbox, Keka, RemoteOK, Remotive, Arbeitnow).

use crate::{
    clean_opt_text, encode_path_segment, fetch_public_json_text, iso_date_prefix, strip_ats_html,
    validate_subdomain_slug, ProviderRow,
};
use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct GreenhouseFeed {
    jobs: Vec<RawGreenhouseJob>,
}

#[derive(Debug, Deserialize)]
struct RawGreenhouseJob {
    id: serde_json::Value,
    title: Option<String>,
    location: Option<RawGhLocation>,
    updated_at: Option<String>,
    absolute_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawGhLocation {
    name: Option<String>,
}

pub fn parse_greenhouse(company: &str, slug: &str, json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: GreenhouseFeed = serde_json::from_str(json_text).context("invalid greenhouse JSON")?;
    let q = query.trim().to_lowercase();
    Ok(feed
        .jobs
        .into_iter()
        .filter_map(|j| {
            let id = match j.id {
                serde_json::Value::Number(n) => n.to_string(),
                serde_json::Value::String(s) if !s.trim().is_empty() => s,
                _ => return None,
            };
            let title = j.title.unwrap_or_else(|| "Untitled".into()).trim().to_string();
            let loc = clean_opt_text(j.location.and_then(|l| l.name).as_deref());
            if !q.is_empty() && !title.to_lowercase().contains(&q) && !loc.as_deref().unwrap_or("").to_lowercase().contains(&q) {
                return None;
            }
            Some(ProviderRow {
                url: j.absolute_url.unwrap_or_else(|| format!("https://boards.greenhouse.io/{slug}/jobs/{id}")),
                id: format!("greenhouse:{slug}:{id}"),
                title,
                company: company.to_string(),
                location: loc,
                date: iso_date_prefix(j.updated_at.as_deref()),
                portal: "greenhouse".into(),
                description: None,
            })
        })
        .collect())
}

#[derive(Debug, Deserialize)]
struct RawDarwinboxFeed {
    data: Option<RawDarwinboxData>,
    jobs: Option<Vec<RawDarwinboxJob>>,
}

#[derive(Debug, Deserialize)]
struct RawDarwinboxData {
    jobs: Option<Vec<RawDarwinboxJob>>,
}

#[derive(Debug, Deserialize)]
struct RawDarwinboxJob {
    job_id: Option<serde_json::Value>,
    id: Option<serde_json::Value>,
    job_title: Option<String>,
    title: Option<String>,
    location: Option<serde_json::Value>,
    city: Option<String>,
    published_on: Option<String>,
    created_on: Option<String>,
    apply_url: Option<String>,
    url: Option<String>,
    job_description: Option<String>,
}

pub fn parse_darwinbox(company: &str, slug: &str, json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: RawDarwinboxFeed = serde_json::from_str(json_text).context("invalid darwinbox JSON")?;
    let list = feed
        .data
        .and_then(|d| d.jobs)
        .or(feed.jobs)
        .unwrap_or_default();
    let q = query.trim().to_lowercase();
    Ok(list
        .into_iter()
        .filter_map(|j| {
            let id_val = j.job_id.or(j.id)?;
            let id = id_val.as_str().map(ToString::to_string).unwrap_or_else(|| id_val.to_string()).trim().to_string();
            if id.is_empty() {
                return None;
            }
            let title = clean_opt_text(j.job_title.as_deref().or(j.title.as_deref())).unwrap_or_else(|| "Untitled".into());
            let loc = match j.location {
                Some(serde_json::Value::Array(arr)) => {
                    let joined = arr.iter().filter_map(|v| v.as_str().map(str::trim)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
                    clean_opt_text(Some(&joined))
                }
                Some(serde_json::Value::String(s)) => clean_opt_text(Some(&s)),
                _ => clean_opt_text(j.city.as_deref()),
            };
            let body = strip_ats_html(j.job_description.as_deref().unwrap_or(""));
            if !q.is_empty()
                && !title.to_lowercase().contains(&q)
                && !loc.as_deref().unwrap_or("").to_lowercase().contains(&q)
                && !body.to_lowercase().contains(&q)
            {
                return None;
            }
            let url = j.apply_url.or(j.url).unwrap_or_else(|| {
                format!("https://{slug}.darwinbox.in/ms/candidate/careers/a?job_id={id}")
            });
            Some(ProviderRow {
                id: format!("darwinbox:{slug}:{id}"),
                title,
                company: company.to_string(),
                location: loc,
                date: iso_date_prefix(j.published_on.as_deref().or(j.created_on.as_deref())),
                url,
                portal: "darwinbox".into(),
                description: clean_opt_text(Some(&body)),
            })
        })
        .collect())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawKekaFeed {
    data: Option<Vec<RawKekaJob>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawKekaJob {
    id: Option<String>,
    title: Option<String>,
    job_title: Option<String>,
    job_locations: Option<Vec<RawKekaLoc>>,
    location: Option<String>,
    published_date: Option<String>,
    created_date: Option<String>,
    apply_url: Option<String>,
    job_description: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawKekaLoc {
    city: Option<String>,
    location_name: Option<String>,
}

pub fn parse_keka(company: &str, slug: &str, json_text: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let feed: RawKekaFeed = serde_json::from_str(json_text).context("invalid keka JSON")?;
    let q = query.trim().to_lowercase();
    Ok(feed
        .data
        .unwrap_or_default()
        .into_iter()
        .filter_map(|j| {
            let id = clean_opt_text(j.id.as_deref())?;
            let title = clean_opt_text(j.title.as_deref().or(j.job_title.as_deref())).unwrap_or_else(|| "Untitled".into());
            let loc = if let Some(locs) = j.job_locations {
                let names: Vec<String> = locs
                    .into_iter()
                    .filter_map(|l| clean_opt_text(l.location_name.as_deref().or(l.city.as_deref())))
                    .collect();
                if names.is_empty() { clean_opt_text(j.location.as_deref()) } else { Some(names.join(", ")) }
            } else {
                clean_opt_text(j.location.as_deref())
            };
            let body = strip_ats_html(j.job_description.as_deref().unwrap_or(""));
            if !q.is_empty()
                && !title.to_lowercase().contains(&q)
                && !loc.as_deref().unwrap_or("").to_lowercase().contains(&q)
                && !body.to_lowercase().contains(&q)
            {
                return None;
            }
            let url = j.apply_url.unwrap_or_else(|| format!("https://{slug}.keka.com/careers/jobdetails/{id}"));
            Some(ProviderRow {
                id: format!("keka:{slug}:{id}"),
                title,
                company: company.to_string(),
                location: loc,
                date: iso_date_prefix(j.published_date.as_deref().or(j.created_date.as_deref())),
                url,
                portal: "keka".into(),
                description: clean_opt_text(Some(&body)),
            })
        })
        .collect())
}

pub async fn fetch_greenhouse(client: &Client, company: &str, slug: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let safe = encode_path_segment(slug.trim());
    let url = format!("https://boards-api.greenhouse.io/v1/boards/{safe}/jobs?content=true");
    let text = fetch_public_json_text(client, &url).await?;
    parse_greenhouse(company, slug, &text, query)
}

pub async fn fetch_darwinbox(client: &Client, company: &str, slug: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let safe = validate_subdomain_slug(slug)?;
    let url = format!("https://{safe}.darwinbox.in/ms/candidateapi/careers/jobs");
    let text = fetch_public_json_text(client, &url).await?;
    parse_darwinbox(company, slug, &text, query)
}

pub async fn fetch_keka(client: &Client, company: &str, slug: &str, query: &str) -> Result<Vec<ProviderRow>> {
    let safe = validate_subdomain_slug(slug)?;
    let url = format!("https://{safe}.keka.com/careers/api/jobs");
    let text = fetch_public_json_text(client, &url).await?;
    parse_keka(company, slug, &text, query)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_greenhouse_darwinbox_keka_honestly_with_null_locations() {
        let gh = r#"{"jobs":[{"id":101,"title":"Backend Engineer","location":{"name":"  "},"updated_at":"2026-12-01T10:00:00Z"}]}"#;
        let gh_rows = parse_greenhouse("Groww", "groww", gh, "backend").unwrap();
        assert_eq!(gh_rows.len(), 1);
        assert_eq!(gh_rows[0].location, None);
        assert_eq!(gh_rows[0].date.as_deref(), Some("2026-12-01"));

        let dbx = r#"{"data":{"jobs":[{"job_id":"D1","job_title":"Rust Systems Engineer","location":["Bengaluru","Remote"],"published_on":"2026-12-02","job_description":"<p>Build &amp; ship Rust</p>"}]}}"#;
        let dbx_rows = parse_darwinbox("Acme", "acme", dbx, "rust").unwrap();
        assert_eq!(dbx_rows.len(), 1);
        assert_eq!(dbx_rows[0].location.as_deref(), Some("Bengaluru, Remote"));

        let keka = r#"{"data":[{"id":"K9","title":"SDE Intern","jobLocations":[{"city":"Pune"}],"publishedDate":"2026-12-03T08:00:00Z"}]}"#;
        let keka_rows = parse_keka("Razorpay", "razorpay", keka, "").unwrap();
        assert_eq!(keka_rows[0].location.as_deref(), Some("Pune"));
    }

    #[test]
    fn strip_ats_html_decodes_then_strips_tags() {
        let s = "&lt;p&gt;Python &amp; SQL &lt;b&gt;API&lt;/b&gt;&lt;/p&gt;";
        assert_eq!(strip_ats_html(s), "Python & SQL API");
    }
}
