//! Static build info for Output Portal Desktop 2.

pub const BUILD_VERSION: &str  = "v2.8.27";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "9580937b530e";
pub const BUILD_TIMESTAMP: u64 = 1764600228;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Output Portal Desktop 2", BUILD_VERSION, BUILD_CHANNEL)
}
