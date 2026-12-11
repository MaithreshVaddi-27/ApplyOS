//! Phase 1.3 zero-token posting liveness — Rust mirror of TS
//! `packages/core/src/liveness.ts` (ADR-0012 parity applies here too).
//! "could-not-tell" is first-class: 403/429/5xx/network failure never
//! retires a posting. Only HTTP 404/410, a redirect to a listing page, or
//! an explicit closed marker is `closed`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LivenessStatus {
    Open,
    Closed,
    CouldNotTell,
}

impl LivenessStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            LivenessStatus::Open => "open",
            LivenessStatus::Closed => "closed",
            LivenessStatus::CouldNotTell => "could-not-tell",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LivenessResult {
    pub status: LivenessStatus,
    pub reason: String,
    pub http_status: Option<u16>,
    pub final_url: Option<String>,
}

const CLOSED_MARKERS: &[&str] = &[
    "no longer accepting applications",
    "position has been filled",
    "job has expired",
    "posting has expired",
    "this job is no longer available",
    "applications are closed",
    "this position is closed",
    "role has been filled",
];

const LISTING_SEGMENTS: &[&str] = &["jobs", "job-listings", "search", "careers", "openings", "positions", "vacancies"];

fn path_segments(url: &str) -> Vec<String> {
    match url::Url::parse(url) {
        Ok(u) => u.path_segments().map(|s| s.filter(|x| !x.is_empty()).map(|x| x.to_lowercase()).collect()).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn strip_tracking(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(mut u) => {
            u.set_fragment(None);
            u.set_query(None);
            u.to_string().trim_end_matches('/').to_string()
        }
        Err(_) => url.trim_end_matches('/').to_string(),
    }
}

/// Pure classifier: same observation, same verdict as TS `classifyLiveness`.
pub fn classify_liveness(
    requested_url: &str,
    final_url: Option<&str>,
    http_status: Option<u16>,
    body_snippet: Option<&str>,
    error: Option<&str>,
) -> LivenessResult {
    let final_owned = final_url.map(str::to_string);
    let result = |status: LivenessStatus, reason: String| LivenessResult {
        status,
        reason,
        http_status,
        final_url: final_owned.clone(),
    };
    if let Some(e) = error {
        return result(LivenessStatus::CouldNotTell, format!("fetch failed: {e}"));
    }
    let Some(status) = http_status else {
        return result(LivenessStatus::CouldNotTell, "no HTTP response observed".into());
    };
    if status == 404 || status == 410 {
        return result(LivenessStatus::Closed, format!("HTTP {status}"));
    }
    if !(200..300).contains(&status) {
        return result(
            LivenessStatus::CouldNotTell,
            format!("HTTP {status} (client/verdict unsafe)"),
        );
    }
    let snippet = body_snippet.unwrap_or("").to_lowercase();
    for marker in CLOSED_MARKERS {
        if snippet.contains(marker) {
            return result(LivenessStatus::Closed, format!("page states: \"{marker}\""));
        }
    }
    if let Some(fin) = final_url {
        if strip_tracking(fin) != strip_tracking(requested_url) {
            let final_segs = path_segments(fin);
            let req_segs = path_segments(requested_url);
            let last_is_listing = final_segs.last().map(|s| LISTING_SEGMENTS.contains(&s.as_str())).unwrap_or(false);
            let dropped_last = req_segs.last().map(|last| !final_segs.contains(last)).unwrap_or(false);
            if last_is_listing && final_segs.len() < req_segs.len() && dropped_last {
                return result(LivenessStatus::Closed, format!("redirected to listing page {fin}"));
            }
        }
    }
    result(LivenessStatus::Open, format!("HTTP {status}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const U: &str = "https://boards.greenhouse.io/acme/jobs/12345";

    #[test]
    fn shared_parity_fixture_cases() {
        // Phase C: same fixture drives the TS classifier test — one
        // observation must yield the same status in both engines.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/parity/liveness_cases.json");
        let raw = std::fs::read_to_string(&path).expect("liveness fixture readable");
        let value: serde_json::Value = serde_json::from_str(&raw).expect("fixture parses");
        let cases = value["cases"].as_array().expect("cases array");
        assert!(cases.len() >= 20, "fixture shrank unexpectedly: {}", cases.len());
        for case in cases {
            let get = |k: &str| case.get(k).and_then(|v| v.as_str());
            let status = case["httpStatus"].as_u64().map(|v| v as u16);
            let r = classify_liveness(
                get("requestedUrl").unwrap_or_default(),
                get("finalUrl"),
                status,
                get("bodySnippet"),
                get("error"),
            );
            assert_eq!(
                r.status.as_str(),
                get("expectedStatus").unwrap_or_default(),
                "case {}",
                get("name").unwrap_or("?")
            );
        }
    }

    #[test]
    fn mirrors_ts_classifier_cases() {
        assert_eq!(classify_liveness(U, Some(U), Some(200), None, None).status, LivenessStatus::Open);
        assert_eq!(classify_liveness(U, None, Some(404), None, None).status, LivenessStatus::Closed);
        assert_eq!(classify_liveness(U, None, Some(410), None, None).status, LivenessStatus::Closed);
        for s in [401, 403, 429, 500, 503] {
            assert_eq!(classify_liveness(U, None, Some(s), None, None).status, LivenessStatus::CouldNotTell, "HTTP {s}");
        }
        assert_eq!(classify_liveness(U, None, None, None, Some("ECONNREFUSED")).status, LivenessStatus::CouldNotTell);
        assert_eq!(
            classify_liveness(U, Some(U), Some(200), Some("This position is no longer accepting applications."), None).status,
            LivenessStatus::Closed
        );
        assert_eq!(
            classify_liveness(U, Some("https://boards.greenhouse.io/acme/jobs"), Some(200), None, None).status,
            LivenessStatus::Closed
        );
        assert_eq!(
            classify_liveness(U, Some("https://boards.greenhouse.io/acme/jobs/12345?utm_source=x"), Some(200), None, None).status,
            LivenessStatus::Open
        );
    }
}
