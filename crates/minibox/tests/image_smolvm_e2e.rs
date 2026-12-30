//! Real-runtime e2e: build an image, push it to an in-process registry, pull it
//! onto a clean store, then boot the pulled filesystem in a smolvm machine and
//! check the copied file is visible from inside the guest.
//!
//! Needs network access (Docker Hub base pull) and `smolvm` on `PATH`; skips
//! cleanly when `smolvm` is absent. The guest runs the host architecture, so the
//! base image is pulled for the host platform. No Docker involved.
//!
//! Run with `cargo xtask test e2e-image-smolvm`.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::too_many_lines,
    clippy::doc_markdown
)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use anyhow::{Context, Result};
use minibox::adapters::{MiniboxImageBuilder, OciPushAdapter};
use minibox::testing::mocks::{MockFilesystem, MockRuntime};
use minibox_core::adapters::{DockerHubRegistry, HostnameRegistryRouter};
use minibox_core::domain::{
    BuildConfig, BuildContext, DynImageBuilder, DynImagePusher, DynImageRegistry, ImageRegistry,
    RegistryCredentials,
};
use minibox_core::image::ImageStore;
use minibox_core::image::manifest::TargetPlatform;
use minibox_core::image::reference::ImageRef;
use minibox_core::image::registry::RegistryClient;
use minibox_core::progress::TokioProgressSink;
use tempfile::TempDir;
use tokio::sync::mpsc;

mod common {
    pub mod mem_registry;
}
use common::mem_registry::MemRegistry;

const TAG: &str = "latest";
const CASE_DIR: &str = "smolvm-alpine";
const BASE: &str = "alpine:3.20";
const COPIED: &str = "opt/e2e/hello.txt";

fn smolvm_available() -> bool {
    Command::new("smolvm")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

fn dockerfile_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("e2e-images")
        .join(CASE_DIR)
}

fn layer_dir(store: &ImageStore, name: &str, digest: &str) -> Result<PathBuf> {
    Ok(store
        .layers_dir_pub(name, TAG)?
        .join(digest.replace(':', "_")))
}

/// Overlay `src` onto `dst`, preserving symlinks. Later layers win.
fn copy_tree(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst).with_context(|| format!("mkdir {}", dst.display()))?;
    for entry in std::fs::read_dir(src).with_context(|| format!("read {}", src.display()))? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_tree(&from, &to)?;
            continue;
        }
        if to.symlink_metadata().is_ok() {
            std::fs::remove_file(&to).with_context(|| format!("replace {}", to.display()))?;
        }
        if ty.is_symlink() {
            std::os::unix::fs::symlink(std::fs::read_link(&from)?, &to)
                .with_context(|| format!("symlink {}", to.display()))?;
        } else {
            std::fs::copy(&from, &to).with_context(|| format!("copy {}", from.display()))?;
        }
    }
    Ok(())
}

#[tokio::test]
#[ignore = "needs network access to Docker Hub and smolvm on PATH"]
async fn smolvm_runs_pulled_image() -> Result<()> {
    if !smolvm_available() {
        eprintln!("skipping: smolvm not found on PATH");
        return Ok(());
    }

    let registry = MemRegistry::start().await.context("start registry")?;
    let host = registry.host().to_owned();
    let tmp = TempDir::new()?;
    let src = Arc::new(ImageStore::new(tmp.path().join("src"))?);
    let dst = ImageStore::new(tmp.path().join("dst"))?;
    let platform = TargetPlatform::default();

    // Pull the base for the host architecture, then build on it.
    let upstream = Arc::new(DockerHubRegistry::with_platform(
        Arc::clone(&src),
        platform.clone(),
    )?);
    let base_ref = ImageRef::parse(BASE).map_err(|e| anyhow::anyhow!("parse {BASE}: {e}"))?;
    upstream
        .pull_image(&base_ref)
        .await
        .context("pull upstream base")?;

    let router = Arc::new(HostnameRegistryRouter::new(
        upstream as DynImageRegistry,
        std::iter::empty::<(&str, DynImageRegistry)>(),
    ));
    let builder: DynImageBuilder = Arc::new(MiniboxImageBuilder::new(
        Arc::clone(&src),
        tmp.path().join("data"),
        Arc::new(MockFilesystem::new()) as minibox_core::domain::DynFilesystemProvider,
        Arc::new(MockRuntime::new()) as minibox_core::domain::DynContainerRuntime,
        router as minibox_core::domain::DynRegistryRouter,
    ));

    let repo = format!("e2e/smolvm-{}", std::process::id());
    let full = format!("{host}/{repo}:{TAG}");
    let (tx, mut rx) = mpsc::channel(256);
    builder
        .build_image(
            &BuildContext {
                directory: dockerfile_dir(),
                dockerfile: PathBuf::from("Dockerfile"),
            },
            &BuildConfig {
                tag: full.clone(),
                build_args: vec![],
                no_cache: false,
            },
            TokioProgressSink::shared(tx),
        )
        .await
        .context("build")?;
    rx.close();

    let pusher: DynImagePusher = Arc::new(OciPushAdapter::new(
        RegistryClient::new()?,
        Arc::clone(&src),
    ));
    let image_ref = ImageRef::parse(&full).map_err(|e| anyhow::anyhow!("parse {full}: {e}"))?;
    pusher
        .push_image(&image_ref, &RegistryCredentials::Anonymous, None)
        .await
        .context("push")?;

    // Pull onto a clean store.
    RegistryClient::for_test(
        &format!("http://{host}/token"),
        &format!("http://{host}/v2"),
    )?
    .with_pinned_platform(platform)
    .pull_image(&repo, TAG, &dst)
    .await
    .context("pull from local registry")?;

    // Flatten the pulled layers, in order, into a rootfs directory.
    let rootfs = tmp.path().join("rootfs");
    let pulled = dst.load_manifest_pub(&repo, TAG)?;
    for layer in &pulled.layers {
        copy_tree(&layer_dir(&dst, &repo, &layer.digest)?, &rootfs)?;
    }

    let expected = std::fs::read_to_string(dockerfile_dir().join("hello.txt"))?;
    let out = Command::new("smolvm")
        .args(["machine", "run", "--image"])
        .arg(&rootfs)
        .args(["--", "/bin/sh", "-c", &format!("cat /{COPIED}")])
        .output()
        .context("spawn smolvm")?;
    assert!(
        out.status.success(),
        "smolvm run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim_end(),
        expected.trim_end(),
        "guest sees the file copied at build time"
    );
    Ok(())
}
