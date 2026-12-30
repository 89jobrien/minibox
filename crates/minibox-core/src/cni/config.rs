//! Parsing of CNI `.conflist` network configuration files.
//!
//! This is the pure, I/O-light half of the configuration handling. The
//! async plugin-chain orchestration that consumes these types lives in the
//! `minibox` crate (`minibox::adapters::cni::chain`).

use crate::cni::error::CniError;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// A parsed CNI network configuration list (`.conflist`).
#[derive(Debug, Clone, Deserialize)]
pub struct NetworkConfigList {
    /// CNI specification version the list was written against.
    #[serde(rename = "cniVersion")]
    pub cni_version: String,
    /// Network name.
    pub name: String,
    /// Ordered plugin chain.
    pub plugins: Vec<PluginConfig>,
}

/// One plugin entry in a [`NetworkConfigList`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    /// Plugin binary name (e.g. `"bridge"`, `"host-local"`).
    #[serde(rename = "type")]
    pub plugin_type: String,
    /// The plugin's own configuration fields, kept as raw JSON because each
    /// plugin defines its own schema.
    #[serde(flatten)]
    pub raw: serde_json::Value,
}

impl NetworkConfigList {
    /// Read and parse a `.conflist` file.
    ///
    /// # Errors
    ///
    /// Returns [`CniError::Io`] if the file cannot be read and
    /// [`CniError::ConfigParse`] if it is not valid conflist JSON.
    pub fn from_file(path: &Path) -> Result<Self, CniError> {
        let bytes = std::fs::read(path)?;
        let parsed = serde_json::from_slice(&bytes)?;
        Ok(parsed)
    }

    /// Validate the list's `cniVersion` against the supported set.
    ///
    /// # Errors
    ///
    /// Returns [`CniError::UnsupportedSpecVersion`] if the version is not
    /// supported.
    pub fn checked_spec_version(&self) -> Result<&'static str, CniError> {
        crate::cni::version::validate_spec_version(&self.cni_version)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_conflist(contents: &str) -> tempfile::NamedTempFile {
        let mut file = tempfile::NamedTempFile::new().expect("tempfile");
        file.write_all(contents.as_bytes()).expect("write conflist");
        file
    }

    fn conflist_with_version(version: &str) -> NetworkConfigList {
        NetworkConfigList {
            cni_version: version.to_string(),
            name: "minibox0".to_string(),
            plugins: vec![PluginConfig {
                plugin_type: "does-not-exist".to_string(),
                raw: serde_json::json!({"type": "does-not-exist"}),
            }],
        }
    }

    #[test]
    fn from_file_parses_plugin_chain() {
        let file = write_conflist(
            r#"{"cniVersion":"1.0.0","name":"minibox0","plugins":[{"type":"bridge","bridge":"minibox0"},{"type":"portmap","capabilities":{"portMappings":true}}]}"#,
        );
        let list = NetworkConfigList::from_file(file.path()).expect("parse");
        assert_eq!(list.name, "minibox0");
        assert_eq!(list.plugins.len(), 2);
        assert_eq!(list.plugins[0].plugin_type, "bridge");
        assert_eq!(list.plugins[1].plugin_type, "portmap");
    }

    #[test]
    fn from_file_rejects_malformed_json() {
        let file = write_conflist("not json");
        let err = NetworkConfigList::from_file(file.path()).expect_err("must fail");
        assert!(matches!(err, CniError::ConfigParse(_)), "got {err:?}");
    }

    #[test]
    fn from_file_rejects_missing_file() {
        let err = NetworkConfigList::from_file(Path::new("/nonexistent/x.conflist"))
            .expect_err("must fail");
        assert!(matches!(err, CniError::Io(_)), "got {err:?}");
    }

    #[test]
    fn checked_spec_version_accepts_the_crate_constant() {
        let list = conflist_with_version(crate::cni::version::CNI_SPEC_VERSION);
        assert_eq!(
            list.checked_spec_version().expect("supported"),
            crate::cni::version::CNI_SPEC_VERSION
        );
    }

    #[test]
    fn checked_spec_version_rejects_an_unsupported_version() {
        let list = conflist_with_version("0.3.1");
        let err = list.checked_spec_version().expect_err("must fail");
        assert!(
            matches!(err, CniError::UnsupportedSpecVersion { .. }),
            "got {err:?}"
        );
    }
}
