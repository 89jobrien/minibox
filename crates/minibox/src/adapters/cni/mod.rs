//! CNI adapters: plugin execution, chain orchestration and the
//! [`CniNetworkProvider`] network adapter.
//!
//! The pure domain types (versions, requests, results, rollout checks, config
//! parsing) live in `minibox_core::cni`. This module implements the ports
//! defined there.

pub mod chain;
pub mod env;
pub mod exec;
pub mod namespace;
pub mod probe;
pub mod provider;

pub use env::ProcessEnvironment;
pub use namespace::UnimplementedNamespaceAttachment;
pub use probe::ExecPluginProbe;
pub use provider::CniNetworkProvider;
