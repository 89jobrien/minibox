//! `mbx upgrade` — self-update the mbx binary from GitHub releases.
//!
//! This command does NOT talk to the miniboxd daemon.  It contacts the GitHub
//! Releases API, compares the latest tag against the running binary version,
//! downloads and extracts the tarball for the current platform, and atomically
//! replaces the current executable.
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::doc_markdown,
        clippy::unwrap_in_result
    )
)]

use anyhow::{Context as _, Result};
use std::env;

use super::RequestError;

// ── Domain types ──────────────────────────────────────────────────────────────

/// Information about a GitHub release asset.
#[derive(Debug)]
pub struct ReleaseInfo {
    /// Version tag, e.g. `"v0.21.0"`.
    pub tag: String,
    /// Download URL for the tarball matching the current platform.
    pub asset_url: String,
}

/// Port: fetch release information from a remote source.
pub trait ReleaseProvider: Send + Sync {
    /// Return release info for `version` (e.g. `"v0.21.0"`), or the latest
    /// release when `version` is `None`.
    fn fetch_release(
        &self,
        version: Option<&str>,
        target_triple: &str,
    ) -> impl std::future::Future<Output = Result<ReleaseInfo>> + Send;
}

/// Port: download bytes from a URL.
pub trait AssetDownloader: Send + Sync {
    /// Downloads the release asset at the supplied URL.
    fn download(&self, url: &str) -> impl std::future::Future<Output = Result<Vec<u8>>> + Send;
}

// ── Domain logic ──────────────────────────────────────────────────────────────

/// Map (`std::env::consts::OS`, `std::env::consts::ARCH`) to a Rust target
/// triple used in release asset names.
pub fn target_triple() -> Result<String> {
    let os = env::consts::OS;
    let arch = env::consts::ARCH;
    match (os, arch) {
        ("linux", "x86_64") => Ok("x86_64-unknown-linux-musl".into()),
        ("linux", "aarch64") => Ok("aarch64-unknown-linux-musl".into()),
        ("macos", "aarch64") => Ok("aarch64-apple-darwin".into()),
        ("macos", "x86_64") => Ok("x86_64-apple-darwin".into()),
        other => Err(RequestError::UnsupportedPlatform {
            os: other.0.to_string(),
            arch: other.1.to_string(),
        }
        .into()),
    }
}

/// The action `mbx upgrade` should take for a pair of versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeDecision {
    /// The remote release is newer: download and install it.
    Upgrade,
    /// The versions are equal under semver precedence (build metadata ignored).
    UpToDate,
    /// The local build is newer than the latest release; never downgrade.
    LocalNewer,
    /// The remote tag is a pre-release older than the local build; never move
    /// back onto a pre-release.
    RefusePreRelease,
}

/// Compare the running binary version against a release tag using semver
/// precedence.
///
/// A leading `v` is accepted on either side. Build metadata (`+dirty`) does
/// not affect precedence, so `0.33.0+dirty` and `0.33.0` are up to date.
/// A local version that is not valid semver is an error rather than an
/// assumption, because guessing could trigger a destructive reinstall.
pub fn decide_upgrade(local: &str, remote_tag: &str) -> Result<UpgradeDecision, RequestError> {
    let local = parse_version(local)?;
    let remote = parse_version(remote_tag)?;

    Ok(match remote.cmp_precedence(&local) {
        std::cmp::Ordering::Greater => UpgradeDecision::Upgrade,
        std::cmp::Ordering::Equal => UpgradeDecision::UpToDate,
        std::cmp::Ordering::Less if !remote.pre.is_empty() => UpgradeDecision::RefusePreRelease,
        std::cmp::Ordering::Less => UpgradeDecision::LocalNewer,
    })
}

fn parse_version(raw: &str) -> Result<semver::Version, RequestError> {
    let bare = raw.strip_prefix('v').unwrap_or(raw);
    semver::Version::parse(bare).map_err(|_| RequestError::InvalidVersion {
        version: raw.to_string(),
    })
}

