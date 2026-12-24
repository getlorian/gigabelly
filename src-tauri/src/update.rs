//! Asks GitHub for the number of the latest release. This is the only network access
//! of the app. Nothing is downloaded or installed; the user opens the release page.

use std::time::Duration;

/// Redirects to the page of the latest release, whose address ends with its tag. The
/// API would answer too, but its hourly limit is shared by everyone behind an address.
pub const PAGE: &str = "https://github.com/getlorian/gigabelly/releases/latest";

/// Parses "v1.2.3" or "1.2.3". Anything else, such as a pre-release, is ignored.
fn parse(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.strip_prefix('v').unwrap_or(tag).split('.').map(|p| p.bytes().all(|b| b.is_ascii_digit()).then(|| p.parse().ok())?);
    let v = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(v)
}

/// Returns the version in `tag` if it is newer than `current`.
pub fn newer(tag: &str, current: &str) -> Option<String> {
    let v = parse(tag)?;
    (v > parse(current)?).then(|| v.map(|n| n.to_string()).join("."))
}

/// Returns the latest version if it is newer than this one. No release counts as none.
pub fn check() -> Result<Option<String>, String> {
    Ok(latest_tag(PAGE)?.and_then(|tag| newer(&tag, env!("CARGO_PKG_VERSION"))))
}

/// Reads the tag from the redirect without following it.
fn latest_tag(page: &str) -> Result<Option<String>, String> {
    let tls = ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .https_only(true)
        .max_redirects(0)
        .max_redirects_will_error(false)
        // Carries no version or identifier.
        .user_agent("GigaBelly")
        .tls_config(tls)
        .build()
        .into();
    let reply = match agent.head(page).call() {
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        r => r.map_err(|e| format!("update_failed: {e}"))?,
    };
    let to = reply.headers().get("location").and_then(|v| v.to_str().ok());
    Ok(to.and_then(|to| to.split_once("/releases/tag/")).map(|(_, tag)| tag.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Needs a network connection: `cargo test asks_github -- --ignored`.
    #[test]
    #[ignore]
    fn asks_github() {
        check().unwrap();
        let other = latest_tag("https://github.com/tauri-apps/tauri/releases/latest").unwrap();
        assert!(other.is_some_and(|tag| !tag.is_empty()));
    }
    #[test]
    fn compares_numbers() {
        assert_eq!(newer("v0.11.0", "0.10.9").as_deref(), Some("0.11.0"));
        assert_eq!(newer("0.10.10", "0.10.9").as_deref(), Some("0.10.10"));
        for same_or_odd in ["v0.10.9", "v0.9.12", "v1.0", "v1.0.0-beta.1", "v1.0.0.1", "", "latest", "v1..2", "v+1.0.0", "v99999999999.0.0"] {
            assert_eq!(newer(same_or_odd, "0.10.9"), None, "{same_or_odd}");
        }
    }
}
