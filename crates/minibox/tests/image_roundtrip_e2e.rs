//! Image round-trip e2e: push several images to a local fake registry, pull
//! them into a clean store, and verify digest equality and layer contents.
//!
//! The test is hermetic and root-free. A stateful in-process OCI registry
//! (built on `wiremock`) accepts uploads from [`OciPushAdapter`] and serves
//! them back to [`RegistryClient::pull_image`]. Images covered:
//!
//! - `hello-world`: single-layer scratch image
//! - `multi-layer`: three stacked layers
//! - `alpine-echo`: alpine-style rootfs plus an app layer
//! - `env-workdir`: image whose config carries env and working directory
//!
//! Failure cases: corrupted blob, retry after a truncated download, and an
//! image whose declared layer size exceeds the configured limit.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::too_many_lines,
    clippy::significant_drop_tightening,
    clippy::doc_markdown,
    clippy::missing_const_for_fn
)]

use std::collections::{HashMap, VecDeque};
use std::io::{Cursor, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use flate2::Compression;
use flate2::write::GzEncoder;
use minibox::adapters::OciPushAdapter;
use minibox_core::domain::{DynImagePusher, RegistryCredentials};
use minibox_core::image::ImageStore;
use minibox_core::image::manifest::{
    Descriptor, MEDIA_TYPE_OCI_MANIFEST, OciManifest, TargetPlatform,
};
use minibox_core::image::reference::ImageRef;
use minibox_core::image::registry::RegistryClient;
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

const TAG: &str = "latest";

// ---------------------------------------------------------------------------
// Fake registry
// ---------------------------------------------------------------------------

/// Shared state behind the fake registry.
#[derive(Default)]
struct RegistryState {
    base: Mutex<String>,
    blobs: Mutex<HashMap<String, Vec<u8>>>,
    manifests: Mutex<HashMap<String, Vec<u8>>>,
    /// Per-digest queue of bodies served before the real blob (fault injection).
    overrides: Mutex<HashMap<String, VecDeque<Vec<u8>>>>,
    upload_seq: AtomicU64,
}

struct Handler(Arc<RegistryState>);

fn sha256_digest(bytes: &[u8]) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(bytes)))
}

fn decode_digest(raw: &str) -> String {
    raw.replace("%3A", ":").replace("%3a", ":")
}

impl Respond for Handler {
    fn respond(&self, req: &Request) -> ResponseTemplate {
        let state = &self.0;
        let path = req.url.path().to_owned();
        let method = req.method.as_str().to_owned();

        if path == "/token" {
            return ResponseTemplate::new(200).set_body_json(serde_json::json!({"token": "t"}));
        }
        let Some(rest) = path.strip_prefix("/v2/") else {
            return ResponseTemplate::new(404);
        };

        // Upload initiation: POST /v2/{repo}/blobs/uploads/
        if method == "POST" {
            if let Some(repo) = rest.strip_suffix("/blobs/uploads/") {
                let n = state.upload_seq.fetch_add(1, Ordering::SeqCst);
                let base = state.base.lock().expect("base lock").clone();
                return ResponseTemplate::new(202)
                    .insert_header("location", format!("{base}/v2/{repo}/blobs/uploads/{n}"));
            }
            return ResponseTemplate::new(404);
        }

        // Upload completion: PUT /v2/{repo}/blobs/uploads/{n}?digest=...
        if method == "PUT" && rest.contains("/blobs/uploads/") {
            let digest = req
                .url
                .query_pairs()
                .find(|(k, _)| k == "digest")
                .map(|(_, v)| v.into_owned());
            let Some(digest) = digest else {
                return ResponseTemplate::new(400);
            };
            if sha256_digest(&req.body) != digest {
                return ResponseTemplate::new(400).set_body_string("digest mismatch on upload");
            }
            state
                .blobs
                .lock()
                .expect("blobs lock")
                .insert(digest, req.body.clone());
            return ResponseTemplate::new(201);
        }

        // Manifests.
        if let Some((repo, reference)) = rest.split_once("/manifests/") {
            let key = format!("{repo}:{reference}");
            if method == "PUT" {
                let digest = sha256_digest(&req.body);
                state
                    .manifests
                    .lock()
                    .expect("manifests lock")
                    .insert(key, req.body.clone());
                return ResponseTemplate::new(201).insert_header("docker-content-digest", digest);
            }
            let manifests = state.manifests.lock().expect("manifests lock");
            return manifests.get(&key).map_or_else(
                || ResponseTemplate::new(404),
                |body| {
                    ResponseTemplate::new(200).set_body_raw(body.clone(), MEDIA_TYPE_OCI_MANIFEST)
                },
            );
        }

        // Blobs.
        if let Some((_repo, raw_digest)) = rest.split_once("/blobs/") {
            let digest = decode_digest(raw_digest);
            if method == "HEAD" {
                let exists = state
                    .blobs
                    .lock()
                    .expect("blobs lock")
                    .contains_key(&digest);
                return ResponseTemplate::new(if exists { 200 } else { 404 });
            }
            let injected = state
                .overrides
                .lock()
                .expect("overrides lock")
                .get_mut(&digest)
                .and_then(VecDeque::pop_front);
            if let Some(body) = injected {
                return ResponseTemplate::new(200).set_body_bytes(body);
            }
            let blobs = state.blobs.lock().expect("blobs lock");
            return blobs.get(&digest).map_or_else(
                || ResponseTemplate::new(404),
                |body| ResponseTemplate::new(200).set_body_bytes(body.clone()),
            );
        }

        ResponseTemplate::new(404)
    }
}

