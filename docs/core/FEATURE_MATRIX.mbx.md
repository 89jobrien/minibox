---
title: mbx-FEATURE_MATRIX
doctype: FEATURE_MATRIX
project: mbx
status: active
created: 2026-04-19
updated: 2026-12-29
sources:
  - crates/minibox/src/daemon/handler
  - crates/minibox/src/adapters/limiter.rs
  - crates/minibox-domain/src/exec.rs
  - crates/minibox-core/src/events.rs
  - crates/minibox-domain/src/events.rs
  - crates/minibox-core/src/image/registry.rs
  - crates/minibox/src/adapters/ghcr.rs
  - crates/minibox-core/src/image/gc.rs
  - crates/minibox-domain/src/image.rs
  - crates/minibox/src/container/namespace.rs
  - crates/minibox/src/adapters/filesystem.rs
  - crates/minibox/src/adapters/network/bridge.rs
  - crates/minibox/src/daemon/server.rs
  - crates/minibox-core/src/image/layer.rs
  - crates/minibox-domain/src/execution_manifest.rs
  - crates/minibox-domain/src/execution_policy.rs
  - crates/minibox/src/daemon/state.rs
  - crates/miniboxd/src/main.rs
  - crates/minibox/src/adapters/gke.rs
  - crates/minibox/src/adapters/colima.rs
  - crates/minibox/src/adapters/smolvm.rs
  - crates/macbox/src/krun
  - crates/macbox/tests/krun_conformance_tests.rs
  - crates/macbox/tests/krun_adapter_conformance.rs
  - crates/macbox/src/vz
  - crates/minibox/src/adapters/docker_desktop.rs
  - crates/mcp
  - crates/minibox-tui
  - crates/mbx
generated: 2026-09-16
---

# Feature Matrix

Per-platform capability breakdown for minibox adapters.

Last updated: 2026-12-30

