//! Static build info for Fontlab Vi Mac 7.

pub const BUILD_VERSION: &str  = "v2.6.9";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "3dba2799e16e";
pub const BUILD_TIMESTAMP: u64 = 1729783654;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fontlab Vi Mac 7", BUILD_VERSION, BUILD_CHANNEL)
}
