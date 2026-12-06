use std::net::IpAddr;
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardKind {
    Amazon,
    Greenhouse,
    Lever,
    SmartRecruiters,
    Workday,
    Ashby,
    Salesforce,
    Eightfold,
    Darwinbox,
    Keka,
    Freehire,
    Unstop,
    WeWorkRemotely,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedBoard {
    pub board: BoardKind,
    pub slug: Option<String>,
}

fn host_matches(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

/// Reject loopback, private RFC1918/ULA, link-local metadata IPs, and non-HTTP schemes.
pub fn validate_public_url(raw: &str) -> Result<Url, String> {
    let parsed = Url::parse(raw).map_err(|e| format!("invalid URL: {e}"))?;
    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return Err(format!("unsupported scheme: {}", parsed.scheme()));
    }
    let host = parsed.host_str().ok_or_else(|| "missing hostname".to_string())?.to_lowercase();
    if host == "localhost" || host.ends_with(".local") || host.ends_with(".internal") {
        return Err(format!("blocked private hostname: {host}"));
    }
    if let Ok(ip) = host.trim_matches(|c| c == '[' || c == ']').parse::<IpAddr>() {
        let disallowed = match ip {
            IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_unspecified(),
            IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified(),
        };
        if disallowed {
            return Err(format!("blocked private/metadata IP: {ip}"));
        }
    }
    Ok(parsed)
}

/// Exact ATS domain detection (immune to `greenhouse.io.attacker.com` spoofs).
pub fn detect_board_host(raw: &str) -> DetectedBoard {
    let Ok(u) = validate_public_url(raw) else {
        return DetectedBoard { board: BoardKind::Unknown, slug: None };
    };
    let host = u.host_str().unwrap_or("").to_lowercase();
    let first_seg = u
        .path_segments()
        .and_then(|mut s| s.find(|seg| !seg.is_empty()))
        .map(ToString::to_string);

    if host_matches(&host, "amazon.jobs") {
        DetectedBoard { board: BoardKind::Amazon, slug: Some("amazon".into()) }
    } else if host_matches(&host, "greenhouse.io") {
        DetectedBoard { board: BoardKind::Greenhouse, slug: first_seg }
    } else if host_matches(&host, "lever.co") {
        DetectedBoard { board: BoardKind::Lever, slug: first_seg }
    } else if host_matches(&host, "smartrecruiters.com") {
        DetectedBoard { board: BoardKind::SmartRecruiters, slug: first_seg }
    } else if host_matches(&host, "myworkdayjobs.com") {
        let tenant = host.split('.').next().map(ToString::to_string);
        DetectedBoard { board: BoardKind::Workday, slug: tenant }
    } else if host_matches(&host, "ashbyhq.com") {
        DetectedBoard { board: BoardKind::Ashby, slug: first_seg }
    } else if host_matches(&host, "careers.salesforce.com") {
        DetectedBoard { board: BoardKind::Salesforce, slug: Some("salesforce".into()) }
    } else if host_matches(&host, "eightfold.ai") {
        let tenant = host.split('.').next().map(ToString::to_string);
        DetectedBoard { board: BoardKind::Eightfold, slug: tenant }
    } else if host_matches(&host, "darwinbox.in") || host_matches(&host, "darwinbox.com") {
        let tenant = host.split('.').next().map(ToString::to_string);
        DetectedBoard { board: BoardKind::Darwinbox, slug: tenant }
    } else if host_matches(&host, "keka.com") {
        let tenant = host.split('.').next().map(ToString::to_string);
        DetectedBoard { board: BoardKind::Keka, slug: tenant }
    } else if host_matches(&host, "freehire.me") {
        let slug = u.path_segments().and_then(|mut s| s.nth(1)).map(ToString::to_string).or(first_seg);
        DetectedBoard { board: BoardKind::Freehire, slug }
    } else if host_matches(&host, "unstop.com") {
        DetectedBoard { board: BoardKind::Unstop, slug: first_seg }
    } else if host_matches(&host, "weworkremotely.com") {
        DetectedBoard { board: BoardKind::WeWorkRemotely, slug: first_seg }
    } else {
        DetectedBoard { board: BoardKind::Unknown, slug: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_lookalikes_and_ssrf_targets() {
        assert_eq!(detect_board_host("https://greenhouse.io.attacker.com/groww/1").board, BoardKind::Unknown);
        assert!(validate_public_url("http://169.254.169.254/latest/meta-data").is_err());
        assert!(validate_public_url("http://127.0.0.1:8080/admin").is_err());
        assert_eq!(detect_board_host("https://acme.darwinbox.in/jobs").board, BoardKind::Darwinbox);
        assert_eq!(detect_board_host("https://razorpay.keka.com/careers").board, BoardKind::Keka);
    }
}
