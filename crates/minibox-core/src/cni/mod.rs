//! CNI plugin exec protocol: pure domain layer.
//!
//! The network namespace is passed around as an opaque `&str`; nothing here
//! touches the host. The side-effecting halves (plugin process execution,
//! `/proc` namespace handling, the `NetworkProvider` adapter and the
//! `minibox-cni-bridge` / `minibox-cni-verify` binaries) live in
//! `minibox::adapters::cni`.
//!
//! The CNI spec version is defined only in [`version::CNI_SPEC_VERSION`].
//!
//! # Layout
//!
//! - [`version`], [`plugin`], [`rollout`], [`config`], [`result`] and
//!   [`error`] are the pure layer.
//! - Adapters implement the ports [`PluginEnvironment`],
//!   [`NamespaceAttachment`] and [`PluginProbe`].

pub mod config;
pub mod error;
pub mod plugin;
pub mod result;
pub mod rollout;
pub mod version;

pub use config::{NetworkConfigList, PluginConfig};
pub use error::CniError;
pub use plugin::{
    AttachmentRequest, CniCommand, NamespaceAttachment, PluginEnvironment, PluginRequest,
};
pub use result::{CniDns, CniErrorPayload, CniInterface, CniIpConfig, CniResult};
pub use rollout::{CniPreflightReport, CniRollout, PluginProbe};
pub use version::{CNI_SPEC_VERSION, VersionInfo, validate_spec_version, version_info};
