//! Static build info for Ansys Cfx 2024 R2.

pub const BUILD_VERSION: &str  = "v1.9.29";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "109577f7fa66";
pub const BUILD_TIMESTAMP: u64 = 1736693694;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ansys Cfx 2024 R2", BUILD_VERSION, BUILD_CHANNEL)
}
