//! Regression test for the `MANIFEST_BLOB_UNKNOWN` push bug.
//!
//! `OciPushAdapter::push_image` once uploaded layers but not the image config
//! blob, so strict registries rejected the manifest with `400
//! MANIFEST_BLOB_UNKNOWN`. This test pushes a committed image to the strict
//! in-memory registry and asserts the config blob and manifest both landed.
//!
//! Fast, hermetic, no root and no external registry: runs in the normal test
//! run. Permanent; do not delete.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::doc_markdown
)]

mod common {
    pub mod mem_registry;
}

use std::sync::Arc;

use common::mem_registry::MemRegistry;
use minibox::adapters::{OciPushAdapter, commit_upper_dir_to_image};
use minibox::testing::fixtures::WritableUpperDirFixture;
use minibox_core::domain::{CommitConfig, DynImagePusher, RegistryCredentials};
use minibox_core::image::ImageStore;
use minibox_core::image::reference::ImageRef;
use minibox_core::image::registry::RegistryClient;

#[tokio::test]
async fn push_image_uploads_config_blob_before_manifest() {
    let registry = MemRegistry::start_strict()
        .await
        .expect("start strict registry");
    let host = registry.host().to_string();

    let tmp = tempfile::tempdir().expect("tempdir");
    let store = Arc::new(ImageStore::new(tmp.path().join("images")).expect("ImageStore::new"));

    let upper = WritableUpperDirFixture::new().expect("upper dir fixture");
    let commit_config = CommitConfig {
        author: None,
        message: Some("push config blob regression".to_string()),
        env_overrides: vec![],
        cmd_override: None,
        include_volumes: false,
    };
    // The store files images by the full reference, so the commit target must
    // match the ref that is pushed below.
    commit_upper_dir_to_image(
        Arc::clone(&store),
        &upper.upper_dir,
        &format!("{host}/regtest/pushcfg:v1"),
        &commit_config,
    )
    .expect("commit upper dir to image");

    let client = RegistryClient::new().expect("RegistryClient::new");
    let pusher: DynImagePusher = Arc::new(OciPushAdapter::new(client, Arc::clone(&store)));

    let image_ref = ImageRef::parse(&format!("{host}/regtest/pushcfg:v1")).expect("parse ref");
    let result = pusher
        .push_image(&image_ref, &RegistryCredentials::Anonymous, None)
        .await
        .expect("push must succeed against a strict registry");

    assert!(
        result.digest.starts_with("sha256:"),
        "push digest must be a sha256 digest, got {}",
        result.digest
    );
    assert!(
        registry.has_manifest("regtest/pushcfg", "v1"),
        "manifest must be stored under its tag"
    );

    // The config blob referenced by the stored manifest must exist.
    let http = reqwest::Client::builder()
        .no_proxy()
        .build()
        .expect("reqwest client");
    let manifest: serde_json::Value = http
        .get(format!("http://{host}/v2/regtest/pushcfg/manifests/v1"))
        .send()
        .await
        .expect("manifest GET")
        .json()
        .await
        .expect("manifest JSON");
    let config_digest = manifest["config"]["digest"]
        .as_str()
        .expect("manifest has config.digest");
    assert!(
        registry.has_blob(config_digest),
        "config blob {config_digest} must be uploaded before the manifest"
    );
}
