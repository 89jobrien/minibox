//! Build-driven image round-trip e2e against an in-process registry.
//!
//! Starts from real Dockerfile inputs, runs them through the real
//! [`MiniboxImageBuilder`] (`FROM scratch` only, so no container runtime is
//! needed), pushes each result with [`OciPushAdapter`], pulls it into a clean
//! store through [`RegistryClient`], and checks digests and layer contents.
//!
//! The registry is [`common::mem_registry::MemRegistry`], an in-memory OCI
//! registry bound to an ephemeral localhost port. No docker, container
//! runtime or external process is involved.
//!
//! Running the built image (`mbx run`) needs Linux, root and cgroups v2 and is
//! out of scope here; see `TESTING.md`.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::too_many_lines,
    clippy::doc_markdown,
    clippy::ignore_without_reason
)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use flate2::{Compression, write::GzEncoder};
use minibox::adapters::{MiniboxImageBuilder, OciPushAdapter};
use minibox::testing::mocks::{MockFilesystem, MockRegistry, MockRuntime};
use minibox_core::adapters::HostnameRegistryRouter;
use minibox_core::domain::{
    BuildConfig, BuildContext, DynImageBuilder, DynImagePusher, DynImageRegistry,
    RegistryCredentials,
};
use minibox_core::image::ImageStore;
use minibox_core::image::manifest::{Descriptor, OciManifest, TargetPlatform};
use minibox_core::image::reference::ImageRef;
use minibox_core::image::registry::RegistryClient;
use minibox_core::progress::TokioProgressSink;
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use tokio::sync::mpsc;

mod common {
    pub mod mem_registry;
}

use common::mem_registry::MemRegistry;

const TAG: &str = "latest";

/// A base image seeded into the source store so `FROM <image>:<tag>` resolves
/// offline. Named after real images; contents are a minimal stand-in rootfs.
struct Base {
    image: &'static str,
    tag: &'static str,
    files: Vec<(&'static str, &'static [u8])>,
    env: Vec<&'static str>,
}