> Re-verified 2026-12-22 against `a1ebf424`: the Colima commit path now uses the in-VM
> `nerdctl` committer (#520); adapter capability rows are unchanged.
>
> Re-checked 2026-12-22 for #590: durable state writes are an internal reliability
> fix; adapter rows unchanged.
>
> Re-checked 2026-12-23 for #590: `atomic_file` now uses std `OpenOptions` and `rename` instead of `tempfile`, so isolated feature builds (`fuzzing`) compile without `test-utils`.
>
> Re-checked 2026-12-29 for #630 review: No feature flags changed: daemon state and trace writes now run through `spawn_blocking` (#630 review); build and feature behaviour is unchanged.
>
> Re-checked 2026-12-30 for the minibox-cni fold-in: `crates/miniboxd/src/main.rs` now builds `CniNetworkProvider` via `minibox::adapters::cni`; the `cni` feature flag is unchanged.

---

## Adapter Suites

<!-- BEGIN GENERATED: adapter-suites -->
| Adapter | Platforms | Maturity | Default roles |
| --- | --- | --- | --- |
| `colima` | `linux`, `macos` | Experimental | -- |
| `gke` | `linux` | Production | -- |
| `krun` | `linux`, `macos` | Experimental | `macos_fallback` |
| `native` | `linux` | Production | `linux_fallback` |
| `smolvm` | `linux`, `macos` | Experimental | `unix_default` |
| `vz` | `macos` | Experimental | -- |
| `winbox` | `windows` | Stub | -- |
<!-- END GENERATED: adapter-suites -->

Platform constraints for the suites above:

- `native`[^1]
- `gke`[^2]
- `smolvm`[^3]
- `krun`[^4]
- `vz`[^5]

[^1]: `native` requires root (UID 0); daemon startup rejects non-root native selection. Linux only
      (`cfg!(target_os = "linux")`). Cgroup v2 and overlay FS require kernel support.
[^2]: `gke` is Linux only (`cfg!(target_os = "linux")`). Unprivileged — no root required.
      Uses proot (ptrace) and copy-based filesystem instead of overlay.
[^3]: `smolvm` is compiled only on Unix (`cfg!(unix)`). Not available on Windows builds.
      Requires the `smolvm` binary on PATH at runtime.
[^4]: `krun` fallback platform-splits: `native` on Linux, `krun` on macOS, when
      `smolvm` binary is absent and `MINIBOX_ADAPTER` is unset.
[^5]: `vz` requires macOS + the `vz` Cargo feature (off by default). Removed
      2026-05-07 (commit `00ee4427`, issue #305) after a Tahoe-beta VZ.framework
      regression (`VZErrorInternal(1)`); code restored 2026-08-15, and the adapter now
      boots a guest end-to-end via a pinned EFI system partition (`cargo xtask
      build-vm-image`) on macOS 26.x (M5 Pro, build 25E246). Still opt-in, off by
      default, and excluded from the shared `run_daemon()`/`AdapterSuite` dispatch —
      VZ requires the GCD main queue for `VZVirtualMachine` construction and its
      completion-handler callbacks, so `vz` is selected in `main()` before the tokio
      runtime starts. See
      `docs/designs/2026-10-22-vz-efi-boot-design.md` for the boot mechanism, evidence,
      and remaining gaps (isolation suite and full agent traffic are not yet green).

---

## Capability Matrix

<!-- BEGIN GENERATED: adapter-capabilities -->
| Capability | `colima` | `gke` | `krun` | `native` | `smolvm` | `vz` | `winbox` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `admission_policy_gate` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `bind_mounts` | No | No | No | Yes | No | No | No |
| `bridge_network` | No | No | No | Yes | No | No | No |
| `build` | Yes | No | No | Yes | Yes | No | No |
| `cgroups_v2` | Yes | No | No | Yes | Yes | Blocked | No |
| `commit` | Yes | No | No | Yes | No | No | No |
| `device_node_rejection` | Yes | Yes | Yes | Yes | Yes | Blocked | Yes |
| `dns` | No | No | No | Yes | No | Blocked | No |
| `docker_hub_v2` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `environment_redaction` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `events` | No | Yes | No | Yes | No | No | No |
| `exec` | Limited | No | No | Yes | No | No | No |
| `execution_manifest` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `ghcr_io` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `ipc_namespace` | Yes | No | Yes | Yes | Yes | Blocked | No |
| `layer_digest_verification` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `logs` | Limited | No | No | Yes | No | No | No |
| `manifest_get_verify` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `mount_namespace` | Yes | No | Yes | Yes | Yes | Blocked | No |
| `network_namespace` | Yes | No | Yes | Yes | Yes | Blocked | No |
| `otlp_export` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `overlay_filesystem` | Yes | Limited | No | Yes | No | Blocked | No |
| `parallel_layer_pull` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `pause_resume` | No | No | No | Yes | No | No | No |
| `peer_credential_auth` | No | No | No | Yes | No | No | No |
| `pid_namespace` | Yes | No | Yes | Yes | Yes | Blocked | No |
| `pid_reconciliation` | No | No | No | Yes | No | No | No |
| `port_forwarding` | No | No | No | Yes | No | Blocked | No |
| `privileged_mode` | No | No | No | Yes | No | No | No |
| `prune_rmi` | No | No | No | Yes | No | No | No |
| `ps` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `pull` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `push` | Yes | Yes | No | Yes | No | No | No |
| `request_frame_limits` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `restart` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `rm` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `run` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `setuid_stripping` | Yes | Yes | Yes | Yes | Yes | Blocked | Yes |
| `state_persistence` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `stop` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `structured_tracing` | Yes | Yes | Yes | Yes | Yes | Blocked | No |
| `tar_path_validation` | Yes | Yes | Yes | Yes | Yes | Blocked | Yes |
| `uts_namespace` | Yes | No | Yes | Yes | Yes | Blocked | No |
<!-- END GENERATED: adapter-capabilities -->

## Production Prerequisites

Per adapter: the host platform required to run it, and the capabilities
declared unsupported (`No` in the matrix above) — i.e. the concrete use
cases an operator cannot rely on in production with that adapter. Derived
from `xtask/context.toml`, the same manifest reconciled against the live
adapter registry.

<!-- BEGIN GENERATED: production-prerequisites -->
| Adapter | Platforms (prerequisite) | Unsupported capabilities |
| --- | --- | --- |
| `colima` | `linux`, `macos` | `bind_mounts`, `bridge_network`, `dns`, `events`, `pause_resume`, `peer_credential_auth`, `pid_reconciliation`, `port_forwarding`, `privileged_mode`, `prune_rmi` |
| `gke` | `linux` | `bind_mounts`, `bridge_network`, `build`, `cgroups_v2`, `commit`, `dns`, `exec`, `ipc_namespace`, `logs`, `mount_namespace`, `network_namespace`, `pause_resume`, `peer_credential_auth`, `pid_namespace`, `pid_reconciliation`, `port_forwarding`, `privileged_mode`, `prune_rmi`, `uts_namespace` |
| `krun` | `linux`, `macos` | `bind_mounts`, `bridge_network`, `build`, `cgroups_v2`, `commit`, `dns`, `events`, `exec`, `logs`, `overlay_filesystem`, `pause_resume`, `peer_credential_auth`, `pid_reconciliation`, `port_forwarding`, `privileged_mode`, `prune_rmi`, `push` |
| `native` | `linux` | -- |
| `smolvm` | `linux`, `macos` | `bind_mounts`, `bridge_network`, `commit`, `dns`, `events`, `exec`, `logs`, `overlay_filesystem`, `pause_resume`, `peer_credential_auth`, `pid_reconciliation`, `port_forwarding`, `privileged_mode`, `prune_rmi`, `push` |
| `vz` | `macos` | `bind_mounts`, `bridge_network`, `build`, `commit`, `events`, `exec`, `logs`, `pause_resume`, `peer_credential_auth`, `pid_reconciliation`, `privileged_mode`, `prune_rmi`, `push` |
| `winbox` | `windows` | `admission_policy_gate`, `bind_mounts`, `bridge_network`, `build`, `cgroups_v2`, `commit`, `dns`, `docker_hub_v2`, `environment_redaction`, `events`, `exec`, `execution_manifest`, `ghcr_io`, `ipc_namespace`, `layer_digest_verification`, `logs`, `manifest_get_verify`, `mount_namespace`, `network_namespace`, `otlp_export`, `overlay_filesystem`, `parallel_layer_pull`, `pause_resume`, `peer_credential_auth`, `pid_namespace`, `pid_reconciliation`, `port_forwarding`, `privileged_mode`, `prune_rmi`, `ps`, `pull`, `push`, `request_frame_limits`, `restart`, `rm`, `run`, `state_persistence`, `stop`, `structured_tracing`, `uts_namespace` |
<!-- END GENERATED: production-prerequisites -->

---

## Source References for Capability Matrix

Key implementation sites backing the "Yes" entries above:

| Feature area | Source |
| --- | --- |
| Container lifecycle (run/stop/rm/ps/restart) | `crates/minibox/src/daemon/handler/lifecycle.rs`, `handler/run.rs`, `handler/stop.rs` |
| pause/resume (native, cgroup.freeze) | `crates/minibox/src/adapters/limiter.rs:CgroupV2Limiter` |
| exec | `crates/minibox/src/daemon/handler/exec.rs`, `crates/minibox-domain/src/exec.rs:ExecRuntime` |
| logs | `crates/minibox/src/daemon/handler/logs.rs` |
| events | `crates/minibox-domain/src/events.rs:EventSink`/`EventSource`; broker adapter in `minibox-core` |
| Image pull (Docker Hub v2 + parallel layers) | `crates/minibox-core/src/image/registry.rs:pull_image` |
| Image pull (ghcr.io) | `crates/minibox/src/adapters/ghcr.rs` |
| prune/rmi | `crates/minibox-core/src/image/gc.rs:ImageGarbageCollector` |
| push | `crates/minibox-domain/src/image.rs:ImagePusher` |
| commit | `crates/minibox-domain/src/image.rs:ContainerCommitter` |
| build | `crates/minibox-domain/src/image.rs:ImageBuilder`; native/Colima wiring through `MiniboxImageBuilder` |
| PID/Mount/Net/UTS/IPC namespaces (native) | `crates/minibox/src/container/namespace.rs` |
| cgroups v2 | `crates/minibox/src/adapters/limiter.rs:CgroupV2Limiter` |
| Overlay FS | `crates/minibox/src/adapters/filesystem.rs:OverlayFilesystem` |
| Bridge networking | `crates/minibox/src/adapters/network/bridge.rs:BridgeNetwork` |
| Bind mounts / privileged mode | `crates/minibox/src/daemon/handler/run.rs` |
| SO_PEERCRED auth | `crates/minibox/src/daemon/server.rs:is_authorized` |
| Tar path validation | `crates/minibox-core/src/image/layer.rs:validate_tar_entry_path` |
| Setuid stripping | `crates/minibox-core/src/image/layer.rs` (mode & 0o777) |
| Device node rejection | `crates/minibox-core/src/image/layer.rs` (Block/Char check) |
| Layer digest verify | `crates/minibox-core/src/image/registry.rs` |
| Request frame limits | `crates/minibox/src/daemon/server.rs:MAX_REQUEST_SIZE` |
| Execution manifest + verify | `crates/minibox-domain/src/execution_manifest.rs` |
| Admission policy gate | `crates/minibox-domain/src/execution_policy.rs` |
| State persistence + PID reconciliation | `crates/minibox/src/daemon/state.rs:DaemonState` |
| Structured tracing | `crates/miniboxd/src/main.rs` (tracing subscriber init) |
| OTLP export | `crates/miniboxd/src/main.rs` (otel feature gate) |

---

## Control Surfaces

- `mbx` is the primary CLI and connects directly to the daemon Unix socket. Its
  `conformance_cli.rs` suite resolves the built binary with
  `assert_cmd::cargo::cargo_bin_cmd!("mbx")`, so the CLI surface checks run in the normal
  nextest flow without the legacy `Command::cargo_bin()` recompilation trap.
- `minibox-crux-plugin` exposes a JSON-RPC stdio bridge for Crux workflows.
- `minibox-mcp` exposes an MCP stdio server for agent workflows. Its first tool set wraps existing daemon protocol requests for doctor, ps, images, logs, manifest, pull, run, stop, and rm; mutating or higher-risk run options are gated by MCP-specific policy environment variables.
- `minibox-cli` optionally exposes `mbx tui` with `cargo build -p minibox-cli --features tui`;
  the read-only dashboard implementation lives in `minibox-tui`.
- `mbx upgrade` is adapter-independent: it contacts the GitHub Releases API and orders the
  local binary against the release tag with semver precedence. Downgrades, release-to-rc
  regressions, and `+build` metadata differences do not trigger a reinstall, and
  `--dry-run` reports the decision without downloading.

---

## Legend

- **Yes** -- implemented and tested
- **No** -- not implemented for this adapter
- **Limited** -- partially working, known gaps
- **WIP** -- actively being developed
- **Copy** -- uses copy-based filesystem instead of overlay
- **VM** -- isolation provided by the underlying VM, not
  minibox namespaces

---

## Notes

- **`gke` adapter** uses proot for filesystem isolation
  (see `crates/minibox/src/adapters/gke.rs:ProotRuntime`) and a
  no-op resource limiter (`crates/minibox/src/adapters/gke.rs:NoopLimiter`).
  Designed for running inside unprivileged GKE pods where namespaces and
  cgroups are unavailable.
- **`colima` adapter** delegates to `nerdctl`/`limactl` inside a
  Lima VM
  (see `crates/minibox/src/adapters/colima.rs:ColimaRuntime`).
  Exec and logs are limited because they go through Lima's SSH
  tunnel. Push, commit, and build are wired via
  `ColimaImagePusher`, `ColimaContainerCommitter`, and
  `MiniboxImageBuilder`.
- **`smolvm` adapter** is the **default on Unix** when
  `MINIBOX_ADAPTER` is unset and the `smolvm` binary is present on
  PATH (see `crates/minibox-core/src/adapter_registry.rs`). Falls back
  to `native` on Linux or `krun` on macOS when the binary is
  absent. Not available on Windows (`cfg!(unix)`). Lightweight Linux
  VMs with subsecond boot
  (see `crates/minibox/src/adapters/smolvm.rs:SmolVmRuntime`).
- **`krun` adapter** uses libkrun to run containers in
  lightweight VMs
  (see `crates/macbox/src/krun/runtime.rs:KrunRuntime`).
  All four adapter ports (runtime, registry, filesystem, limiter)
  are wired into the daemon
  (see `crates/miniboxd/src/main.rs:build_krun_handler_dependencies`)
  and pass 29 krun-specific conformance tests. Acts as the fallback when
  `smolvm` is unavailable.
- **`vz` adapter** uses Apple's Virtualization.framework directly
  (see `crates/macbox/src/vz/`), communicating with the in-VM
  `minibox-agent` over vsock
  (`crates/macbox/src/vz/vsock.rs`, `proxy.rs`). Opt-in only via
  `MINIBOX_ADAPTER=vz` and the `vz` Cargo feature — not wired into
  `AdapterSuite`'s `build_handler_deps` dispatch like the other
  adapters, because `VZVirtualMachine` construction and its
  completion-handler callbacks must run on the GCD main queue, which
  requires bypassing `#[tokio::main]` entirely
  (see `vz_main()`/`start_vz()` in `crates/miniboxd/src/main.rs` and
  `crates/macbox/src/lib.rs`). `VZLinuxBootLoader` fails deterministically
  on macOS 26.x (`VZErrorDomain code=1`); the adapter now boots through
  `VZEFIBootLoader` from a pinned FAT32 ESP built by `cargo xtask
  build-vm-image` (GRUB + the Alpine `virt` kernel/initramfs, with the
  kernel command line rendered from `minibox_core::vm_boot::kernel_cmdline`)
  and launching the config requires the daemon to carry the
  `com.apple.security.virtualization` entitlement (`just sign-vz`, checked by
  `cargo xtask doctor`). The guest boots to a virtiofs-mounted root on macOS 26.x via the
  EFI path; guest networking (virtio-net, DHCP with retries) is diagnostic-instrumented but
  not yet verified end-to-end. The isolation suite and `mbx run` over vsock are not yet
  verified end-to-end.
  Removed 2026-05-07 (issue #305); code restored 2026-08-15. See
  `docs/designs/2026-10-22-vz-efi-boot-design.md` for the boot mechanism and
  evidence. `exec`/`logs`/`push`/`commit`/`build` are unimplemented, same gaps
  as `krun`.
- **`docker_desktop` adapter**
  (`DockerDesktopRuntime`/`Filesystem`/`Limiter`) exists in
  `crates/minibox/src/adapters/docker_desktop.rs` and is publicly
  exported, but is not registered in `AdapterSuite` or wired into
  the daemon. Not included in the matrix above.
  <!--joe:note::docker_desktop adapter logic lives in crates/minibox/src/adapters/docker_desktop.rs-->
- **`winbox`** returns an error unconditionally. Phase 2 (Named Pipe
  server, HCS/WSL2 wiring) has not started.
- **Execution integrity** is implemented at the daemon handler
  layer, not inside individual adapters
  (see `crates/minibox/src/daemon/handler/run.rs:prepare_run`
  and `crates/minibox/src/daemon/handler/manifest.rs`). All
  adapters that support `run` inherit manifest persist,
  `mbx manifest`, `mbx verify`, and admission-policy gating
  (see `crates/minibox-domain/src/execution_policy.rs:ExecutionPolicy`).
  Environment variable values are stored as SHA-256 digests --
  never plaintext -- in `execution-manifest.json`
  (see `crates/minibox-domain/src/execution_manifest.rs:ExecutionManifest::seal`).
- **Observability env vars** (daemon startup,
  see `crates/miniboxd/src/main.rs`):
    - `MINIBOX_OTLP_ENDPOINT` -- OTLP trace export endpoint
      (`otel` feature required).
    - `MINIBOX_METRICS_ADDR` -- Prometheus metrics bind address
      (e.g. `0.0.0.0:9090`); `metrics` feature required.