/// A running fake registry plus its host string (`127.0.0.1:PORT`).
struct FakeRegistry {
    server: MockServer,
    state: Arc<RegistryState>,
    host: String,
}

impl FakeRegistry {
    async fn start() -> Self {
        let server = MockServer::start().await;
        let state = Arc::new(RegistryState::default());
        *state.base.lock().expect("base lock") = server.uri();
        Mock::given(any())
            .respond_with(Handler(Arc::clone(&state)))
            .mount(&server)
            .await;
        let host = server.uri().trim_start_matches("http://").to_owned();
        Self {
            server,
            state,
            host,
        }
    }

    fn pull_client(&self) -> Result<RegistryClient> {
        let uri = self.server.uri();
        Ok(
            RegistryClient::for_test(&format!("{uri}/token"), &format!("{uri}/v2"))?
                .with_pinned_platform(TargetPlatform::linux_amd64()),
        )
    }

    fn manifest_body(&self, repo: &str) -> Vec<u8> {
        self.state
            .manifests
            .lock()
            .expect("manifests lock")
            .get(&format!("{repo}:{TAG}"))
            .expect("manifest present in fake registry")
            .clone()
    }
}

// ---------------------------------------------------------------------------
// Image fixtures
// ---------------------------------------------------------------------------

type LayerFiles = Vec<(&'static str, &'static [u8])>;

struct Fixture {
    /// Repository path under the fake registry (`ns/name`).
    repo: &'static str,
    layers: Vec<LayerFiles>,
    config: &'static str,
}

fn fixtures() -> Vec<Fixture> {
    vec![
        Fixture {
            repo: "e2e/hello-world",
            layers: vec![vec![("hello", b"hello from scratch\n")]],
            config: r#"{"architecture":"amd64","os":"linux","config":{"Cmd":["/hello"]}}"#,
        },
        Fixture {
            repo: "e2e/multi-layer",
            layers: vec![
                vec![("base/one.txt", b"layer one\n")],
                vec![("base/two.txt", b"layer two\n"), ("etc/conf", b"a=1\n")],
                vec![("opt/three.txt", b"layer three\n")],
            ],
            config: r#"{"architecture":"amd64","os":"linux","config":{"Cmd":["/bin/sh"]}}"#,
        },
        Fixture {
            repo: "e2e/alpine-echo",
            layers: vec![
                vec![
                    ("bin/busybox", b"#!busybox\n"),
                    ("etc/os-release", b"NAME=\"Alpine Linux\"\n"),
                ],
                vec![("usr/local/bin/echo-wrapper", b"#!/bin/sh\necho \"$@\"\n")],
            ],
            config: r#"{"architecture":"amd64","os":"linux","config":{"Entrypoint":["/usr/local/bin/echo-wrapper"],"Cmd":["hi"]}}"#,
        },
        Fixture {
            repo: "e2e/env-workdir",
            layers: vec![
                vec![("bin/busybox", b"#!busybox\n")],
                vec![("work/app.sh", b"#!/bin/sh\nenv\n")],
            ],
            config: r#"{"architecture":"amd64","os":"linux","config":{"Env":["FOO=bar","PATH=/bin"],"WorkingDir":"/work","Cmd":["/work/app.sh"]}}"#,
        },
    ]
}

