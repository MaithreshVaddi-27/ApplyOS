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

fn is_disallowed_ipv4(v4: std::net::Ipv4Addr) -> bool {
    let [o0, o1, o2, _] = v4.octets();
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        || o0 == 0 // 0.0.0.0/8 "this network"
        || (o0 == 100 && (64..=127).contains(&o1)) // 100.64.0.0/10 CGNAT
        || (o0 == 192 && o1 == 0 && o2 == 2) // TEST-NET-1
        || (o0 == 198 && (o1 == 18 || o1 == 19)) // Benchmarking
        || (o0 == 198 && o1 == 51 && o2 == 100) // TEST-NET-2
        || (o0 == 203 && o1 == 0 && o2 == 113) // TEST-NET-3
}

fn is_disallowed_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_disallowed_ipv4(v4),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_disallowed_ipv4(mapped);
            }
            let seg0 = v6.segments()[0];
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (seg0 & 0xfe00) == 0xfc00 // fc00::/7 Unique Local (ULA)
                || (seg0 & 0xffc0) == 0xfe80 // fe80::/10 Unicast Link-Local
        }
    }
}

/// Reject loopback, private RFC1918/ULA/CGNAT, link-local metadata IPs, and non-HTTP schemes.
pub fn validate_public_url(raw: &str) -> Result<Url, String> {
    let parsed = Url::parse(raw).map_err(|e| format!("invalid URL: {e}"))?;
    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return Err(format!("unsupported scheme: {}", parsed.scheme()));
    }
    let host = parsed.host_str().ok_or_else(|| "missing hostname".to_string())?.to_lowercase();
    let trimmed_host = host.trim_end_matches('.');
    if trimmed_host == "localhost"
        || trimmed_host.ends_with(".localhost")
        || trimmed_host.ends_with(".local")
        || trimmed_host.ends_with(".internal")
    {
        return Err(format!("blocked private hostname: {host}"));
    }
    if let Ok(ip) = trimmed_host.trim_matches(|c| c == '[' || c == ']').parse::<IpAddr>() {
        if is_disallowed_ip(ip) {
            return Err(format!("blocked private/metadata IP: {ip}"));
        }
    }
    Ok(parsed)
}

/// Phase G: true when any resolved address is disallowed (SSRF via a public
/// hostname that resolves to a private/metadata IP). Empty input is allowed
/// here — callers treat "no addresses" as their own failure mode.
pub fn any_disallowed_ip(ips: &[IpAddr]) -> bool {
    ips.iter().any(|ip| is_disallowed_ip(*ip))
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
    fn resolved_ip_gate_catches_private_targets() {
        use std::net::Ipv4Addr;
        // Public hostname resolving (in part) to private/metadata space.
        assert!(any_disallowed_ip(&[IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34)), IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))]));
        assert!(any_disallowed_ip(&[IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254))]));
        assert!(any_disallowed_ip(&[IpAddr::V4(Ipv4Addr::new(10, 0, 0, 5))]));
        assert!(any_disallowed_ip(&["::ffff:127.0.0.1".parse().unwrap()]));
        assert!(!any_disallowed_ip(&[IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34))]));
        assert!(!any_disallowed_ip(&[]));
    }

    #[test]
    fn blocks_lookalikes_and_ssrf_targets() {
        assert_eq!(detect_board_host("https://greenhouse.io.attacker.com/groww/1").board, BoardKind::Unknown);
        assert!(validate_public_url("http://169.254.169.254/latest/meta-data").is_err());
        assert!(validate_public_url("http://127.0.0.1:8080/admin").is_err());
        assert!(validate_public_url("http://[::ffff:127.0.0.1]/admin").is_err());
        assert!(validate_public_url("http://[fe80::1]/").is_err());
        assert!(validate_public_url("http://[fc00::1]/").is_err());
        assert!(validate_public_url("http://100.64.0.1/").is_err());
        assert_eq!(detect_board_host("https://acme.darwinbox.in/jobs").board, BoardKind::Darwinbox);
        assert_eq!(detect_board_host("https://razorpay.keka.com/careers").board, BoardKind::Keka);
    }
}
