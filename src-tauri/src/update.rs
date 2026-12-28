//! Asks GitHub for the number of the latest release and, only when the user asks for it,
//! downloads and installs that release. This is the only network access of the app.

use crate::commands::Belly;
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;
use tauri::AppHandle;
use tauri_plugin_updater::UpdaterExt;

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

/// Progress of an update, for the window.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// The version that will be installed. It may be newer than the one announced earlier.
    Version(String),
    /// Percent downloaded.
    Download(u8),
    /// Waits for a running scan, cleanup or move.
    Wait,
    Install,
}

/// Downloads the latest release, checks its signature, replaces the app and restarts it.
/// The address and the public key are in tauri.conf.json.
pub async fn install(app: AppHandle, belly: Arc<Belly>, tell: impl Fn(Step) + Send + 'static) -> Result<(), String> {
    let failed = |e: tauri_plugin_updater::Error| format!("update_not_installed: {e}");
    // No limit for the whole download, which can be slow, only for a connection that hangs.
    let updater = app.updater_builder().configure_client(|c| c.user_agent("GigaBelly").connect_timeout(Duration::from_secs(15)).read_timeout(Duration::from_secs(30)));
    let release = updater.build().map_err(failed)?.check().await.map_err(failed)?.ok_or("update_not_installed: no package")?;

    tell(Step::Version(release.version.clone()));
    tell(Step::Download(0));
    let (mut done, mut shown) = (0, 0);
    let progress = |n: usize, total: Option<u64>| {
        done += n as u64;
        let percent = total.filter(|&t| t > 0).map_or(0, |t| (done * 100 / t).min(100) as u8);
        if percent != shown {
            shown = percent;
            tell(Step::Download(percent));
        }
    };
    let package = release.download(progress, || ()).await.map_err(failed)?;

    let handle = app.clone();
    let work = move || {
        belly.pause_for_update(|| tell(Step::Wait), || {
            tell(Step::Install);
            belly.expect_version(&release.version)?;
            // Ends the process on Windows, where the installer starts the app again.
            release.install(package).map_err(failed).inspect_err(|_| drop(belly.expect_version("")))?;
            handle.request_restart();
            Ok(())
        })
    };
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| format!("crashed: {e}"))?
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
