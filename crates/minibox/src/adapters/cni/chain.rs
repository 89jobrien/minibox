//! CNI plugin chain orchestration (ADD with rollback, DEL best-effort).

use super::exec::exec_plugin;
use minibox_core::cni::{CniError, CniResult, NetworkConfigList, PluginConfig};
use std::path::PathBuf;

/// Run the plugin chain in ADD mode, threading each plugin's result into the
/// next as `prevResult`.
///
/// # Errors
///
/// Returns the first plugin failure after a best-effort DEL rollback of the
/// plugins that already succeeded. An unsupported `cniVersion` is rejected
/// before any plugin is spawned.
#[tracing::instrument(
    skip(list, cni_path),
    fields(network = %list.name, plugin_count = list.plugins.len())
)]
pub async fn add(
    list: &NetworkConfigList,
    cni_path: &[PathBuf],
    netns: &str,
    container_id: &str,
    ifname: &str,
) -> Result<CniResult, CniError> {
    list.checked_spec_version()?;
    let mut prev_result: Option<serde_json::Value> = None;
    let mut succeeded: Vec<&PluginConfig> = Vec::new();
    for plugin in &list.plugins {
        match exec_plugin(
            cni_path,
            plugin,
            "ADD",
            netns,
            container_id,
            ifname,
            prev_result.as_ref(),
        )
        .await
        {
            Ok(result) => {
                succeeded.push(plugin);
                prev_result = Some(result);
            }
            Err(err) => {
                for rollback_plugin in succeeded.iter().rev() {
                    if let Err(rollback_err) = exec_plugin(
                        cni_path,
                        rollback_plugin,
                        "DEL",
                        netns,
                        container_id,
                        ifname,
                        None,
                    )
                    .await
                    {
                        tracing::warn!(
                            plugin = %rollback_plugin.plugin_type,
                            error = %rollback_err,
                            "cni: rollback DEL failed after mid-chain ADD failure"
                        );
                    }
                }
                return Err(err);
            }
        }
    }
    let final_result = prev_result.ok_or_else(|| CniError::PluginError {
        plugin: list.name.clone(),
        code: None,
        msg: "empty plugin chain produced no result".to_string(),
        details: None,
    })?;
    serde_json::from_value(final_result).map_err(CniError::ConfigParse)
}