/// Core upgrade logic, generic over the two ports.  Extracted for unit-testing
/// without network access.
pub async fn run_upgrade<R, D>(
    dry_run: bool,
    version: Option<String>,
    current_version: &str,
    provider: &R,
    downloader: &D,
) -> Result<()>
where
    R: ReleaseProvider,
    D: AssetDownloader,
{
    let triple = target_triple().context("determine target triple")?;
    let release = provider
        .fetch_release(version.as_deref(), &triple)
        .await
        .map_err(|e| RequestError::ReleaseFetchFailed {
            reason: e.to_string(),
        })?;

    match decide_upgrade(current_version, &release.tag)? {
        UpgradeDecision::Upgrade => {}
        UpgradeDecision::UpToDate => {
            eprintln!("mbx is already up to date ({current_version})");
            return Ok(());
        }
        UpgradeDecision::LocalNewer => {
            eprintln!(
                "mbx {current_version} is newer than the latest release {}; nothing to do",
                release.tag
            );
            return Ok(());
        }
        UpgradeDecision::RefusePreRelease => {
            eprintln!(
                "refusing to downgrade {current_version} to pre-release {}",
                release.tag
            );
            return Ok(());
        }
    }

    if dry_run {
        eprintln!(
            "would upgrade {} -> {} ({})",
            current_version, release.tag, release.asset_url
        );
        return Ok(());
    }

    tracing::info!(
        current = current_version,
        latest = %release.tag,
        url = %release.asset_url,
        "upgrade: downloading release"
    );
    eprintln!("upgrading {} -> {}", current_version, release.tag);

    let bytes = downloader
        .download(&release.asset_url)
        .await
        .context("download asset")?;

    let (bin_path, _tmp_guard) =
        extract_binary(&bytes, &triple).context("extract binary from tarball")?;

    let current_exe = env::current_exe().context("locate current executable")?;
    replace_binary(&current_exe, &bin_path).map_err(|e| RequestError::BinaryReplaceFailed {
        reason: e.to_string(),
    })?;

    eprintln!("upgrade complete: {} -> {}", current_version, release.tag);
    Ok(())
}

/// Extract `mbx` binary from a gzipped tarball (bytes in memory).
/// Returns `(path_to_binary, _guard)` — the `TempDir` guard must be kept alive
/// until the caller is done with the extracted file.
fn extract_binary(bytes: &[u8], _triple: &str) -> Result<(std::path::PathBuf, tempfile::TempDir)> {
    use flate2::read::GzDecoder;

    let gz = GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(gz);
    let tmp_dir = tempfile::tempdir().context("create temp dir for extraction")?;

    for entry in archive.entries().context("read tar entries")? {
        let mut entry = entry.context("read tar entry")?;
        let entry_path = entry.path().context("tar entry path")?.into_owned();

        // Accept any file whose name component is `mbx` (or `mbx.exe`)
        let name = entry_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        if name == "mbx" || name == "mbx.exe" {
            let dest = tmp_dir.path().join(name);
            let mut dest_file = std::fs::File::create(&dest).context("create extraction target")?;
            std::io::copy(&mut entry, &mut dest_file).context("extract binary from tar")?;

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = dest_file
                    .metadata()
                    .context("stat extracted binary")?
                    .permissions();
                perms.set_mode(0o755);
                std::fs::set_permissions(&dest, perms).context("set executable permissions")?;
            }

            return Ok((dest, tmp_dir));
        }
    }
    Err(RequestError::BinaryNotInTarball.into())
}

