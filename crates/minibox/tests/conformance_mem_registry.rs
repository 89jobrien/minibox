#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::doc_markdown,
    clippy::uninlined_format_args
)]
//! Conformance tests for the in-memory test registry (`common::mem_registry`).
//!
//! The e2e suites trust `MemRegistry` to behave like a real OCI registry. This
//! file pins that down: one contract, [`assert_registry_contract`], is run
//! against every implementation of the Distribution Spec the tests use.
//!
//! - `MemRegistry::start()` and `MemRegistry::start_strict()` always run.
//! - A real registry runs only when `CONFORMANCE_REGISTRY_HOST` is set (for
//!   example `localhost:5001`); otherwise that test returns early.
//!
//! The strict registry additionally refuses a manifest whose config or layer
//! blobs were never uploaded (`400 MANIFEST_BLOB_UNKNOWN`).

mod common {
    pub mod mem_registry;
}

use common::mem_registry::MemRegistry;
use reqwest::{Client, StatusCode};
use sha2::{Digest, Sha256};

const MANIFEST_TYPE: &str = "application/vnd.oci.image.manifest.v1+json";

fn digest_of(bytes: &[u8]) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(bytes)))
}

fn client() -> Client {
    Client::builder()
        .no_proxy()
        .build()
        .expect("reqwest client builds")
}

/// Resolve an upload `Location`, which may be absolute or host-relative.
fn resolve(host: &str, location: &str) -> String {
    if location.starts_with("http://") || location.starts_with("https://") {
        location.to_owned()
    } else {
        format!("http://{host}{location}")
    }
}

/// Upload `bytes` as a blob and return its digest.
async fn upload_blob(c: &Client, host: &str, repo: &str, bytes: &[u8]) -> String {
    let start = c
        .post(format!("http://{host}/v2/{repo}/blobs/uploads/"))
        .send()
        .await
        .expect("start upload");
    assert_eq!(start.status(), StatusCode::ACCEPTED, "upload start status");
    let location = start
        .headers()
        .get("location")
        .expect("upload start returns Location")
        .to_str()
        .expect("Location is ascii")
        .to_owned();
    let digest = digest_of(bytes);
    let sep = if location.contains('?') { '&' } else { '?' };
    let url = format!(
        "{}{sep}digest={}",
        resolve(host, &location),
        digest.replace(':', "%3A")
    );
    let put = c
        .put(url)
        .header("content-type", "application/octet-stream")
        .body(bytes.to_vec())
        .send()
        .await
        .expect("finish upload");
    assert_eq!(put.status(), StatusCode::CREATED, "blob PUT status");
    assert_eq!(
        put.headers()
            .get("docker-content-digest")
            .and_then(|v| v.to_str().ok()),
        Some(digest.as_str()),
        "blob PUT echoes Docker-Content-Digest"
    );
    digest
}

fn manifest_for(config_digest: &str, config_len: usize, layer: &str, layer_len: usize) -> Vec<u8> {
    serde_json::json!({
        "schemaVersion": 2,
        "mediaType": MANIFEST_TYPE,
        "config": {
            "mediaType": "application/vnd.oci.image.config.v1+json",
            "digest": config_digest,
            "size": config_len,
        },
        "layers": [{
            "mediaType": "application/vnd.oci.image.layer.v1.tar+gzip",
            "digest": layer,
            "size": layer_len,
        }],
    })
    .to_string()
    .into_bytes()
}

