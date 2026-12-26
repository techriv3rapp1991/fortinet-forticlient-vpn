//! Static build info for Fortinet Forticlient Vpn.

pub const BUILD_VERSION: &str  = "v2.2.2";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "7166d4765a09";
pub const BUILD_TIMESTAMP: u64 = 1744858143;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fortinet Forticlient Vpn", BUILD_VERSION, BUILD_CHANNEL)
}
