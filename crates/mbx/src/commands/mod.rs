//! CLI command modules.
//!
//! Each module implements a single subcommand using the [`minibox_core::client`] library
//! to communicate with the daemon. The [`DaemonClient`] abstraction handles socket
//! connection and protocol formatting.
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

use anyhow::Context as _;
use miette::Diagnostic;
use minibox_core::client::DaemonClient;
use minibox_core::protocol::{DaemonRequest, DaemonResponse};
use thiserror::Error;

/// Errors returned when a daemon request produces an unexpected or error response.
#[derive(Debug, Error, Diagnostic)]
pub enum RequestError {
    #[error("{message}")]
    #[diagnostic(code(mbx::daemon_error), help("check container state with: mbx ps"))]
    DaemonError { message: String },

    #[error("unexpected response from daemon: {response}")]
    #[diagnostic(code(mbx::unexpected_response))]
    UnexpectedResponse { response: String },

    #[error("no response from daemon")]
    #[diagnostic(
        code(mbx::no_response),
        help("check that miniboxd is running: systemctl status miniboxd")
    )]
    NoResponse,

    /// The current host OS/architecture has no pre-built release asset.
    #[error("unsupported platform: {os}/{arch}")]
    #[diagnostic(
        code(mbx::upgrade::unsupported_platform),
        help(
            "mbx upgrade supports linux/x86_64, linux/aarch64, macos/aarch64, and macos/x86_64; \
             build from source for other platforms"
        )
    )]
    UnsupportedPlatform { os: String, arch: String },

    /// The GitHub Releases API call failed or returned unexpected JSON.
    #[error("failed to fetch release information: {reason}")]
    #[diagnostic(
        code(mbx::upgrade::release_fetch_failed),
        help(
            "check your internet connection; to pin a specific version use: mbx upgrade --version \
             <tag>"
        )
    )]
    ReleaseFetchFailed { reason: String },

    /// A version string was not valid semver.
    #[error("invalid version: {version}")]
    #[diagnostic(
        code(mbx::upgrade::invalid_version),
        help(
            "versions must be semver, e.g. 0.33.0 or v0.33.0-rc1; check the release tag and the \
             version the mbx binary was built from"
        )
    )]
    InvalidVersion { version: String },

    /// The downloaded tarball did not contain an `mbx` binary.
    #[error("mbx binary not found in release tarball")]
    #[diagnostic(
        code(mbx::upgrade::binary_not_in_tarball),
        help("the release tarball did not contain an 'mbx' binary — try a different version")
    )]
    BinaryNotInTarball,

    /// The binary could not be written to the install location.
    #[error("failed to replace binary: {reason}")]
    #[diagnostic(
        code(mbx::upgrade::binary_replace_failed),
        help(
            "ensure you have write permission to the directory containing the mbx binary, or \
             re-run with sudo"
        )
    )]
    BinaryReplaceFailed { reason: String },
}

/// Send a single request to the daemon and handle the standard
/// `Success / Error / unexpected / no-response` response pattern.
///
/// Used by simple one-shot commands (stop, rm, pause, resume, rmi) that
/// differ only in which [`DaemonRequest`] variant they send.
pub async fn send_request(
    request: DaemonRequest,
    socket_path: &std::path::Path,
) -> anyhow::Result<()> {
    let client = DaemonClient::with_socket(socket_path);
    let mut stream = client
        .call(request)
        .await
        .context("failed to call daemon")?;

    if let Some(response) = stream.next().await.context("stream error")? {
        match response {
            DaemonResponse::Success { message } => {
                println!("{message}");
                Ok(())
            }
            DaemonResponse::ContainerPaused { id } => {
                println!("{id} paused");
                Ok(())
            }
            DaemonResponse::ContainerResumed { id } => {
                println!("{id} resumed");
                Ok(())
            }
            DaemonResponse::Error { message } => Err(RequestError::DaemonError { message }.into()),
            other => Err(RequestError::UnexpectedResponse {
                response: format!("{other:?}"),
            }
            .into()),
        }
    } else {
        Err(RequestError::NoResponse.into())
    }
}

