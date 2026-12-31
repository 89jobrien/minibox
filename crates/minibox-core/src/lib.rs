#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::doc_markdown,
        clippy::uninlined_format_args,
        clippy::redundant_clone,
        clippy::redundant_closure,
        clippy::redundant_closure_for_method_calls,
        clippy::single_char_pattern,
        clippy::match_same_arms,
        clippy::map_unwrap_or,
        clippy::manual_assert,
        clippy::ptr_as_ptr,
        clippy::ref_as_ptr,
        clippy::must_use_candidate,
        clippy::missing_const_for_fn,
        clippy::unreadable_literal,
        clippy::type_complexity,
        clippy::float_cmp,
        clippy::cast_lossless,
        clippy::diverging_sub_expression,
        clippy::single_match_else,
        clippy::items_after_test_module,
    )
)]
//! # minibox-core
//!
//! Cross-platform shared types, domain traits, protocol definitions, and
//! image handling for the Minibox container runtime.
//!
//! ## Module overview
//!
//! | Module | Purpose |
//! |--------|---------|
//! | [`domain`] | Hexagonal-architecture ports: trait definitions for [`domain::ImageRegistry`], [`domain::FilesystemProvider`], [`domain::ResourceLimiter`], and [`domain::ContainerRuntime`]. Zero infrastructure dependencies. |
//! | [`adapters`] | Cross-platform adapter implementations: Docker Hub registry, mock test doubles, and shared test fixtures. |
//! | [`image`] | OCI image handling: parsing `image:tag` references, Docker Hub v2 registry client (anonymous token auth), manifest parsing, and tar layer extraction with path-traversal protection. |
//! | [`protocol`] | Newline-delimited JSON types for the Unix socket protocol between the daemon and CLI. Includes framing helpers and the streaming ephemeral run protocol. |
//! | [`preflight`] | Host capability probing (cgroups v2, overlay FS, kernel version, systemd). Used by `just doctor` and the `require_capability!` test macro. |
//! | [`adapter_registry`] | The single adapter table: which suites exist, which are compiled in, and which the environment selects. Shared by `miniboxd` startup and `mbx doctor`. |
//! | [`doctor`] | Runtime health check engine behind `mbx doctor` — host, virtualization, adapter binaries, CNI plugins, daemon reachability, optional toolchain probes. |
//! | [`error`] | Top-level [`MiniboxError`] type and cross-platform error types. |
//! | [`vm_boot`] | Guest VM boot contract (kernel command line, virtiofs tags, ESP layout) shared by the macOS `vz` adapter and `cargo xtask build-vm-image`. |
//! | [`uid_range`] | UID/GID range allocation derived from the current user namespace's `/proc/self/uid_map`. |
//! | [`atomic_file`] | Crash-durable atomic file replacement (`fsync` + rename + directory `fsync`). |
//! | [`cni`] | CNI protocol types: conflists, plugin requests/results, spec versions, rollout checks. |
//! | [`client`] | Daemon socket client: [`client::DaemonClient`], [`client::DaemonResponseStream`], [`client::DaemonWriter`]. |
//! | [`events`] | Event-broker adapter and compatibility exports. |
//! | [`path`] | Path validation primitives that prevent traversal outside trusted roots; re-exports `InternalPath`. |
//! | [`progress`] | Async-runtime adapters for domain progress sinks. |
//! | [`trace`] | Trace storage port and the file-backed trace adapter. |
//! | [`tracing_init`] | Global tracing subscriber initialization. |
//! | [`typestate`] | Compile-time container lifecycle typestate. |
//!
//! ## Feature flags
//!
//! - `test-utils`: enables mock adapters (`adapters::mocks`, `adapters::test_fixtures`)
//!   for use in other crates' dev-dependencies without `cfg(test)` restrictions.
//! - `vz`: marks the Apple Virtualization.framework adapter as available in
//!   [`adapter_registry::all_adapters`]. Forwarded by `miniboxd/vz`.

pub mod adapter_registry;
pub mod adapters;
pub mod atomic_file;
pub mod cni;
pub mod doctor;
pub mod domain;
pub mod error;
pub mod events;
pub mod path;
pub mod preflight;
pub mod progress;
pub mod protocol;
pub mod trace;
pub mod tracing_init;
pub mod uid_range;
pub mod vm_boot;

pub mod client;
pub mod image;
pub mod typestate;

pub use tracing_init::init_tracing;

pub use error::MiniboxError;
pub use error::{ImageError, RegistryError};
pub use image::ImageStore;
pub use image::reference::{ImageRef, ImageRefError};
#[cfg(feature = "registry")]
pub use image::registry::RegistryClient;
pub use minibox_macros::{adapt, as_any, default_new, require_capability};

/// Convenience re-export of the [`anyhow::Result`] type used throughout this crate.
pub type Result<T> = anyhow::Result<T>;