/// Atomically replace `current_exe` with the new binary at `new_bin`.
fn replace_binary(current_exe: &std::path::Path, new_bin: &std::path::Path) -> Result<()> {
    // Write to a sibling temp file, then rename (atomic on POSIX).
    let parent = current_exe
        .parent()
        .context("current exe has no parent directory")?;
    let tmp_dest = parent.join(".mbx.new");
    std::fs::copy(new_bin, &tmp_dest).context("copy new binary to temp location")?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp_dest, std::fs::Permissions::from_mode(0o755))
            .context("set permissions on new binary")?;
    }

    std::fs::rename(&tmp_dest, current_exe).context("rename new binary over current")?;
    Ok(())
}

// ── Infrastructure adapter ────────────────────────────────────────────────────

fn build_client() -> Result<reqwest::Client> {
    let version = env!("CARGO_PKG_VERSION");
    reqwest::Client::builder()
        .user_agent(format!("mbx/{version}"))
        .build()
        .context("build HTTP client")
}

/// HTTP-backed release provider using the GitHub API.
pub struct GitHubReleaseProvider {
    client: reqwest::Client,
}

impl GitHubReleaseProvider {
    /// Creates a release provider with the shared HTTP client configuration.
    pub fn new() -> Result<Self> {
        Ok(Self {
            client: build_client()?,
        })
    }
}

impl ReleaseProvider for GitHubReleaseProvider {
    async fn fetch_release(
        &self,
        version: Option<&str>,
        target_triple: &str,
    ) -> Result<ReleaseInfo> {
        let url = match version {
            Some(v) => format!("https://api.github.com/repos/89jobrien/minibox/releases/tags/{v}"),
            None => "https://api.github.com/repos/89jobrien/minibox/releases/latest".to_string(),
        };

        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .context("send GitHub API request")?
            .error_for_status()
            .context("GitHub API returned error status")?;

        let body: serde_json::Value = resp.json().await.context("parse GitHub API response")?;

        let tag = body["tag_name"]
            .as_str()
            .context("missing tag_name in GitHub response")?
            .to_string();

        let expected_name = format!("minibox-{tag}-{target_triple}.tar.gz");
        let asset_url = body["assets"]
            .as_array()
            .context("missing assets array")?
            .iter()
            .find(|a| a["name"].as_str() == Some(&expected_name))
            .and_then(|a| a["browser_download_url"].as_str())
            .with_context(|| format!("no asset named {expected_name} in release {tag}"))?
            .to_string();

        Ok(ReleaseInfo { tag, asset_url })
    }
}

/// HTTP-backed asset downloader.
pub struct HttpAssetDownloader {
    client: reqwest::Client,
}

impl HttpAssetDownloader {
    /// Creates an asset downloader with the shared HTTP client configuration.
    pub fn new() -> Result<Self> {
        Ok(Self {
            client: build_client()?,
        })
    }
}

impl AssetDownloader for HttpAssetDownloader {
    async fn download(&self, url: &str) -> Result<Vec<u8>> {
        let bytes = self
            .client
            .get(url)
            .send()
            .await
            .context("send download request")?
            .error_for_status()
            .context("download returned error status")?
            .bytes()
            .await
            .context("read download response body")?;
        Ok(bytes.to_vec())
    }
}

// ── Public entry point ────────────────────────────────────────────────────────

