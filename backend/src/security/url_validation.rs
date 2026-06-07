use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

use ipnet::{Ipv4Net, Ipv6Net};
use url::Url;

use crate::error::{AppError, AppResult};

const BLOCKED_HOSTS: &[&str] = &[
    "localhost",
    "127.0.0.1",
    "0.0.0.0",
    "::1",
    "[::1]",
    "metadata.google.internal",
    "169.254.169.254",
];

fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let blocked: [Ipv4Net; 6] = [
                Ipv4Net::new(Ipv4Addr::new(10, 0, 0, 0), 8).unwrap(),
                Ipv4Net::new(Ipv4Addr::new(172, 16, 0, 0), 12).unwrap(),
                Ipv4Net::new(Ipv4Addr::new(192, 168, 0, 0), 16).unwrap(),
                Ipv4Net::new(Ipv4Addr::new(127, 0, 0, 0), 8).unwrap(),
                Ipv4Net::new(Ipv4Addr::new(169, 254, 0, 0), 16).unwrap(),
                Ipv4Net::new(Ipv4Addr::new(0, 0, 0, 0), 8).unwrap(),
            ];
            blocked.iter().any(|net| net.contains(&v4))
        }
        IpAddr::V6(v6) => {
            let blocked: [Ipv6Net; 2] = [
                Ipv6Net::new(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1), 128).unwrap(),
                Ipv6Net::new(Ipv6Addr::new(0xfc00, 0, 0, 0, 0, 0, 0, 0), 7).unwrap(),
            ];
            blocked.iter().any(|net| net.contains(&v6))
        }
    }
}

pub fn validate_url(input: &str) -> AppResult<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AppError::BadRequest("URL is required".into()));
    }

    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };

    let parsed = Url::parse(&with_scheme)
        .map_err(|_| AppError::BadRequest("Invalid URL format".into()))?;

    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        return Err(AppError::BadRequest(
            "Only http and https URLs are allowed".into(),
        ));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::BadRequest("URL must have a host".into()))?;

    let host_lower = host.to_lowercase();
    if BLOCKED_HOSTS.iter().any(|h| host_lower == *h) {
        return Err(AppError::BadRequest(
            "Cannot scan localhost or internal addresses".into(),
        ));
    }

    if host_lower.ends_with(".local") || host_lower.ends_with(".internal") {
        return Err(AppError::BadRequest(
            "Cannot scan internal network addresses".into(),
        ));
    }

    if let Ok(ip) = IpAddr::from_str(host) {
        if is_private_ip(ip) {
            return Err(AppError::BadRequest(
                "Cannot scan private IP addresses".into(),
            ));
        }
    }

    Ok(parsed.to_string())
}

pub fn normalize_url(input: &str, base: &str) -> Option<String> {
    if input.starts_with('#') || input.starts_with("mailto:") || input.starts_with("tel:") {
        return None;
    }

    let resolved = if input.starts_with("http://") || input.starts_with("https://") {
        input.to_string()
    } else if let Ok(base_url) = Url::parse(base) {
        base_url.join(input).ok()?.to_string()
    } else {
        return None;
    };

    let parsed = Url::parse(&resolved).ok()?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return None;
    }

    let base_parsed = Url::parse(base).ok()?;
    if parsed.host_str() != base_parsed.host_str() {
        return None;
    }

    let mut normalized = parsed.clone();
    normalized.set_fragment(None);
    normalized.set_query(None);
    Some(normalized.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_localhost() {
        assert!(validate_url("http://localhost").is_err());
        assert!(validate_url("http://127.0.0.1").is_err());
    }

    #[test]
    fn accepts_public_url() {
        assert!(validate_url("https://example.com").is_ok());
    }
}
