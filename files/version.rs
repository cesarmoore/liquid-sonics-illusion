//! Static build info for Liquid Sonics Illusion.

pub const BUILD_VERSION: &str  = "v3.5.13";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "cac38525c18c";
pub const BUILD_TIMESTAMP: u64 = 1726453151;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Liquid Sonics Illusion", BUILD_VERSION, BUILD_CHANNEL)
}
