//! In-process, in-memory OCI registry for the e2e tests.
//!
//! Implements just enough of the Distribution Spec v1 for minibox's push and
//! pull clients: `GET /v2/`, monolithic blob upload (`POST` then `PUT
//! ?digest=`), blob and manifest `HEAD`/`GET`, manifest `PUT`, and a dummy
//! `GET /token` endpoint so the pull client's bearer step succeeds. No
//! container runtime or external process is needed.
//!
//! [`MemRegistry::start_strict`] additionally enforces the real-registry rule
//! that a manifest may only be stored once every blob it references exists,
//! answering `400 MANIFEST_BLOB_UNKNOWN` otherwise.

#![allow(dead_code, clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::response::Response;
use sha2::{Digest, Sha256};
use tokio::task::JoinHandle;

const MAX_BODY: usize = 1 << 32;
const DEFAULT_MANIFEST_TYPE: &str = "application/vnd.oci.image.manifest.v1+json";

#[derive(Default)]
struct Store {
    /// digest -> bytes (blobs are shared across repositories, which is
    /// sufficient for a single-run test registry).
    blobs: HashMap<String, Bytes>,
    /// (repo, tag-or-digest) -> (content type, bytes)
    manifests: HashMap<(String, String), (String, Bytes)>,
    next_upload: u64,
    /// Reject manifests that reference blobs the registry does not hold.
    strict: bool,
}

/// A running in-memory registry bound to an ephemeral localhost port.
pub struct MemRegistry {
    host: String,
    store: Arc<Mutex<Store>>,
    task: JoinHandle<()>,
}

impl MemRegistry {
    /// Bind `127.0.0.1:0` and start serving.
    pub async fn start() -> std::io::Result<Self> {
        Self::bind(false).await
    }

    /// Like [`start`](Self::start), but a manifest `PUT` whose config or layer
    /// blobs are missing is refused with `400 MANIFEST_BLOB_UNKNOWN`, as a real
    /// registry does.
    pub async fn start_strict() -> std::io::Result<Self> {
        Self::bind(true).await
    }

    async fn bind(strict: bool) -> std::io::Result<Self> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let host = listener.local_addr()?.to_string();
        let store = Arc::new(Mutex::new(Store {
            strict,
            ..Store::default()
        }));
        let app = Router::new()
            .fallback(handle)
            .with_state(Arc::clone(&store));
        let task = tokio::spawn(async move {
            if let Err(e) = axum::serve(listener, app).await {
                eprintln!("mem registry stopped: {e}");
            }
        });
        Ok(Self { host, store, task })
    }

    /// `host:port` suitable for an image reference and `http://{host}/v2`.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// Whether a blob with this digest has been uploaded.
    #[must_use]
    pub fn has_blob(&self, digest: &str) -> bool {
        self.store
            .lock()
            .expect("store lock")
            .blobs
            .contains_key(digest)
    }

    /// Whether a manifest is stored for `repo` under `reference` (tag or digest).
    #[must_use]
    pub fn has_manifest(&self, repo: &str, reference: &str) -> bool {
        self.store
            .lock()
            .expect("store lock")
            .manifests
            .contains_key(&(repo.to_owned(), reference.to_owned()))
    }
}

/// Digests a manifest references that are absent from `blobs`.
fn missing_blobs(manifest: &[u8], blobs: &HashMap<String, Bytes>) -> Vec<String> {
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(manifest) else {
        return Vec::new();
    };
    let config = v.pointer("/config/digest");
    let layers = v
        .get("layers")
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
        .filter_map(|l| l.get("digest"));
    config
        .into_iter()
        .chain(layers)
        .filter_map(|d| d.as_str())
        .filter(|d| !blobs.contains_key(*d))
        .map(str::to_owned)
        .collect()
}

fn blob_unknown(missing: &[String]) -> Response {
    let body = serde_json::json!({
        "errors": [{
            "code": "MANIFEST_BLOB_UNKNOWN",
            "message": "blob unknown to registry",
            "detail": missing,
        }]
    });
    resp(StatusCode::BAD_REQUEST)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .expect("error response builds")
}

impl Drop for MemRegistry {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn resp(status: StatusCode) -> axum::http::response::Builder {
    Response::builder()
        .status(status)
        .header("Docker-Distribution-Api-Version", "registry/2.0")
}

fn empty(status: StatusCode) -> Response {
    resp(status)
        .body(Body::empty())
        .expect("static response builds")
}

fn digest_of(bytes: &[u8]) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(bytes)))
}