/// A build context: Dockerfile text plus the files it copies.
#[derive(Default)]
struct Case {
    repo: &'static str,
    dockerfile: &'static str,
    files: Vec<(&'static str, &'static [u8])>,
    /// `(path inside the final layer stack, expected contents)`.
    expect: Vec<(&'static str, &'static [u8])>,
    /// Base images to seed before building.
    bases: Vec<Base>,
    /// `(JSON pointer into the image config, expected value)`.
    config: Vec<(&'static str, serde_json::Value)>,
    /// `KEY=value` entries that must appear in `config.Env`.
    env: Vec<&'static str>,
    /// `(path in the layer stack, expected permission bits)`.
    modes: Vec<(&'static str, u32)>,
    /// `(context file name, path in the layer stack, size in bytes)`: a
    /// deterministic pseudo-random payload, to push a large layer.
    blobs: Vec<(&'static str, &'static str, usize)>,
}

fn cases() -> Vec<Case> {
    let alpine_files: Vec<(&'static str, &'static [u8])> = vec![
        ("etc/alpine-release", b"3.21.0\n"),
        ("etc/passwd", b"root:x:0:0:root:/root:/bin/sh\n"),
        ("bin/sh", b"#!busybox sh\n"),
    ];
    let path_env = "PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";
    vec![
        Case {
            repo: "e2e/copy-one",
            dockerfile: "FROM scratch\nCOPY hello.txt /hello.txt\nENV GREETING=hello\nCMD [\"/bin/sh\", \"-c\", \"cat /hello.txt\"]\n",
            files: vec![("hello.txt", b"hello from scratch\n")],
            expect: vec![("hello.txt", b"hello from scratch\n")],
            ..Case::default()
        },
        Case {
            repo: "e2e/copy-many",
            dockerfile: "FROM scratch\nCOPY a.txt /app/a.txt\nCOPY b.txt /app/b.txt\nWORKDIR /app\nENV MODE=test\nCMD [\"/app/a.txt\"]\n",
            files: vec![("a.txt", b"alpha\n"), ("b.txt", b"bravo\n")],
            expect: vec![("app/a.txt", b"alpha\n"), ("app/b.txt", b"bravo\n")],
            ..Case::default()
        },
        Case {
            repo: "e2e/multi-stage",
            dockerfile: "FROM scratch AS build\nCOPY artifact /out/artifact\nFROM scratch AS final\nCOPY --from=build /out/artifact /bin/artifact\nENTRYPOINT [\"/bin/artifact\"]\n",
            files: vec![("artifact", b"#!artifact\n")],
            expect: vec![("bin/artifact", b"#!artifact\n")],
            ..Case::default()
        },
        // Shape of the repo root `Dockerfile`: alpine builder stage, alpine
        // runtime stage, `COPY --from` of the binaries, non-root user, volumes,
        // entrypoint. The `RUN apk add` / `cargo build` steps are left out
        // because the mock runtime cannot execute them.
        Case {
            repo: "e2e/minibox-runtime",
            dockerfile: "\
FROM alpine:3.21 AS builder
WORKDIR /build
COPY miniboxd /build/miniboxd
COPY mbx /build/mbx

FROM alpine:3.21
ARG MINIBOX_VERSION=0.1.0
LABEL org.opencontainers.image.title=\"minibox\"
LABEL org.opencontainers.image.source=\"https://example.invalid/minibox\"
COPY --from=builder --chmod=755 /build/miniboxd /usr/local/bin/miniboxd
COPY --from=builder --chmod=755 /build/mbx /usr/local/bin/mbx
ENV MINIBOX_ADAPTER=gke
ENV RUST_LOG=info
EXPOSE 8080
VOLUME [\"/run/minibox\", \"/var/lib/minibox\"]
USER minibox
ENTRYPOINT [\"/usr/local/bin/miniboxd\"]
",
            files: vec![
                ("miniboxd", b"\x7fELF-miniboxd\n"),
                ("mbx", b"\x7fELF-mbx\n"),
            ],
            expect: vec![
                ("usr/local/bin/miniboxd", b"\x7fELF-miniboxd\n"),
                ("usr/local/bin/mbx", b"\x7fELF-mbx\n"),
                ("etc/alpine-release", b"3.21.0\n"),
            ],
            bases: vec![Base {
                image: "alpine",
                tag: "3.21",
                files: alpine_files.clone(),
                env: vec![path_env],
            }],
            config: vec![
                ("/config/User", serde_json::json!("minibox")),
                (
                    "/config/Entrypoint",
                    serde_json::json!(["/usr/local/bin/miniboxd"]),
                ),
                (
                    "/config/Labels/org.opencontainers.image.title",
                    serde_json::json!("minibox"),
                ),
                ("/config/Volumes/~1run~1minibox", serde_json::json!({})),
                ("/config/Volumes/~1var~1lib~1minibox", serde_json::json!({})),
                ("/config/ExposedPorts/8080~1tcp", serde_json::json!({})),
            ],
            env: vec![path_env, "MINIBOX_ADAPTER=gke", "RUST_LOG=info"],
            modes: vec![
                ("usr/local/bin/miniboxd", 0o755),
                ("usr/local/bin/mbx", 0o755),
            ],
            ..Case::default()
        },
        // Shape of `ops/ci-runner/Dockerfile`: debian base, an ARG with a
        // default, many layers, a multi-megabyte payload standing in for the
        // GitHub runner tarball, a non-root user and an entrypoint script.
        Case {
            repo: "e2e/ci-runner",
            dockerfile: "\
FROM debian:bookworm-slim
ARG RUNNER_VERSION=2.321.0
ENV DEBIAN_FRONTEND=noninteractive
ENV RUNNER_ALLOW_RUNASROOT=0
WORKDIR /home/runner
COPY runner.tar.gz /home/runner/runner.tar.gz
COPY config.json /home/runner/config.json
COPY entrypoint.sh /entrypoint.sh
COPY cargo-config.toml /home/runner/.cargo/config.toml
USER runner
ENTRYPOINT [\"/entrypoint.sh\"]
",
            files: vec![
                ("config.json", b"{\"runner\":\"minibox-ci\"}\n"),
                ("entrypoint.sh", b"#!/bin/sh\nexec ./run.sh\n"),
                ("cargo-config.toml", b"[build]\njobs = 4\n"),
            ],
            expect: vec![
                ("home/runner/config.json", b"{\"runner\":\"minibox-ci\"}\n"),
                ("entrypoint.sh", b"#!/bin/sh\nexec ./run.sh\n"),
                ("home/runner/.cargo/config.toml", b"[build]\njobs = 4\n"),
                ("etc/debian_version", b"12.8\n"),
            ],
            bases: vec![Base {
                image: "debian",
                tag: "bookworm-slim",
                files: vec![
                    ("etc/debian_version", b"12.8\n"),
                    ("bin/sh", b"#!dash\n"),
                    ("usr/bin/env", b"#!env\n"),
                ],
                env: vec![path_env],
            }],
            config: vec![
                ("/config/User", serde_json::json!("runner")),
                ("/config/WorkingDir", serde_json::json!("/home/runner")),
                ("/config/Entrypoint", serde_json::json!(["/entrypoint.sh"])),
            ],
            env: vec![
                path_env,
                "DEBIAN_FRONTEND=noninteractive",
                "RUNNER_ALLOW_RUNASROOT=0",
            ],
            blobs: vec![(
                "runner.tar.gz",
                "home/runner/runner.tar.gz",
                8 * 1024 * 1024,
            )],
            ..Case::default()
        },
        // Shape of `images/sandbox/Dockerfile`: a different alpine pin, a
        // workspace dir, and a shell entrypoint. Shares nothing with the
        // minibox-runtime base, so two distinct bases live in one store.
        Case {
            repo: "e2e/sandbox",
            dockerfile: "\
FROM alpine:3.20
WORKDIR /workspace
COPY --chmod=644 README.md /workspace/README.md
COPY --chmod=755 init.sh /usr/local/bin/init.sh
USER sandbox
ENTRYPOINT [\"/bin/sh\", \"-c\"]
",
            files: vec![
                ("README.md", b"sandbox workspace\n"),
                ("init.sh", b"#!/bin/sh\nexit 0\n"),
            ],
            expect: vec![
                ("workspace/README.md", b"sandbox workspace\n"),
                ("usr/local/bin/init.sh", b"#!/bin/sh\nexit 0\n"),
                ("etc/alpine-release", b"3.20.0\n"),
            ],
            bases: vec![Base {
                image: "alpine",
                tag: "3.20",
                files: vec![
                    ("etc/alpine-release", b"3.20.0\n"),
                    ("etc/passwd", b"root:x:0:0:root:/root:/bin/sh\n"),
                    ("bin/sh", b"#!busybox sh\n"),
                ],
                env: vec![path_env],
            }],
            config: vec![
                ("/config/User", serde_json::json!("sandbox")),
                ("/config/WorkingDir", serde_json::json!("/workspace")),
                ("/config/Entrypoint", serde_json::json!(["/bin/sh", "-c"])),
            ],
            env: vec![path_env],
            modes: vec![
                ("workspace/README.md", 0o644),
                ("usr/local/bin/init.sh", 0o755),
            ],
            ..Case::default()
        },
    ]
}

/// Deterministic, poorly-compressible bytes (xorshift64).
fn payload(len: usize) -> Vec<u8> {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.extend_from_slice(&state.to_le_bytes());
    }
    out.truncate(len);
    out
}

/// Store a one-layer image for `base` so the builder finds it cached and never
/// asks the (mock) registry to pull it.
fn seed_base(store: &ImageStore, base: &Base) -> Result<()> {
    let image_ref = ImageRef::parse(&format!("{}:{}", base.image, base.tag))
        .map_err(|e| anyhow::anyhow!("parse base {}:{}: {e}", base.image, base.tag))?;
    let name = image_ref.cache_name();
    let tag = image_ref.tag;

    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    for (path, data) in &base.files {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o644);
        tar.append_data(&mut header, path, *data)
            .with_context(|| format!("tar {path}"))?;
    }
    let layer = tar
        .into_inner()
        .context("finish tar")?
        .finish()
        .context("finish gzip")?;
    let layer_digest = format!("sha256:{}", hex::encode(Sha256::digest(&layer)));

    let env: Vec<&str> = base.env.clone();
    let config = serde_json::to_vec(&serde_json::json!({
        "architecture": "amd64",
        "os": "linux",
        "config": { "Env": env, "Cmd": ["/bin/sh"] },
        "rootfs": { "type": "layers", "diff_ids": [layer_digest] },
    }))?;
    let config_digest = format!("sha256:{}", hex::encode(Sha256::digest(&config)));

    let manifest = OciManifest {
        schema_version: 2,
        media_type: "application/vnd.oci.image.manifest.v1+json".to_owned(),
        config: Descriptor {
            media_type: "application/vnd.oci.image.config.v1+json".to_owned(),
            size: config.len() as u64,
            digest: config_digest,
            platform: None,
        },
        layers: vec![Descriptor {
            media_type: "application/vnd.oci.image.layer.v1.tar+gzip".to_owned(),
            size: layer.len() as u64,
            digest: layer_digest.clone(),
            platform: None,
        }],
    };
    store.store_manifest(&name, &tag, &manifest)?;
    store.store_layer(&name, &tag, &layer_digest, &layer[..])?;
    store.store_config_blob(&name, &tag, &config)?;
    Ok(())
}

fn write_context(case: &Case, dir: &Path) -> Result<()> {
    std::fs::write(dir.join("Dockerfile"), case.dockerfile).context("write Dockerfile")?;
    for (name, data) in &case.files {
        std::fs::write(dir.join(name), data).with_context(|| format!("write {name}"))?;
    }
    for (name, _, size) in &case.blobs {
        std::fs::write(dir.join(name), payload(*size))
            .with_context(|| format!("write blob {name}"))?;
    }
    Ok(())
}

fn make_builder(store: &Arc<ImageStore>, data_dir: PathBuf) -> DynImageBuilder {
    let router = Arc::new(HostnameRegistryRouter::new(
        Arc::new(MockRegistry::new()) as DynImageRegistry,
        std::iter::empty::<(&str, DynImageRegistry)>(),
    ));
    Arc::new(MiniboxImageBuilder::new(
        Arc::clone(store),
        data_dir,
        Arc::new(MockFilesystem::new()) as minibox_core::domain::DynFilesystemProvider,
        Arc::new(MockRuntime::new()) as minibox_core::domain::DynContainerRuntime,
        router as minibox_core::domain::DynRegistryRouter,
    ))
}

fn layer_dir(store: &ImageStore, name: &str, digest: &str) -> Result<PathBuf> {
    Ok(store
        .layers_dir_pub(name, TAG)?
        .join(digest.replace(':', "_")))
}

#[tokio::test]
async fn build_push_pull_roundtrip_multiple_images() -> Result<()> {
    let registry = MemRegistry::start()
        .await
        .context("start in-memory registry")?;
    let host = registry.host().to_owned();

    let tmp = TempDir::new()?;
    let src = Arc::new(ImageStore::new(tmp.path().join("src"))?);
    let dst = ImageStore::new(tmp.path().join("dst"))?;
    let builder = make_builder(&src, tmp.path().join("data"));
    let pusher: DynImagePusher = Arc::new(OciPushAdapter::new(
        RegistryClient::new()?,
        Arc::clone(&src),
    ));
    let pull = RegistryClient::for_test(
        &format!("http://{host}/token"),
        &format!("http://{host}/v2"),
    )?
    .with_pinned_platform(TargetPlatform::linux_amd64());

    for case in cases() {
        let ctx_dir = TempDir::new()?;
        write_context(&case, ctx_dir.path())?;

        // Bases repeat across cases (alpine:3.21 twice); seed each once.
        for base in &case.bases {
            let base_ref = ImageRef::parse(&format!("{}:{}", base.image, base.tag))
                .map_err(|e| anyhow::anyhow!("parse base {}: {e}", base.image))?;
            if !src.has_image(&base_ref.cache_name(), &base_ref.tag) {
                seed_base(&src, base)?;
            }
        }

        // Unique repo per run so reruns against the same registry do not alias.
        let nonce = std::process::id();
        let repo = format!("{}-{nonce}", case.repo);
        let full = format!("{host}/{repo}:{TAG}");

        let (tx, mut rx) = mpsc::channel(256);
        let meta = builder
            .build_image(
                &BuildContext {
                    directory: ctx_dir.path().to_path_buf(),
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
            .with_context(|| format!("build {}", case.repo))?;
        rx.close();
        assert!(
            !meta.layers.is_empty(),
            "{}: build produced layers",
            case.repo
        );

        let cache_name = format!("{host}/{repo}");
        assert!(
            src.has_image(&cache_name, TAG),
            "{}: built image stored",
            case.repo
        );
        let built = src.load_manifest_pub(&cache_name, TAG)?;

        let image_ref = ImageRef::parse(&full).map_err(|e| anyhow::anyhow!("parse {full}: {e}"))?;
        let pushed = pusher
            .push_image(&image_ref, &RegistryCredentials::Anonymous, None)
            .await
            .with_context(|| format!("push {full}"))?;
        assert!(
            pushed.digest.starts_with("sha256:"),
            "{}: push digest",
            case.repo
        );

        assert!(
            !dst.has_image(&repo, TAG),
            "{}: clean store starts empty",
            case.repo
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
            case.repo
        );
        assert_eq!(
            built.config.digest, pulled.config.digest,
            "{}: config digest",
            case.repo
        );
        assert_eq!(
            src.load_config_blob_pub(&cache_name, TAG)?,
            dst.load_config_blob_pub(&repo, TAG)?,
            "{}: config blob (env/cmd/workdir) round-trips byte-for-byte",
            case.repo
        );

        for (rel, expected) in &case.expect {
            let found = pulled
                .layers
                .iter()
                .filter_map(|l| layer_dir(&dst, &repo, &l.digest).ok())
                .map(|d| d.join(rel))
                .find(|p| p.exists())
                .with_context(|| format!("{}: {rel} not found in any pulled layer", case.repo))?;
            assert_eq!(
                std::fs::read(found)?,
                *expected,
                "{}: {rel} contents",
                case.repo
            );
        }

        let find = |rel: &str| -> Result<PathBuf> {
            pulled
                .layers
                .iter()
                .filter_map(|l| layer_dir(&dst, &repo, &l.digest).ok())
                .map(|d| d.join(rel))
                .find(|p| p.exists())
                .with_context(|| format!("{}: {rel} not found in any pulled layer", case.repo))
        };

        let cfg: serde_json::Value = serde_json::from_slice(&dst.load_config_blob_pub(&repo, TAG)?)
            .context("parse pulled config blob")?;
        for (ptr, want) in &case.config {
            assert_eq!(cfg.pointer(ptr), Some(want), "{}: config {ptr}", case.repo);
        }
        let env: Vec<&str> = cfg
            .pointer("/config/Env")
            .and_then(|v| v.as_array())
            .map_or_default(|a| a.iter().filter_map(|v| v.as_str()).collect());
        for want in &case.env {
            assert!(
                env.contains(want),
                "{}: Env missing {want}: {env:?}",
                case.repo
            );
        }

        {
            use std::os::unix::fs::PermissionsExt;
            for (rel, mode) in &case.modes {
                let got = std::fs::metadata(find(rel)?)?.permissions().mode() & 0o777;
                assert_eq!(got, *mode, "{}: mode of {rel}", case.repo);
            }
        }

        for (_, rel, size) in &case.blobs {
            let got = std::fs::read(find(rel)?)?;
            assert_eq!(got.len(), *size, "{}: {rel} length", case.repo);
            assert!(got == payload(*size), "{}: {rel} bytes differ", case.repo);
        }

        // The builder squashes COPY output into one layer, so layer counts say
        // nothing about inheritance. Check the base's files carried through.
        if let Some(base) = case.bases.last() {
            for (rel, bytes) in &base.files {
                let rel = rel.trim_start_matches('/');
                assert_eq!(
                    std::fs::read(find(rel)?)?,
                    *bytes,
                    "{}: base file {rel} from {}:{} must be inherited",
                    case.repo,
                    base.image,
                    base.tag
                );
            }
        }
    }
    Ok(())
}

#[tokio::test]
async fn build_rejects_dockerfile_with_missing_copy_source() -> Result<()> {
    let tmp = TempDir::new()?;
    let src = Arc::new(ImageStore::new(tmp.path().join("src"))?);
    let builder = make_builder(&src, tmp.path().join("data"));
    let ctx = TempDir::new()?;
    std::fs::write(
        ctx.path().join("Dockerfile"),
        "FROM scratch\nCOPY nope.txt /nope.txt\n",
    )?;
    let (tx, _rx) = mpsc::channel(16);
    builder
        .build_image(
            &BuildContext {
                directory: ctx.path().to_path_buf(),
                dockerfile: PathBuf::from("Dockerfile"),
            },
            &BuildConfig {
                tag: "e2e/missing-src:latest".to_owned(),
                build_args: vec![],
                no_cache: false,
            },
            TokioProgressSink::shared(tx),
        )
        .await
        .expect_err("COPY of a missing source must fail the build");
    Ok(())
}
