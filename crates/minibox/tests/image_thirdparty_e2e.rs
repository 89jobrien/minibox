//! Third-party image e2e: pull real images, rebuild on top, push, pull back.
//!
//! For each Dockerfile under `tests/e2e-images/<name>/`:
//!
//! 1. the `FROM` base is pulled from its upstream registry over the network
//!    with [`DockerHubRegistry`] into a source store,
//! 2. the Dockerfile is built with [`MiniboxImageBuilder`] (`COPY`, `ENV`,
//!    `WORKDIR` only; the runtime is mocked for hermeticity, so `RUN` steps
//!    are not executed here),
//! 3. the result is pushed to an in-process [`MemRegistry`],
//! 4. it is pulled into a clean store and compared with the built image.
//!
//! No docker is involved. The tests are `#[ignore]`d because they need
//! network access and download large images; `cargo xtask test
//! e2e-image-thirdparty` runs them. The default case is a small image
//! (redis). The large images (chroma, ollama, home-assistant) only run when
//! `E2E_THIRDPARTY_LARGE=1` is set: the push re-compresses every base layer
//! to gzip and the in-process registry holds the blobs in memory, so they take
//! minutes. Running the images is covered by the smolvm tier.
//!
//! Running the images (chroma on 8000, ollama on 11434, home-assistant on
//! 8123) and executing `RUN` steps need a real runtime adapter (smolvm or
//! krun on macOS, native on Linux with root) and are out of scope here.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::too_many_lines,
    clippy::doc_markdown
)]

use std::path::{Path, PathBuf};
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

/// One third-party image case.
struct Case {
    /// Directory under `tests/e2e-images/`.
    dir: &'static str,
    /// Upstream base image named by the Dockerfile `FROM`.
    base: &'static str,
    /// Path the Dockerfile `COPY`s into the image, relative to the rootfs.
    copied: &'static str,
    /// `KEY=VALUE` entries the image config must carry.
    env: &'static [&'static str],
    /// Skipped unless `E2E_THIRDPARTY_LARGE=1`.
    large: bool,
}

const CASES: &[Case] = &[
    Case {
        dir: "chroma",
        base: "chromadb/chroma:latest",
        copied: "etc/minibox-e2e/chroma.env",
        env: &["IS_PERSISTENT=TRUE", "CHROMA_SERVER_HOST=0.0.0.0"],
        large: true,
    },
    Case {
        dir: "redis",
        base: "redis:7-alpine",
        copied: "etc/minibox-e2e/redis.env",
        env: &["REDIS_E2E=1"],
        large: false,
    },
    Case {
        dir: "ollama",
        base: "ollama/ollama:latest",
        copied: "etc/minibox-e2e/ollama.env",
        env: &["OLLAMA_HOST=0.0.0.0:11434"],
        large: true,
    },
    Case {
        dir: "home-assistant",
        base: "homeassistant/home-assistant:stable",
        copied: "config/configuration.yaml",
        env: &["TZ=UTC"],
        large: true,
    },
];

fn large_enabled() -> bool {
    std::env::var("E2E_THIRDPARTY_LARGE").is_ok_and(|v| v == "1")
}

fn dockerfile_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("e2e-images")
        .join(name)
}

fn layer_dir(store: &ImageStore, name: &str, digest: &str) -> Result<PathBuf> {
    Ok(store
        .layers_dir_pub(name, TAG)?
        .join(digest.replace(':', "_")))
}