async fn handle(State(store): State<Arc<Mutex<Store>>>, req: Request) -> Response {
    let (parts, body) = req.into_parts();
    let path = parts.uri.path().to_owned();
    let query = parts.uri.query().unwrap_or("").to_owned();
    let host = parts
        .headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost")
        .to_owned();

    if path == "/token" {
        return resp(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"token":"t"}"#))
            .expect("token response builds");
    }
    if path == "/v2/" || path == "/v2" {
        return empty(StatusCode::OK);
    }
    let Some(rest) = path.strip_prefix("/v2/") else {
        return empty(StatusCode::NOT_FOUND);
    };

    // POST /v2/<repo>/blobs/uploads/
    if let Some(repo) = rest.strip_suffix("/blobs/uploads/")
        && parts.method == Method::POST
    {
        let id = {
            let mut s = store.lock().expect("store lock");
            s.next_upload += 1;
            s.next_upload
        };
        return resp(StatusCode::ACCEPTED)
            .header(
                header::LOCATION,
                format!("http://{host}/v2/{repo}/blobs/uploads/{id}"),
            )
            .body(Body::empty())
            .expect("upload response builds");
    }

    // PUT /v2/<repo>/blobs/uploads/<id>?digest=<digest>
    if let Some((_, _id)) = rest.split_once("/blobs/uploads/")
        && parts.method == Method::PUT
    {
        let Some(want) = query
            .split('&')
            .find_map(|kv| kv.strip_prefix("digest="))
            .map(|d| d.replace("%3A", ":").replace("%3a", ":"))
        else {
            return empty(StatusCode::BAD_REQUEST);
        };
        let Ok(bytes) = axum::body::to_bytes(body, MAX_BODY).await else {
            return empty(StatusCode::PAYLOAD_TOO_LARGE);
        };
        if digest_of(&bytes) != want {
            return empty(StatusCode::BAD_REQUEST);
        }
        store
            .lock()
            .expect("store lock")
            .blobs
            .insert(want.clone(), bytes);
        return resp(StatusCode::CREATED)
            .header("Docker-Content-Digest", want)
            .body(Body::empty())
            .expect("blob created response builds");
    }

    // HEAD|GET /v2/<repo>/blobs/<digest>
    if let Some((_, digest)) = rest.rsplit_once("/blobs/")
        && matches!(parts.method, Method::GET | Method::HEAD)
    {
        let found = store.lock().expect("store lock").blobs.get(digest).cloned();
        return match found {
            Some(bytes) => blob_response(&parts.method, "application/octet-stream", digest, bytes),
            None => empty(StatusCode::NOT_FOUND),
        };
    }

    // PUT|GET|HEAD /v2/<repo>/manifests/<reference>
    if let Some((repo, reference)) = rest.rsplit_once("/manifests/") {
        let key = (repo.to_owned(), reference.to_owned());
        match parts.method {
            Method::PUT => {
                let ctype = parts
                    .headers
                    .get(header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or(DEFAULT_MANIFEST_TYPE)
                    .to_owned();
                let Ok(bytes) = axum::body::to_bytes(body, MAX_BODY).await else {
                    return empty(StatusCode::PAYLOAD_TOO_LARGE);
                };
                let digest = digest_of(&bytes);
                {
                    let mut s = store.lock().expect("store lock");
                    if s.strict {
                        let missing = missing_blobs(&bytes, &s.blobs);
                        if !missing.is_empty() {
                            return blob_unknown(&missing);
                        }
                    }
                    s.manifests.insert(
                        (repo.to_owned(), digest.clone()),
                        (ctype.clone(), bytes.clone()),
                    );
                    s.manifests.insert(key, (ctype, bytes));
                }
                return resp(StatusCode::CREATED)
                    .header("Docker-Content-Digest", digest)
                    .body(Body::empty())
                    .expect("manifest created response builds");
            }
            Method::GET | Method::HEAD => {
                let found = store
                    .lock()
                    .expect("store lock")
                    .manifests
                    .get(&key)
                    .cloned();
                return match found {
                    Some((ctype, bytes)) => {
                        let digest = digest_of(&bytes);
                        blob_response(&parts.method, &ctype, &digest, bytes)
                    }
                    None => empty(StatusCode::NOT_FOUND),
                };
            }
            _ => {}
        }
    }

    empty(StatusCode::NOT_FOUND)
}

fn blob_response(method: &Method, ctype: &str, digest: &str, bytes: Bytes) -> Response {
    let len = bytes.len();
    let body = if *method == Method::HEAD {
        Body::empty()
    } else {
        Body::from(bytes)
    };
    resp(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            HeaderValue::from_str(ctype).expect("content type is ascii"),
        )
        .header(header::CONTENT_LENGTH, len)
        .header("Docker-Content-Digest", digest)
        .body(body)
        .expect("blob response builds")
}
