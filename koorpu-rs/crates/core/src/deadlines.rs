//! Deadline tracking & RFC-5545 `.ics` calendar export for interviews and closing dates.
//!
//! Pure Rust, zero network, works identically on macOS, Linux, and Windows.
//! Adapted in concept from career-ops `closing-soon.mjs` & `ics-interview.mjs` (MIT).

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeadlineItem {
    pub company: String,
    pub role: String,
    pub deadline: String,
    pub days_remaining: i64,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub uid: String,
    pub title: String,
    pub description: String,
    pub location: String,
    /// UTC start timestamp (`YYYY-MM-DDTHH:MM:SSZ` or `YYYY-MM-DD`).
    pub start: String,
    /// Duration in minutes (default 60 when start includes a time).
    pub duration_minutes: u32,
}

/// Filter postings with `deadline` (ISO `YYYY-MM-DD` or RFC-3339) falling within `[0, window_days]`.
pub fn filter_closing_soon(
    items: &[(String, String, Option<String>, String)],
    today: NaiveDate,
    window_days: i64,
) -> Vec<DeadlineItem> {
    let mut out = Vec::new();
    for (company, role, deadline_opt, url) in items {
        let Some(raw) = deadline_opt.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        let parsed = NaiveDate::parse_from_str(raw, "%Y-%m-%d")
            .ok()
            .or_else(|| DateTime::parse_from_rfc3339(raw).ok().map(|dt| dt.date_naive()));
        if let Some(d) = parsed {
            let days = (d - today).num_days();
            if days >= 0 && days <= window_days {
                out.push(DeadlineItem {
                    company: company.clone(),
                    role: role.clone(),
                    deadline: d.format("%Y-%m-%d").to_string(),
                    days_remaining: days,
                    url: url.clone(),
                });
            }
        }
    }
    out.sort_by(|a, b| a.days_remaining.cmp(&b.days_remaining).then_with(|| a.company.cmp(&b.company)));
    out
}

fn escape_ics_text(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('\r', "")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

/// Render a standards-compliant RFC-5545 `.ics` calendar file (CRLF line endings).
pub fn render_ics_event(event: &CalendarEvent) -> Result<String, String> {
    let start_trimmed = event.start.trim();
    let dtstamp = Utc::now().format("%Y%m%dT%H%M%SZ").to_string();

    let (dtstart_line, dtend_line) = if let Ok(date) = NaiveDate::parse_from_str(start_trimmed, "%Y-%m-%d") {
        let next = date
            .succ_opt()
            .ok_or_else(|| "date overflow computing DTEND".to_string())?;
        (
            format!("DTSTART;VALUE=DATE:{}", date.format("%Y%m%d")),
            format!("DTEND;VALUE=DATE:{}", next.format("%Y%m%d")),
        )
    } else if let Ok(dt) = DateTime::parse_from_rfc3339(start_trimmed) {
        let start_utc = dt.with_timezone(&Utc);
        let mins = i64::from(event.duration_minutes.max(1));
        let end_utc = start_utc + chrono::Duration::minutes(mins);
        (
            format!("DTSTART:{}", start_utc.format("%Y%m%dT%H%M%SZ")),
            format!("DTEND:{}", end_utc.format("%Y%m%dT%H%M%SZ")),
        )
    } else {
        return Err(format!(
            "invalid start timestamp '{start_trimmed}': expected YYYY-MM-DD or RFC-3339 (e.g. 2026-12-22T14:00:00Z)"
        ));
    };

    let lines = [
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//ApplyOS//ApplyOS v2//EN".to_string(),
        "CALSCALE:GREGORIAN".to_string(),
        "BEGIN:VEVENT".to_string(),
        format!("UID:{}", escape_ics_text(&event.uid)),
        format!("DTSTAMP:{dtstamp}"),
        dtstart_line,
        dtend_line,
        format!("SUMMARY:{}", escape_ics_text(&event.title)),
        format!("DESCRIPTION:{}", escape_ics_text(&event.description)),
        format!("LOCATION:{}", escape_ics_text(&event.location)),
        "END:VEVENT".to_string(),
        "END:VCALENDAR".to_string(),
    ];
    Ok(format!("{}\r\n", lines.join("\r\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_and_sorts_closing_soon() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let rows = vec![
            ("Late".into(), "SWE".into(), Some("2027-02-01".into()), "https://a".into()),
            ("Soon".into(), "BE".into(), Some("2026-12-22".into()), "https://b".into()),
            ("Past".into(), "FE".into(), Some("2026-12-10".into()), "https://c".into()),
            ("Today".into(), "ML".into(), Some("2026-12-20T23:59:00Z".into()), "https://d".into()),
            ("None".into(), "QA".into(), None, "https://e".into()),
        ];
        let out = filter_closing_soon(&rows, today, 14);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].company, "Today");
        assert_eq!(out[0].days_remaining, 0);
        assert_eq!(out[1].company, "Soon");
        assert_eq!(out[1].days_remaining, 2);
    }

    #[test]
    fn renders_valid_rfc5545_ics() {
        let ics = render_ics_event(&CalendarEvent {
            uid: "evt-1@applyos.local".into(),
            title: "Interview, Round 1; Acme".into(),
            description: "Line 1\nLine 2".into(),
            location: "Google Meet".into(),
            start: "2026-12-22T14:00:00Z".into(),
            duration_minutes: 45,
        })
        .unwrap();
        assert!(ics.contains("BEGIN:VCALENDAR\r\n"));
        assert!(ics.contains("DTSTART:20261222T140000Z\r\n"));
        assert!(ics.contains("DTEND:20261222T144500Z\r\n"));
        assert!(ics.contains("SUMMARY:Interview\\, Round 1\\; Acme\r\n"));
        assert!(ics.contains("DESCRIPTION:Line 1\\nLine 2\r\n"));
        assert!(ics.ends_with("END:VCALENDAR\r\n"));
    }

    #[test]
    fn rejects_bad_timestamp() {
        let err = render_ics_event(&CalendarEvent {
            uid: "u".into(),
            title: "t".into(),
            description: "".into(),
            location: "".into(),
            start: "not-a-date".into(),
            duration_minutes: 30,
        })
        .unwrap_err();
        assert!(err.contains("invalid start timestamp"));
    }
}