/// The behaviour every registry the tests rely on must provide.
async fn assert_registry_contract(host: &str, repo: &str) {
    let c = client();

    // Version check.
    let ping = c
        .get(format!("http://{host}/v2/"))
        .send()
        .await
        .expect("ping");
    assert_eq!(ping.status(), StatusCode::OK, "GET /v2/ status");

    // Blob upload with a mismatched digest is refused.
    let start = c
        .post(format!("http://{host}/v2/{repo}/blobs/uploads/"))
        .send()
        .await
        .expect("start upload");
    assert_eq!(start.status(), StatusCode::ACCEPTED);
    let location = start
        .headers()
        .get("location")
        .expect("Location header")
        .to_str()
        .expect("ascii")
        .to_owned();
    let wrong = digest_of(b"something else");
    let sep = if location.contains('?') { '&' } else { '?' };
    let bad = c
        .put(format!(
            "{}{sep}digest={}",
            resolve(host, &location),
            wrong.replace(':', "%3A")
        ))
        .body(b"actual bytes".to_vec())
        .send()
        .await
        .expect("bad upload");
    assert_eq!(
        bad.status(),
        StatusCode::BAD_REQUEST,
        "digest mismatch is rejected"
    );

    // Blob round trip.
    let config = br#"{"architecture":"amd64","os":"linux"}"#;
    let layer = b"layer-bytes-for-conformance";
    let config_digest = upload_blob(&c, host, repo, config).await;
    let layer_digest = upload_blob(&c, host, repo, layer).await;

    let got = c
        .get(format!("http://{host}/v2/{repo}/blobs/{layer_digest}"))
        .send()
        .await
        .expect("blob GET");
    assert_eq!(got.status(), StatusCode::OK, "blob GET status");
    assert_eq!(
        got.bytes().await.expect("blob body").as_ref(),
        layer,
        "blob GET returns uploaded bytes"
    );

    let head = c
        .head(format!("http://{host}/v2/{repo}/blobs/{layer_digest}"))
        .send()
        .await
        .expect("blob HEAD");
    assert_eq!(head.status(), StatusCode::OK, "blob HEAD status");
    let len = head
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok());
    assert_eq!(len, Some(layer.len()), "blob HEAD Content-Length");

    let missing = c
        .get(format!(
            "http://{host}/v2/{repo}/blobs/{}",
            digest_of(b"never uploaded")
        ))
        .send()
        .await
        .expect("missing blob GET");
    assert_eq!(missing.status(), StatusCode::NOT_FOUND, "missing blob");

    // Manifest round trip, by tag and by digest.
    let manifest = manifest_for(&config_digest, config.len(), &layer_digest, layer.len());
    let manifest_digest = digest_of(&manifest);
    let put = c
        .put(format!("http://{host}/v2/{repo}/manifests/latest"))
        .header("content-type", MANIFEST_TYPE)
        .body(manifest.clone())
        .send()
        .await
        .expect("manifest PUT");
    assert_eq!(put.status(), StatusCode::CREATED, "manifest PUT status");
    assert_eq!(
        put.headers()
            .get("docker-content-digest")
            .and_then(|v| v.to_str().ok()),
        Some(manifest_digest.as_str()),
        "manifest PUT Docker-Content-Digest is the body sha256"
    );

    for reference in ["latest", manifest_digest.as_str()] {
        let r = c
            .get(format!("http://{host}/v2/{repo}/manifests/{reference}"))
            .header("accept", MANIFEST_TYPE)
            .send()
            .await
            .expect("manifest GET");
        assert_eq!(r.status(), StatusCode::OK, "manifest GET {reference}");
        assert_eq!(
            r.headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok()),
            Some(MANIFEST_TYPE),
            "manifest GET {reference} Content-Type"
        );
        assert_eq!(
            r.bytes().await.expect("manifest body").as_ref(),
            manifest.as_slice(),
            "manifest GET {reference} returns stored bytes"
        );
    }

    let mhead = c
        .head(format!("http://{host}/v2/{repo}/manifests/latest"))
        .header("accept", MANIFEST_TYPE)
        .send()
        .await
        .expect("manifest HEAD");
    assert_eq!(mhead.status(), StatusCode::OK, "manifest HEAD status");

    let absent = c
        .get(format!("http://{host}/v2/{repo}/manifests/nope"))
        .send()
        .await
        .expect("missing manifest GET");
    assert_eq!(absent.status(), StatusCode::NOT_FOUND, "missing manifest");
}

#[tokio::test]
async fn mem_registry_lenient_satisfies_registry_contract() {
    let reg = MemRegistry::start().await.expect("start registry");
    assert_registry_contract(reg.host(), "conformance/lenient").await;
}

#[tokio::test]
async fn mem_registry_strict_satisfies_registry_contract() {
    let reg = MemRegistry::start_strict().await.expect("start registry");
    assert_registry_contract(reg.host(), "conformance/strict").await;
}

#[tokio::test]
async fn real_registry_satisfies_registry_contract() {
    let Ok(host) = std::env::var("CONFORMANCE_REGISTRY_HOST") else {
        return;
    };
    assert_registry_contract(&host, "minibox-conformance/contract").await;
}

#[tokio::test]
async fn mem_registry_strict_manifest_with_unknown_blobs_is_rejected() {
    let reg = MemRegistry::start_strict().await.expect("start registry");
    let host = reg.host();
    let repo = "conformance/unknown";
    let c = client();

    let manifest = manifest_for(&digest_of(b"cfg"), 3, &digest_of(b"layer"), 5);
    let r = c
        .put(format!("http://{host}/v2/{repo}/manifests/latest"))
        .header("content-type", MANIFEST_TYPE)
        .body(manifest.clone())
        .send()
        .await
        .expect("manifest PUT");
    assert_eq!(r.status(), StatusCode::BAD_REQUEST);
    let body = r.text().await.expect("error body");
    assert!(
        body.contains("MANIFEST_BLOB_UNKNOWN"),
        "error body names the code: {body}"
    );
    assert!(!reg.has_manifest(repo, "latest"), "nothing was stored");

    // Uploading only the config is still not enough.
    let cfg = upload_blob(&c, host, repo, b"cfg").await;
    assert!(reg.has_blob(&cfg));
    let r = c
        .put(format!("http://{host}/v2/{repo}/manifests/latest"))
        .header("content-type", MANIFEST_TYPE)
        .body(manifest.clone())
        .send()
        .await
        .expect("manifest PUT");
    assert_eq!(r.status(), StatusCode::BAD_REQUEST, "layer still missing");

    // Once the layer exists the same manifest is accepted.
    upload_blob(&c, host, repo, b"layer").await;
    let r = c
        .put(format!("http://{host}/v2/{repo}/manifests/latest"))
        .header("content-type", MANIFEST_TYPE)
        .body(manifest)
        .send()
        .await
        .expect("manifest PUT");
    assert_eq!(r.status(), StatusCode::CREATED);
    assert!(reg.has_manifest(repo, "latest"));
}