/// Run the plugin chain in DEL mode, in reverse order.
///
/// DEL is idempotent and best-effort per the CNI spec: individual plugin
/// failures are logged and do not stop the teardown. An unsupported
/// `cniVersion` is still rejected outright.
///
/// # Errors
///
/// Returns an error only when the conflist `cniVersion` is unsupported.
#[tracing::instrument(
    skip(list, cni_path),
    fields(network = %list.name, plugin_count = list.plugins.len())
)]
pub async fn del(
    list: &NetworkConfigList,
    cni_path: &[PathBuf],
    netns: &str,
    container_id: &str,
    ifname: &str,
) -> Result<(), CniError> {
    list.checked_spec_version()?;
    for plugin in list.plugins.iter().rev() {
        if let Err(err) =
            exec_plugin(cni_path, plugin, "DEL", netns, container_id, ifname, None).await
        {
            tracing::warn!(
                plugin = %plugin.plugin_type,
                error = %err,
                "cni: plugin DEL failed during teardown"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use serde_json::json;

    fn write_executable(dir: &std::path::Path, name: &str, script: &str) {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        std::fs::write(&path, script).expect("write plugin script");
        let mut perms = std::fs::metadata(&path).expect("metadata").permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&path, perms).expect("chmod plugin script");
    }

    fn two_plugin_list() -> NetworkConfigList {
        NetworkConfigList {
            cni_version: "1.0.0".to_string(),
            name: "minibox0".to_string(),
            plugins: vec![
                PluginConfig {
                    plugin_type: "fake-bridge".to_string(),
                    raw: json!({"type": "fake-bridge"}),
                },
                PluginConfig {
                    plugin_type: "fake-portmap".to_string(),
                    raw: json!({"type": "fake-portmap"}),
                },
            ],
        }
    }

    fn conflist_with_version(version: &str) -> NetworkConfigList {
        NetworkConfigList {
            cni_version: version.to_string(),
            name: "minibox0".to_string(),
            plugins: vec![PluginConfig {
                plugin_type: "does-not-exist".to_string(),
                raw: json!({"type": "does-not-exist"}),
            }],
        }
    }

    #[tokio::test]
    async fn add_threads_prev_result_across_chain() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_executable(
            dir.path(),
            "fake-bridge",
            "#!/bin/sh\necho '{\"cniVersion\":\"1.0.0\",\"ips\":[{\"address\":\"10.0.0.5/24\"}]}'\nexit 0\n",
        );
        write_executable(
            dir.path(),
            "fake-portmap",
            "#!/bin/sh\ncat > /tmp/minibox-cni-test-portmap-input.json\nif grep -q '10.0.0.5/24' /tmp/minibox-cni-test-portmap-input.json; then\necho '{\"cniVersion\":\"1.0.0\",\"ips\":[{\"address\":\"10.0.0.5/24\"}]}'\nexit 0\nelse\nexit 1\nfi\n",
        );
        let list = two_plugin_list();
        let result = add(
            &list,
            &[dir.path().to_path_buf()],
            "/fake/netns",
            "container-1",
            "eth0",
        )
        .await
        .expect("chain ADD");
        assert_eq!(result.ips[0].address, "10.0.0.5/24");
        let _ = std::fs::remove_file("/tmp/minibox-cni-test-portmap-input.json");
    }

    #[tokio::test]
    async fn add_rolls_back_succeeded_plugins_on_mid_chain_failure() {
        let dir = tempfile::tempdir().expect("tempdir");
        let marker = dir.path().join("bridge-was-deleted");
        write_executable(
            dir.path(),
            "fake-bridge",
            &format!(
                "#!/bin/sh\nif [ \"$CNI_COMMAND\" = \"ADD\" ]; then\n  echo '{{\"cniVersion\":\"1.0.0\"}}'\nelif [ \"$CNI_COMMAND\" = \"DEL\" ]; then\n  touch {}\nfi\nexit 0\n",
                marker.display()
            ),
        );
        write_executable(
            dir.path(),
            "fake-portmap",
            "#!/bin/sh\necho '{\"code\":9,\"msg\":\"boom\"}'\nexit 1\n",
        );
        let list = two_plugin_list();
        let err = add(
            &list,
            &[dir.path().to_path_buf()],
            "/fake/netns",
            "container-1",
            "eth0",
        )
        .await
        .expect_err("chain ADD must fail");
        assert!(matches!(err, CniError::PluginError { code: Some(9), .. }));
        assert!(marker.exists(), "bridge DEL rollback must have run");
    }

    #[tokio::test]
    async fn del_runs_all_plugins_in_reverse_even_if_one_fails() {
        let dir = tempfile::tempdir().expect("tempdir");
        let marker = dir.path().join("second-plugin-deleted");
        write_executable(dir.path(), "fake-bridge", "#!/bin/sh\nexit 1\n");
        write_executable(
            dir.path(),
            "fake-portmap",
            &format!("#!/bin/sh\ntouch {}\nexit 0\n", marker.display()),
        );
        let list = two_plugin_list();
        del(
            &list,
            &[dir.path().to_path_buf()],
            "/fake/netns",
            "container-1",
            "eth0",
        )
        .await
        .expect("DEL is best-effort");
        assert!(
            marker.exists(),
            "portmap DEL must run despite bridge failure"
        );
    }

    #[tokio::test]
    async fn add_rejects_an_unsupported_conflist_version_before_spawning_a_plugin() {
        let list = conflist_with_version("0.3.1");
        let err = add(&list, &[], "/fake/netns", "container-1", "eth0")
            .await
            .expect_err("unsupported version must be rejected");
        assert!(matches!(err, CniError::UnsupportedSpecVersion { .. }));
    }

    #[tokio::test]
    async fn del_rejects_an_unsupported_conflist_version_before_spawning_a_plugin() {
        let list = conflist_with_version("0.3.1");
        let err = del(&list, &[], "/fake/netns", "container-1", "eth0")
            .await
            .expect_err("unsupported version must be rejected");
        assert!(matches!(err, CniError::UnsupportedSpecVersion { .. }));
    }
}
