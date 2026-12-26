//! Strictly local, zero-telemetry application outcome & funnel analytics.
//!
//! Computes deterministic summary metrics directly from tracked applications
//! (`TrackerEntry`), helping candidates learn which sources, role types, and
//! CV versions actually earn interviews and offers.

use crate::store::{normalize_tracker_status, TrackerEntry};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FunnelSummary {
    pub total_applications: usize,
    pub status_counts: BTreeMap<String, usize>,
    /// Applications that reached `interview`, `offer`, or `hired`.
    pub interview_or_beyond: usize,
    /// Applications with any terminal or active employer response
    /// (`interview`, `offer`, `hired`, `rejected`, `offer_declined`).
    pub responded: usize,
    /// `responded / applied_pool` (0.0 when no submitted applications).
    pub response_rate: f64,
    /// `interview_or_beyond / applied_pool` (0.0 when no submitted applications).
    pub interview_rate: f64,
    pub by_channel: BTreeMap<String, usize>,
    pub by_cv_file: BTreeMap<String, usize>,
}

/// Compute a deterministic, local-only application funnel summary.
/// Drafted rows (`status == "drafted"`) are counted in `status_counts` and
/// `total_applications`, but excluded from `applied_pool` conversion denominators.
pub fn compute_funnel_summary(entries: &[TrackerEntry]) -> FunnelSummary {
    let mut summary = FunnelSummary {
        total_applications: entries.len(),
        ..Default::default()
    };

    let mut applied_pool = 0usize;

    for e in entries {
        let status = normalize_tracker_status(&e.status);
        *summary.status_counts.entry(status.clone()).or_insert(0) += 1;

        if !e.channel.trim().is_empty() {
            *summary.by_channel.entry(e.channel.trim().to_string()).or_insert(0) += 1;
        }
        if !e.cv_file.trim().is_empty() {
            *summary.by_cv_file.entry(e.cv_file.trim().to_string()).or_insert(0) += 1;
        }

        if status != "drafted" && status != "saved" {
            applied_pool += 1;
        }
        if matches!(status.as_str(), "interview" | "offer" | "hired") {
            summary.interview_or_beyond += 1;
        }
        if matches!(
            status.as_str(),
            "interview" | "offer" | "hired" | "rejected" | "offer_declined"
        ) {
            summary.responded += 1;
        }
    }

    if applied_pool > 0 {
        summary.response_rate = (summary.responded as f64) / (applied_pool as f64);
        summary.interview_rate = (summary.interview_or_beyond as f64) / (applied_pool as f64);
    }

    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(status: &str, channel: &str, cv: &str) -> TrackerEntry {
        TrackerEntry {
            status: status.into(),
            channel: channel.into(),
            cv_file: cv.into(),
            ..Default::default()
        }
    }

    #[test]
    fn empty_tracker_returns_zero_rates() {
        let s = compute_funnel_summary(&[]);
        assert_eq!(s.total_applications, 0);
        assert_eq!(s.response_rate, 0.0);
        assert_eq!(s.interview_rate, 0.0);
    }

    #[test]
    fn computes_rates_excluding_drafts_and_normalizing_legacy_status() {
        let entries = vec![
            row("drafted", "careers", "cv_v1.pdf"),
            row("applied", "linkedin", "cv_v1.pdf"),
            row("no response", "linkedin", "cv_v1.pdf"),
            row("interview", "referral", "cv_v2.pdf"),
            row("rejected", "careers", "cv_v2.pdf"),
        ];
        let s = compute_funnel_summary(&entries);
        assert_eq!(s.total_applications, 5);
        assert_eq!(s.status_counts.get("no_response"), Some(&1));
        assert_eq!(s.responded, 2); // interview + rejected
        assert_eq!(s.interview_or_beyond, 1); // interview
        assert!((s.response_rate - 0.5).abs() < 1e-9); // 2 / 4 submitted
        assert!((s.interview_rate - 0.25).abs() < 1e-9); // 1 / 4 submitted
        assert_eq!(s.by_channel.get("linkedin"), Some(&2));
        assert_eq!(s.by_cv_file.get("cv_v2.pdf"), Some(&2));
    }
}
