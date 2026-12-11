//! Static build info for Analog Obsession Pre F00.

pub const BUILD_VERSION: &str  = "v3.4.14";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "8ee0a4b8d35c";
pub const BUILD_TIMESTAMP: u64 = 1746670531;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Analog Obsession Pre F00", BUILD_VERSION, BUILD_CHANNEL)
}
