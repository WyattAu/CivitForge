//! SSRF guard for webhook egress (Round 3, Iteration 22; REQ-CORE-001).
//!
//! Webhook targets are user-supplied. Without validation, a webhook is an
//! SSRF primitive: it can reach loopback services, cloud metadata endpoints
//! (169.254.169.254), and internal RFC1918 space from the forge's network
//! position. `validate_webhook_url` rejects reserved destinations before any
//! request is issued. Proof: `CivitforgeProofs/proof_webhook.lean`
//! (`guard_accepts_implies_not_reserved`).

#![forbid(unsafe_code)]

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SsrfError {
    #[error("webhook URL must use http or https")]
    SchemeNotAllowed,
    #[error("webhook URL has no host")]
    MissingHost,
    #[error("webhook host {host} resolves to a reserved range (SSRF guard)")]
    ReservedHost { host: String },
}

/// Host classes that must never be reachable from webhook egress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostClass {
    Public,
    Loopback,
    LinkLocal,
    PrivateV4,
    Unspecified,
    UniqueLocal,
}

/// Classify a literal IP host string (both v4 and v6 forms).
pub fn classify_ip(host: &str) -> Option<HostClass> {
    // Strip brackets from [v6] literals.
    let h = host.trim_start_matches('[').trim_end_matches(']');
    if h == "::" || h == "::1" || h.starts_with("::1%") {
        return Some(if h == "::" {
            HostClass::Unspecified
        } else {
            HostClass::Loopback
        });
    }
    if h.starts_with("fe80:") || h.starts_with("FE80:") {
        return Some(HostClass::LinkLocal);
    }
    if h.starts_with("fc") || h.starts_with("fc0") || h.starts_with("fd") {
        return Some(HostClass::UniqueLocal);
    }
    let parts: Vec<&str> = h.split('.').collect();
    if parts.len() != 4 {
        return None; // hostname, not a dotted-quad IP
    }
    let octets: Result<Vec<u8>, _> = parts.iter().map(|p| p.parse::<u8>()).collect();
    let o = octets.ok()?;
    match (o[0], o[1]) {
        (127, _) => Some(HostClass::Loopback),
        (10, _) | (192, 168) => Some(HostClass::PrivateV4),
        (172, 16..=31) => Some(HostClass::PrivateV4),
        (169, 254) => Some(HostClass::LinkLocal),
        (0, _) => Some(HostClass::Unspecified),
        _ => Some(HostClass::Public),
    }
}

/// Well-known hostnames that must be rejected even though they are not IPs
/// (they resolve to reserved ranges at delivery time; DNS pinning is the
/// delivery-layer's remaining obligation — see YP-CORE-WEBHOOK-006).
pub fn is_metadata_hostname(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    h == "metadata.google.internal"
        || h == "metadata.goog"
        || h.ends_with(".internal")
        || h.ends_with(".localhost")
        || h == "localhost"
}

/// Extract the host component of a URL string (scheme://host[:port]/...).
pub fn url_host(url: &str) -> Option<&str> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    // Drop userinfo if present.
    let hostport = authority.rsplit('@').next()?;
    let host = hostport
        .strip_prefix('[')
        .map(|h| h.split(']').next().unwrap_or(h))
        .unwrap_or_else(|| hostport.split(':').next().unwrap_or(hostport));
    if host.is_empty() { None } else { Some(host) }
}

fn url_scheme(url: &str) -> Option<&str> {
    url.split_once("://").map(|(scheme, _)| scheme)
}

/// Validate a webhook destination. `allow_private` is the deployment-level
/// opt-in for internal receivers (documented escape hatch, REQ-CORE-001);
/// metadata hostnames are rejected unconditionally.
pub fn validate_webhook_url(url: &str, allow_private: bool) -> Result<(), SsrfError> {
    match url_scheme(url) {
        Some("http") | Some("https") => {}
        _ => return Err(SsrfError::SchemeNotAllowed),
    }
    let host = url_host(url).ok_or(SsrfError::MissingHost)?;
    if is_metadata_hostname(host) {
        return Err(SsrfError::ReservedHost {
            host: host.to_string(),
        });
    }
    if allow_private {
        return Ok(());
    }
    match classify_ip(host) {
        Some(HostClass::Public) | None => Ok(()),
        Some(class) => Err(SsrfError::ReservedHost {
            host: format!("{host} ({class:?})"),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_metadata_and_internal_hosts() {
        assert!(matches!(
            validate_webhook_url("http://metadata.google.internal/x", false),
            Err(SsrfError::ReservedHost { .. })
        ));
        assert!(matches!(
            validate_webhook_url("https://db.internal:5432/hook", false),
            Err(SsrfError::ReservedHost { .. })
        ));
        assert!(matches!(
            validate_webhook_url("http://localhost:8080/", false),
            Err(SsrfError::ReservedHost { .. })
        ));
    }

    #[test]
    fn rejects_reserved_ip_ranges() {
        for url in [
            "http://127.0.0.1:9090/hook",
            "http://10.0.0.5/hook",
            "http://192.168.1.1/hook",
            "http://172.16.0.9/hook",
            "http://169.254.169.254/latest/meta-data/",
            "http://[::1]/hook",
            "http://[fe80::1]/hook",
            "http://0.0.0.0/hook",
        ] {
            assert!(
                matches!(
                    validate_webhook_url(url, false),
                    Err(SsrfError::ReservedHost { .. })
                ),
                "must reject {url}"
            );
        }
    }

    #[test]
    fn rejects_non_http_schemes() {
        assert_eq!(
            validate_webhook_url("file:///etc/passwd", false),
            Err(SsrfError::SchemeNotAllowed)
        );
        assert_eq!(
            validate_webhook_url("gopher://internal/x", false),
            Err(SsrfError::SchemeNotAllowed)
        );
    }

    #[test]
    fn accepts_public_destinations() {
        assert!(validate_webhook_url("https://hooks.example.com/civitforge", false).is_ok());
        assert!(validate_webhook_url("http://93.184.216.34/hook", false).is_ok());
        // Bracketed public IPv6.
        assert!(
            validate_webhook_url("http://[2606:2800:220:1:248:1893:25c8:1946]/h", false).is_ok()
        );
    }

    #[test]
    fn allow_private_opt_in_still_rejects_metadata() {
        assert!(validate_webhook_url("http://10.0.0.5/hook", true).is_ok());
        assert!(matches!(
            validate_webhook_url("http://metadata.google.internal/x", true),
            Err(SsrfError::ReservedHost { .. })
        ));
    }

    #[test]
    fn userinfo_and_ipv6_brackets_handled() {
        assert!(matches!(
            validate_webhook_url("http://user@127.0.0.1/hook", false),
            Err(SsrfError::ReservedHost { .. })
        ));
        assert!(matches!(
            validate_webhook_url("http://user@[fd00::1]/hook", false),
            Err(SsrfError::ReservedHost { .. })
        ));
    }
}