pub mod build;
pub mod capabilities;
pub mod commit;
pub mod diagnose;
pub mod doctor;
pub mod events;
pub mod exec;
pub mod images;
pub mod load;
pub mod logs;
pub mod manifest;
pub mod monitor;
pub mod pause;
pub mod pipeline;
pub mod prune;
pub mod ps;
pub mod pull;
pub mod push;
pub mod resume;
pub mod rm;
pub mod rmi;
pub mod run;
pub mod sandbox;
pub mod search;
pub mod snapshot;
pub mod stop;
#[cfg(feature = "tui")]
pub mod tui;
pub mod update;
pub mod upgrade;

/// Shared async test helpers for command unit tests.
///
/// Each command module imports these via `use super::test_helpers::*` inside
/// its `#[cfg(test)] mod tests` block — avoiding the `serve_once` copy-paste
/// that was previously duplicated across every module.
#[cfg(test)]
pub mod test_helpers {
    use minibox_core::protocol::DaemonResponse;
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::UnixListener;

    /// Bind a Unix socket at `socket_path`, accept one connection, read one
    /// newline-delimited request, write back `response` as a JSON line, then
    /// close.  Intended to be spawned as a background task before the test
    /// calls `execute(...)`.
    pub async fn serve_once(socket_path: &Path, response: DaemonResponse) {
        let listener = UnixListener::bind(socket_path).unwrap();
        let (stream, _) = listener.accept().await.unwrap();
        let (read_half, mut write_half) = tokio::io::split(stream);
        let mut reader = BufReader::new(read_half);
        let mut line = String::new();
        reader.read_line(&mut line).await.unwrap();
        let mut resp = serde_json::to_string(&response).unwrap();
        resp.push('\n');
        write_half.write_all(resp.as_bytes()).await.unwrap();
        write_half.flush().await.unwrap();
    }

    /// Create a temp dir, bind `serve_once` as a background task, sleep 10 ms
    /// so the listener is ready, and return `(TempDir, socket_path)`.
    ///
    /// The `TempDir` must be kept alive for the duration of the test.
    pub async fn setup(response: DaemonResponse) -> (TempDir, PathBuf) {
        let tmp = TempDir::new().unwrap();
        let socket_path = tmp.path().join("test.sock");
        let sp = socket_path.clone();
        tokio::spawn(async move { serve_once(&sp, response).await });
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        (tmp, socket_path)
    }

    /// Bind a Unix socket at `socket_path`, accept one connection, read one
    /// newline-delimited request, write back all `responses` as JSON lines in
    /// sequence, then close.
    pub async fn serve_multi(socket_path: &Path, responses: Vec<DaemonResponse>) {
        let listener = UnixListener::bind(socket_path).unwrap();
        let (stream, _) = listener.accept().await.unwrap();
        let (read_half, mut write_half) = tokio::io::split(stream);
        let mut reader = BufReader::new(read_half);
        let mut line = String::new();
        reader.read_line(&mut line).await.unwrap();
        for response in responses {
            let mut resp = serde_json::to_string(&response).unwrap();
            resp.push('\n');
            write_half.write_all(resp.as_bytes()).await.unwrap();
        }
        write_half.flush().await.unwrap();
    }

    /// Create a temp dir, bind `serve_multi` as a background task, sleep 10 ms
    /// so the listener is ready, and return `(TempDir, socket_path)`.
    ///
    /// The `TempDir` must be kept alive for the duration of the test.
    pub async fn setup_multi(responses: Vec<DaemonResponse>) -> (TempDir, PathBuf) {
        let tmp = TempDir::new().unwrap();
        let socket_path = tmp.path().join("test.sock");
        let sp = socket_path.clone();
        tokio::spawn(async move { serve_multi(&sp, responses).await });
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        (tmp, socket_path)
    }
}
