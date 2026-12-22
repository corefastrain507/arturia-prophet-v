//! Static build info for Arturia Prophet V.

pub const BUILD_VERSION: &str  = "v4.9.28";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "63ef3a1f123f";
pub const BUILD_TIMESTAMP: u64 = 1792946357;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arturia Prophet V", BUILD_VERSION, BUILD_CHANNEL)
}