/// Build a gzip-compressed tar layer blob from `(path, contents)` pairs.
fn build_layer(files: &[(&str, &[u8])]) -> Result<Vec<u8>> {
    let gz = GzEncoder::new(Vec::new(), Compression::fast());
    let mut builder = tar::Builder::new(gz);
    for (path, data) in files {
        let mut header = tar::Header::new_gnu();
        header.set_path(path).context("set tar path")?;
        header.set_size(data.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder.append(&header, *data).context("append tar entry")?;
    }
    let gz = builder.into_inner().context("finish tar")?;
    gz.finish().context("finish gzip")
}

/// An image seeded into a local store, ready to push.
struct Seeded {
    ref_str: String,
    repo: String,
    layer_digests: Vec<String>,
    config_digest: String,
    config_bytes: Vec<u8>,
}

/// Seed `fx` into `store` under the name the push adapter will look up
/// (`ImageRef::cache_name`, i.e. `{host}/{repo}`), including the raw layer
/// blob next to each extracted layer dir.
fn seed_image(store: &ImageStore, host: &str, fx: &Fixture) -> Result<Seeded> {
    let cache_name = format!("{host}/{}", fx.repo);
    let mut layer_descs = Vec::new();
    let mut layer_digests = Vec::new();

    for files in &fx.layers {
        let blob = build_layer(files)?;
        let digest = sha256_digest(&blob);
        store.store_layer_verified(&cache_name, TAG, &digest, Cursor::new(blob.clone()))?;
        let layers_dir = store.layers_dir_pub(&cache_name, TAG)?;
        std::fs::write(
            layers_dir.join(format!("{}.tar", digest.replace(':', "_"))),
            &blob,
        )
        .context("write raw layer blob")?;
        layer_descs.push(Descriptor {
            media_type: "application/vnd.oci.image.layer.v1.tar+gzip".to_owned(),
            size: blob.len() as u64,
            digest: digest.clone(),
            platform: None,
        });
        layer_digests.push(digest);
    }

    let config_bytes = fx.config.as_bytes().to_vec();
    let config_digest = sha256_digest(&config_bytes);
    store.store_config_blob(&cache_name, TAG, &config_bytes)?;

    let manifest = OciManifest {
        schema_version: 2,
        media_type: MEDIA_TYPE_OCI_MANIFEST.to_owned(),
        config: Descriptor {
            media_type: "application/vnd.oci.image.config.v1+json".to_owned(),
            size: config_bytes.len() as u64,
            digest: config_digest.clone(),
            platform: None,
        },
        layers: layer_descs,
    };
    store.store_manifest(&cache_name, TAG, &manifest)?;

    Ok(Seeded {
        ref_str: format!("{host}/{}:{TAG}", fx.repo),
        repo: fx.repo.to_owned(),
        layer_digests,
        config_digest,
        config_bytes,
    })
}

/// Push a seeded image and mirror its config blob into the fake registry
/// (the push adapter does not upload config blobs). Returns the push digest.
async fn push_image(
    reg: &FakeRegistry,
    src_store: &Arc<ImageStore>,
    seeded: &Seeded,
) -> Result<String> {
    let pusher: DynImagePusher = Arc::new(OciPushAdapter::new(
        RegistryClient::new()?,
        Arc::clone(src_store),
    ));
    let image_ref = ImageRef::parse(&seeded.ref_str)
        .map_err(|e| anyhow::anyhow!("parse push ref {}: {e}", seeded.ref_str))?;
    let result = pusher
        .push_image(
            &image_ref,
            &RegistryCredentials::Token("t".to_owned()),
            None,
        )
        .await
        .with_context(|| format!("push {}", seeded.ref_str))?;

    reg.state
        .blobs
        .lock()
        .expect("blobs lock")
        .insert(seeded.config_digest.clone(), seeded.config_bytes.clone());
    Ok(result.digest)
}

fn new_store(dir: &TempDir, name: &str) -> Result<Arc<ImageStore>> {
    Ok(Arc::new(ImageStore::new(dir.path().join(name))?))
}

fn read_layer_file(layer_dir: &Path, rel: &str) -> Result<Vec<u8>> {
    std::fs::read(layer_dir.join(rel)).with_context(|| format!("read {rel} in {layer_dir:?}"))
}

fn layer_dir_for(store: &ImageStore, repo: &str, digest: &str) -> Result<std::path::PathBuf> {
    Ok(store
        .layers_dir_pub(repo, TAG)?
        .join(digest.replace(':', "_")))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn roundtrip_multiple_images_preserves_digests_and_contents() -> Result<()> {
    let reg = FakeRegistry::start().await;
    let tmp = TempDir::new()?;
    let src = new_store(&tmp, "src")?;
    let dst = new_store(&tmp, "dst")?;
    let client = reg.pull_client()?;

    let fixtures = fixtures();
    let mut seeded_all = Vec::new();
    for fx in &fixtures {
        let seeded = seed_image(&src, &reg.host, fx)?;
        let push_digest = push_image(&reg, &src, &seeded).await?;
        assert_eq!(
            push_digest,
            sha256_digest(&reg.manifest_body(&seeded.repo)),
            "{}: push digest must equal the registry-side manifest digest",
            fx.repo
        );
        seeded_all.push(seeded);
    }

    for (fx, seeded) in fixtures.iter().zip(&seeded_all) {
        assert!(
            !dst.has_image(&seeded.repo, TAG),
            "{}: clean store must start empty",
            fx.repo
        );
        client
            .pull_image(&seeded.repo, TAG, &dst)
            .await
            .with_context(|| format!("pull {}", fx.repo))?;
        assert!(dst.has_image(&seeded.repo, TAG), "{}: pulled", fx.repo);

        let manifest = dst.load_manifest_pub(&seeded.repo, TAG)?;
        let pulled_digests: Vec<&str> = manifest.layers.iter().map(|l| l.digest.as_str()).collect();
        let pushed_digests: Vec<&str> = seeded.layer_digests.iter().map(String::as_str).collect();
        assert_eq!(pulled_digests, pushed_digests, "{}: layer digests", fx.repo);
        assert_eq!(manifest.config.digest, seeded.config_digest, "{}", fx.repo);

        assert_eq!(
            dst.load_config_blob_pub(&seeded.repo, TAG)?,
            seeded.config_bytes,
            "{}: config blob round-trips byte-for-byte",
            fx.repo
        );

        for (digest, files) in seeded.layer_digests.iter().zip(&fx.layers) {
            let dir = layer_dir_for(&dst, &seeded.repo, digest)?;
            for (rel, expected) in files {
                assert_eq!(
                    read_layer_file(&dir, rel)?,
                    *expected,
                    "{}: {rel} content after pull",
                    fx.repo
                );
            }
        }
        assert_eq!(
            dst.get_image_layers(&seeded.repo, TAG)?.len(),
            fx.layers.len(),
            "{}: layer count",
            fx.repo
        );
    }
    Ok(())
}

#[tokio::test]
async fn pull_rejects_corrupted_blob_and_leaves_no_layer_dir() -> Result<()> {
    let reg = FakeRegistry::start().await;
    let tmp = TempDir::new()?;
    let src = new_store(&tmp, "src")?;
    let dst = new_store(&tmp, "dst")?;
    let fx = &fixtures()[0];
    let seeded = seed_image(&src, &reg.host, fx)?;
    push_image(&reg, &src, &seeded).await?;

    // Serve a valid but different layer under the original digest.
    let digest = seeded.layer_digests[0].clone();
    let impostor = build_layer(&[("evil", b"not the original\n")])?;
    reg.state
        .blobs
        .lock()
        .expect("blobs lock")
        .insert(digest.clone(), impostor);

    let err = reg
        .pull_client()?
        .pull_image(&seeded.repo, TAG, &dst)
        .await
        .expect_err("digest mismatch must fail the pull");
    let chain = format!("{err:#}").to_lowercase();
    assert!(
        chain.contains("digest") || chain.contains("mismatch"),
        "error should name the digest mismatch, got: {chain}"
    );

    let layer_dir = layer_dir_for(&dst, &seeded.repo, &digest)?;
    let tmp_dir = layer_dir.with_extension("tmp");
    let tmp_dir_alt = layer_dir.with_file_name(format!("{}.tmp", digest.replace(':', "_")));
    assert!(!layer_dir.exists(), "corrupt layer must not be committed");
    assert!(
        !tmp_dir.exists() && !tmp_dir_alt.exists(),
        "tmp dir cleaned"
    );
    assert!(!dst.has_image(&seeded.repo, TAG), "manifest not stored");
    Ok(())
}

#[tokio::test]
async fn pull_retry_after_truncated_download_succeeds() -> Result<()> {
    let reg = FakeRegistry::start().await;
    let tmp = TempDir::new()?;
    let src = new_store(&tmp, "src")?;
    let dst = new_store(&tmp, "dst")?;
    let fx = &fixtures()[1];
    let seeded = seed_image(&src, &reg.host, fx)?;
    push_image(&reg, &src, &seeded).await?;

    // The first GET of the middle layer is cut in half; later GETs are intact.
    let digest = seeded.layer_digests[1].clone();
    let full = reg
        .state
        .blobs
        .lock()
        .expect("blobs lock")
        .get(&digest)
        .expect("layer uploaded")
        .clone();
    reg.state
        .overrides
        .lock()
        .expect("overrides lock")
        .entry(digest.clone())
        .or_default()
        .push_back(full[..full.len() / 2].to_vec());

    let client = reg.pull_client()?;
    client
        .pull_image(&seeded.repo, TAG, &dst)
        .await
        .expect_err("truncated layer must fail the first pull");
    assert!(
        !layer_dir_for(&dst, &seeded.repo, &digest)?.exists(),
        "partial layer must not be committed"
    );
    assert!(!dst.has_image(&seeded.repo, TAG), "manifest not stored yet");

    client
        .pull_image(&seeded.repo, TAG, &dst)
        .await
        .context("second pull must succeed")?;
    assert!(dst.has_image(&seeded.repo, TAG));
    for (d, files) in seeded.layer_digests.iter().zip(&fx.layers) {
        let dir = layer_dir_for(&dst, &seeded.repo, d)?;
        for (rel, expected) in files {
            assert_eq!(read_layer_file(&dir, rel)?, *expected, "{rel} after retry");
        }
    }
    Ok(())
}

#[tokio::test]
async fn pull_rejects_oversized_declared_layer_before_downloading() -> Result<()> {
    let reg = FakeRegistry::start().await;
    let tmp = TempDir::new()?;
    let src = new_store(&tmp, "src")?;
    let dst = new_store(&tmp, "dst")?;
    let fx = &fixtures()[2];
    let seeded = seed_image(&src, &reg.host, fx)?;
    push_image(&reg, &src, &seeded).await?;

    // Rewrite the registry-side manifest so a layer declares 1 TiB.
    {
        let key = format!("{}:{TAG}", seeded.repo);
        let mut manifests = reg.state.manifests.lock().expect("manifests lock");
        let body = manifests.get(&key).expect("manifest present").clone();
        let mut manifest: OciManifest = serde_json::from_slice(&body)?;
        manifest.layers[0].size = 1 << 40;
        manifests.insert(key, serde_json::to_vec(&manifest)?);
    }

    let err = reg
        .pull_client()?
        .with_max_total_image_size(1024 * 1024)
        .pull_image(&seeded.repo, TAG, &dst)
        .await
        .expect_err("oversized image must be rejected");
    let chain = format!("{err:#}");
    assert!(
        chain.contains("exceeds total size limit"),
        "unexpected error: {chain}"
    );
    for digest in &seeded.layer_digests {
        assert!(
            !layer_dir_for(&dst, &seeded.repo, digest)?.exists(),
            "no layer may be downloaded for a rejected image"
        );
    }
    assert!(!dst.has_image(&seeded.repo, TAG));
    // Keep the writer import used for byte-level helpers above.
    std::io::sink().flush()?;
    Ok(())
}