async fn run_case(case: &Case) -> Result<()> {
    let registry = MemRegistry::start()
        .await
        .context("start in-memory registry")?;
    let host = registry.host().to_owned();

    let tmp = TempDir::new()?;
    let src = Arc::new(ImageStore::new(tmp.path().join("src"))?);
    let dst = ImageStore::new(tmp.path().join("dst"))?;

    // Real upstream pull of the base image, over the network.
    let upstream = Arc::new(DockerHubRegistry::with_platform(
        Arc::clone(&src),
        TargetPlatform::linux_amd64(),
    )?);
    let base_ref =
        ImageRef::parse(case.base).map_err(|e| anyhow::anyhow!("parse base {}: {e}", case.base))?;
    upstream
        .pull_image(&base_ref)
        .await
        .with_context(|| format!("pull upstream base {}", case.base))?;
    assert!(
        src.has_image(&base_ref.cache_name(), &base_ref.tag),
        "{}: base cached after upstream pull",
        case.dir
    );

    // Build on top of the cached base. The builder finds the base in the
    // store; the upstream registry is its fallback router default.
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

    let repo = format!("e2e/{}-{}", case.dir, std::process::id());
    let full = format!("{host}/{repo}:{TAG}");
    let (tx, mut rx) = mpsc::channel(256);
    let meta = builder
        .build_image(
            &BuildContext {
                directory: dockerfile_dir(case.dir),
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
        .with_context(|| format!("build {}", case.dir))?;
    rx.close();
    assert!(
        !meta.layers.is_empty(),
        "{}: build produced layers",
        case.dir
    );

    let cache_name = format!("{host}/{repo}");
    let built = src.load_manifest_pub(&cache_name, TAG)?;
    // The builder flattens the base layers and the build output into one
    // self-contained layer, so inheritance shows up as base content inside
    // that layer rather than as extra layers.
    assert_eq!(
        built.layers.len(),
        1,
        "{}: build output is a single flattened layer",
        case.dir
    );
    let flattened = layer_dir(&src, &cache_name, &built.layers[0].digest)?;
    let top_level = std::fs::read_dir(&flattened)
        .with_context(|| format!("read flattened layer {}", flattened.display()))?
        .count();
    assert!(
        top_level > 3,
        "{}: flattened layer carries the base image rootfs, got {top_level} top-level entries",
        case.dir
    );

    let pusher: DynImagePusher = Arc::new(OciPushAdapter::new(
        RegistryClient::new()?,
        Arc::clone(&src),
    ));
    let image_ref = ImageRef::parse(&full).map_err(|e| anyhow::anyhow!("parse {full}: {e}"))?;
    let pushed = pusher
        .push_image(&image_ref, &RegistryCredentials::Anonymous, None)
        .await
        .with_context(|| format!("push {full}"))?;
    assert!(
        pushed.digest.starts_with("sha256:"),
        "{}: push digest",
        case.dir
    );

    let pull = RegistryClient::for_test(
        &format!("http://{host}/token"),
        &format!("http://{host}/v2"),
    )?
    .with_pinned_platform(TargetPlatform::linux_amd64());
    assert!(
        !dst.has_image(&repo, TAG),
        "{}: clean store starts empty",
        case.dir
    );
    pull.pull_image(&repo, TAG, &dst)
        .await
        .with_context(|| format!("pull {repo}"))?;

    let pulled = dst.load_manifest_pub(&repo, TAG)?;
    let built_layers: Vec<&str> = built.layers.iter().map(|l| l.digest.as_str()).collect();
    let pulled_layers: Vec<&str> = pulled.layers.iter().map(|l| l.digest.as_str()).collect();
    assert_eq!(
        built_layers, pulled_layers,
        "{}: layer digests survive the round trip",
        case.dir
    );
    assert_eq!(
        built.config.digest, pulled.config.digest,
        "{}: config digest",
        case.dir
    );

    let cfg: serde_json::Value = serde_json::from_slice(&dst.load_config_blob_pub(&repo, TAG)?)
        .context("parse pulled config blob")?;
    let env: Vec<&str> = cfg
        .pointer("/config/Env")
        .and_then(|v| v.as_array())
        .map_or_default(|a| a.iter().filter_map(|v| v.as_str()).collect());
    for want in case.env {
        assert!(
            env.contains(want),
            "{}: Env missing {want}: {env:?}",
            case.dir
        );
    }

    let expected = std::fs::read(
        dockerfile_dir(case.dir).join(
            Path::new(case.copied)
                .file_name()
                .context("copied file name")?,
        ),
    )?;
    let found = pulled
        .layers
        .iter()
        .filter_map(|l| layer_dir(&dst, &repo, &l.digest).ok())
        .map(|d| d.join(case.copied))
        .find(|p| p.exists())
        .with_context(|| {
            format!(
                "{}: {} not found in any pulled layer",
                case.dir, case.copied
            )
        })?;
    assert_eq!(
        std::fs::read(found)?,
        expected,
        "{}: copied file contents",
        case.dir
    );
    Ok(())
}

async fn run_named(dir: &str) -> Result<()> {
    let case = CASES
        .iter()
        .find(|c| c.dir == dir)
        .with_context(|| format!("unknown case {dir}"))?;
    if case.large && !large_enabled() {
        eprintln!("skipping {dir}: set E2E_THIRDPARTY_LARGE=1 to include it");
        return Ok(());
    }
    run_case(case).await
}

#[tokio::test]
#[ignore = "needs network access to Docker Hub"]
async fn thirdparty_redis_roundtrip() -> Result<()> {
    run_named("redis").await
}

#[tokio::test]
#[ignore = "needs network access; large, also needs E2E_THIRDPARTY_LARGE=1"]
async fn thirdparty_chroma_roundtrip() -> Result<()> {
    run_named("chroma").await
}

#[tokio::test]
#[ignore = "needs network access; multi-GB, also needs E2E_THIRDPARTY_LARGE=1"]
async fn thirdparty_ollama_roundtrip() -> Result<()> {
    run_named("ollama").await
}

#[tokio::test]
#[ignore = "needs network access; multi-GB, also needs E2E_THIRDPARTY_LARGE=1"]
async fn thirdparty_home_assistant_roundtrip() -> Result<()> {
    run_named("home-assistant").await
}