/// Entry point called from `main.rs`.
pub async fn execute(dry_run: bool, version: Option<String>) -> Result<()> {
    let provider = GitHubReleaseProvider::new().context("create release provider")?;
    let downloader = HttpAssetDownloader::new().context("create asset downloader")?;
    let current = env!("CARGO_PKG_VERSION");
    run_upgrade(dry_run, version, current, &provider, &downloader).await
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::redundant_closure_for_method_calls,
    clippy::redundant_clone,
    clippy::single_char_pattern,
    clippy::uninlined_format_args,
    clippy::semicolon_if_nothing_returned,
    clippy::doc_markdown
)]
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // ── CLI parse tests (exercised from main.rs test module) ──

    // ── target_triple unit tests ──────────────────────────────────────────────

    /// Override OS/ARCH via constants and verify round-trip.  We cannot set
    /// `env::consts::OS` at runtime so we test the function on the current
    /// host and verify it returns a known non-empty string.
    #[test]
    fn target_triple_returns_nonempty_string() {
        // On the CI host (macOS aarch64 or Linux x86_64) this must succeed.
        let t = target_triple();
        assert!(t.is_ok(), "target_triple failed: {:?}", t.err());
        let triple = t.unwrap();
        assert_ne!(triple, "");
        // Must contain a known OS substring
        assert!(
            triple.contains("linux") || triple.contains("darwin"),
            "unexpected triple: {}",
            triple
        );
    }

    #[test]
    fn target_triple_known_values() {
        // We test the mapping logic by inspecting the current host.
        let os = env::consts::OS;
        let arch = env::consts::ARCH;
        let triple = target_triple().unwrap();
        match (os, arch) {
            ("linux", "x86_64") => assert_eq!(triple, "x86_64-unknown-linux-musl"),
            ("linux", "aarch64") => assert_eq!(triple, "aarch64-unknown-linux-musl"),
            ("macos", "aarch64") => assert_eq!(triple, "aarch64-apple-darwin"),
            ("macos", "x86_64") => assert_eq!(triple, "x86_64-apple-darwin"),
            _ => {} // unsupported platform — function would have errored above
        }
    }

    // ── In-memory test doubles ────────────────────────────────────────────────

    struct MockProvider {
        tag: String,
        asset_url: String,
    }

    impl ReleaseProvider for MockProvider {
        fn fetch_release(
            &self,
            _version: Option<&str>,
            _triple: &str,
        ) -> impl std::future::Future<Output = Result<ReleaseInfo>> + Send {
            std::future::ready(Ok(ReleaseInfo {
                tag: self.tag.clone(),
                asset_url: self.asset_url.clone(),
            }))
        }
    }

    struct MockDownloader {
        bytes: Vec<u8>,
    }

    impl AssetDownloader for MockDownloader {
        fn download(
            &self,
            _url: &str,
        ) -> impl std::future::Future<Output = Result<Vec<u8>>> + Send {
            std::future::ready(Ok(self.bytes.clone()))
        }
    }

    // ── Version comparison tests ──────────────────────────────────────────────

    #[tokio::test]
    async fn already_up_to_date_returns_ok() {
        let provider = MockProvider {
            tag: "v1.2.3".into(),
            asset_url: "https://example.com/asset.tar.gz".into(),
        };
        let downloader = MockDownloader { bytes: vec![] };
        // Use the same version as the "latest" release
        let result = run_upgrade(false, None, "1.2.3", &provider, &downloader).await;
        assert!(result.is_ok(), "expected Ok but got: {:?}", result.err());
    }

    #[tokio::test]
    async fn dry_run_does_not_download() {
        static DOWNLOADED: Mutex<bool> = Mutex::new(false);

        struct TrackingDownloader;
        impl AssetDownloader for TrackingDownloader {
            fn download(
                &self,
                _url: &str,
            ) -> impl std::future::Future<Output = Result<Vec<u8>>> + Send {
                *DOWNLOADED.lock().unwrap() = true;
                std::future::ready(Ok(vec![]))
            }
        }

        let provider = MockProvider {
            tag: "v9.9.9".into(),
            asset_url: "https://example.com/asset.tar.gz".into(),
        };
        let result = run_upgrade(true, None, "0.0.1", &provider, &TrackingDownloader).await;
        assert!(result.is_ok());
        assert!(!*DOWNLOADED.lock().unwrap(), "dry_run should not download");
    }

    // ── Semver ordering tests (issue #588) ────────────────────────────────────

    #[test]
    fn equal_versions_are_up_to_date() {
        assert_eq!(
            decide_upgrade("0.33.0", "v0.33.0").unwrap(),
            UpgradeDecision::UpToDate
        );
    }

    #[test]
    fn newer_local_build_is_reported_as_newer() {
        assert_eq!(
            decide_upgrade("0.34.0", "v0.33.0").unwrap(),
            UpgradeDecision::LocalNewer
        );
    }

    #[test]
    fn older_local_build_upgrades() {
        assert_eq!(
            decide_upgrade("0.32.0", "v0.33.0").unwrap(),
            UpgradeDecision::Upgrade
        );
    }

    #[test]
    fn release_candidate_to_final_release_upgrades() {
        assert_eq!(
            decide_upgrade("0.33.0-rc1", "v0.33.0").unwrap(),
            UpgradeDecision::Upgrade
        );
    }

    #[test]
    fn release_candidate_to_newer_release_candidate_upgrades() {
        assert_eq!(
            decide_upgrade("0.33.0-rc1", "v0.33.0-rc2").unwrap(),
            UpgradeDecision::Upgrade
        );
    }

    #[test]
    fn final_release_to_release_candidate_refuses() {
        assert_eq!(
            decide_upgrade("0.33.0", "v0.33.0-rc1").unwrap(),
            UpgradeDecision::RefusePreRelease
        );
    }

    #[test]
    fn build_metadata_is_neither_upgrade_nor_downgrade() {
        assert_eq!(
            decide_upgrade("0.33.0+dirty", "v0.33.0").unwrap(),
            UpgradeDecision::UpToDate
        );
    }

    #[test]
    fn unparseable_local_version_is_an_error() {
        let err = decide_upgrade("not-a-version", "v0.33.0").expect_err("must reject");
        assert!(
            matches!(err, RequestError::InvalidVersion { .. }),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn unparseable_release_tag_is_an_error() {
        let err = decide_upgrade("0.33.0", "nightly").expect_err("must reject");
        assert!(
            matches!(err, RequestError::InvalidVersion { .. }),
            "unexpected error: {err:?}"
        );
    }

    #[tokio::test]
    async fn local_newer_refuses_without_downloading() {
        static DOWNLOADED: Mutex<bool> = Mutex::new(false);
        *DOWNLOADED.lock().unwrap() = false;

        struct TrackingDownloader;
        impl AssetDownloader for TrackingDownloader {
            fn download(
                &self,
                _url: &str,
            ) -> impl std::future::Future<Output = Result<Vec<u8>>> + Send {
                *DOWNLOADED.lock().unwrap() = true;
                std::future::ready(Ok(vec![]))
            }
        }

        let provider = MockProvider {
            tag: "v0.33.0".into(),
            asset_url: "https://example.com/asset.tar.gz".into(),
        };
        let result = run_upgrade(false, None, "0.34.0", &provider, &TrackingDownloader).await;
        assert!(result.is_ok(), "expected Ok but got: {:?}", result.err());
        assert!(
            !*DOWNLOADED.lock().unwrap(),
            "must not download a downgrade"
        );
    }

    #[tokio::test]
    async fn downgrade_to_release_candidate_refuses_without_downloading() {
        static DOWNLOADED: Mutex<bool> = Mutex::new(false);
        *DOWNLOADED.lock().unwrap() = false;

        struct TrackingDownloader;
        impl AssetDownloader for TrackingDownloader {
            fn download(
                &self,
                _url: &str,
            ) -> impl std::future::Future<Output = Result<Vec<u8>>> + Send {
                *DOWNLOADED.lock().unwrap() = true;
                std::future::ready(Ok(vec![]))
            }
        }

        let provider = MockProvider {
            tag: "v0.33.0-rc1".into(),
            asset_url: "https://example.com/asset.tar.gz".into(),
        };
        let result = run_upgrade(false, None, "0.33.0", &provider, &TrackingDownloader).await;
        assert!(result.is_ok(), "expected Ok but got: {:?}", result.err());
        assert!(
            !*DOWNLOADED.lock().unwrap(),
            "must not move back onto a pre-release"
        );
    }
}
