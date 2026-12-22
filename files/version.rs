//! Static build info for Image Line Toxic Biohazard.

pub const BUILD_VERSION: &str  = "v1.7.22";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "fc7f52480077";
pub const BUILD_TIMESTAMP: u64 = 1758565914;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Image Line Toxic Biohazard", BUILD_VERSION, BUILD_CHANNEL)
}
