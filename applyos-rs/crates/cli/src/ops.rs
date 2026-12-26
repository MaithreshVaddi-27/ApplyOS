//! Trust, safety, deadlines, calendar, and harness-status CLI command handlers.
//! Extracted from `main.rs` to keep the top-level CLI entry point lean and readable.

use anyhow::Result;
use applyos_ai::harness_status;
use applyos_core::{
    atomic_write, audit_provenance_markdown_with_base, filter_closing_soon, render_ics_event,
    restore_pii, scan_posting_integrity, scrub_pii, ApplyosStore, CalendarEvent, DeadlineRow,
    PiiMap, ResolvedPaths,
};
use std::collections::HashSet;
use std::path::Path;

/// Load unified deadline rows from SQLite (`tracker` + `postings`), merging any unseen rows
/// from the legacy `seen_jobs.json` fallback without duplicating `(company, role, deadline)`.
pub(crate) fn collect_deadline_rows(paths: &ResolvedPaths) -> Result<Vec<DeadlineRow>> {
    let mut rows: Vec<DeadlineRow> = Vec::new();
    let mut seen_keys: HashSet<(String, String, String)> = HashSet::new();

    if paths.db_path.is_file() {
        if let Ok(store) = ApplyosStore::open(&paths.db_path) {
            if let Ok(db_rows) = store.list_deadline_rows() {
                for row in db_rows {
                    if let Some(ref dl) = row.2 {
                        seen_keys.insert((row.0.to_lowercase(), row.1.to_lowercase(), dl.clone()));
                    }
                    rows.push(row);
                }
            }
        }
    }

    if paths.seen_json_path.is_file() {
        let raw = std::fs::read_to_string(&paths.seen_json_path)?;
        let parsed: serde_json::Value = serde_json::from_str(&raw)?;
        let iter: Box<dyn Iterator<Item = &serde_json::Value>> = match &parsed {
            serde_json::Value::Array(arr) => Box::new(arr.iter()),
            serde_json::Value::Object(map) => {
                if let Some(serde_json::Value::Array(arr)) = map.get("jobs") {
                    Box::new(arr.iter())
                } else {
                    Box::new(map.values())
                }
            }
            _ => Box::new(std::iter::empty()),
        };
        for item in iter {
            let company = item["company"].as_str().unwrap_or("Unknown").to_string();
            let role = item["title"]
                .as_str()
                .or_else(|| item["role"].as_str())
                .unwrap_or("Role")
                .to_string();
            let deadline = item["deadline"].as_str().map(ToString::to_string);
            let url = item["url"].as_str().unwrap_or("").to_string();
            if let Some(ref dl) = deadline {
                if !seen_keys.insert((company.to_lowercase(), role.to_lowercase(), dl.clone())) {
                    continue;
                }
            }
            rows.push((company, role, deadline, url));
        }
    }

    Ok(rows)
}

pub(crate) fn cmd_guard(file: &Path, format: &str) -> Result<()> {
    let text = std::fs::read_to_string(file)?;
    let findings = scan_posting_integrity(&text);
    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&findings)?);
    } else if findings.is_empty() {
        println!(
            "OK: no prompt-injection or hidden-text signals found in {}",
            file.display()
        );
    } else {
        println!(
            "ALERT: {} integrity signal(s) in {}:",
            findings.len(),
            file.display()
        );
        for f in &findings {
            println!("  - {} (x{}): {}", f.kind, f.count, f.snippet);
        }
    }
    Ok(())
}

pub(crate) fn resolve_provenance_base_dir(file: &Path) -> &Path {
    file.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

pub(crate) fn cmd_provenance(file: &Path, format: &str) -> Result<()> {
    let text = std::fs::read_to_string(file)?;
    let base_dir = resolve_provenance_base_dir(file);
    let report = audit_provenance_markdown_with_base(&text, Some(base_dir));
    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "Provenance summary for {}: {} entries ({} source-backed, {} user-stated, {} derived-unverified, {} user-cannot-confirm)",
            file.display(),
            report.total_entries,
            report.source_backed,
            report.user_stated,
            report.derived_unverified,
            report.user_cannot_confirm
        );
        for e in &report.entries {
            if !e.quantified_claims.is_empty() {
                println!(
                    "  - [line {}] {} ({:?}): claims={}",
                    e.line_start,
                    e.heading,
                    e.status,
                    e.quantified_claims.join(", ")
                );
            }
        }
    }
    Ok(())
}

pub(crate) fn cmd_pii(
    action: &str,
    file: &Path,
    out: Option<&Path>,
    map: &Path,
    tokens: &[String],
) -> Result<()> {
    let text = std::fs::read_to_string(file)?;
    if action == "scrub" {
        let res = scrub_pii(&text, tokens);
        atomic_write(map, serde_json::to_string_pretty(&res.map)?.as_bytes())?;
        if let Some(dest) = out {
            atomic_write(dest, res.scrubbed.as_bytes())?;
            println!(
                "Scrubbed {} replacement(s) -> {} (map: {})",
                res.replacements,
                dest.display(),
                map.display()
            );
        } else {
            print!("{}", res.scrubbed);
        }
    } else {
        let raw_map = std::fs::read_to_string(map)?;
        let parsed: PiiMap = serde_json::from_str(&raw_map)?;
        let restored = restore_pii(&text, &parsed);
        if let Some(dest) = out {
            atomic_write(dest, restored.as_bytes())?;
            println!("Restored PII -> {}", dest.display());
        } else {
            print!("{restored}");
        }
    }
    Ok(())
}

pub(crate) fn cmd_deadlines(paths: &ResolvedPaths, days: i64, format: &str) -> Result<()> {
    let today = chrono::Utc::now().date_naive();
    let rows = collect_deadline_rows(paths)?;
    let upcoming = filter_closing_soon(&rows, today, days);
    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&upcoming)?);
    } else if upcoming.is_empty() {
        println!("No postings closing within the next {days} day(s).");
    } else {
        println!("Postings closing within {days} day(s):");
        for d in &upcoming {
            println!(
                "  - [{}d] {} — {} (deadline {}) {}",
                d.days_remaining, d.company, d.role, d.deadline, d.url
            );
        }
    }
    Ok(())
}

pub(crate) fn cmd_ics(
    title: String,
    start: String,
    duration_minutes: u32,
    location: String,
    description: String,
    out: Option<&Path>,
) -> Result<()> {
    let uid = format!(
        "applyos-{}@local",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    );
    let ics = render_ics_event(&CalendarEvent {
        uid,
        title,
        description,
        location,
        start,
        duration_minutes,
    })
    .map_err(|e| anyhow::anyhow!(e))?;
    if let Some(dest) = out {
        atomic_write(dest, ics.as_bytes())?;
        println!("Wrote calendar event: {}", dest.display());
    } else {
        print!("{ics}");
    }
    Ok(())
}

pub(crate) fn cmd_ai_status() -> Result<()> {
    println!("{}", serde_json::to_string_pretty(&harness_status())?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_provenance_base_dir_handles_bare_filenames() {
        assert_eq!(resolve_provenance_base_dir(Path::new("stories.md")), Path::new("."));
        assert_eq!(
            resolve_provenance_base_dir(Path::new("./notes/stories.md")),
            Path::new("./notes")
        );
        assert_eq!(
            resolve_provenance_base_dir(Path::new("/tmp/ws/stories.md")),
            Path::new("/tmp/ws")
        );
    }
}
