---
title: mbx-ARCHITECTURE
doctype: ARCHITECTURE
project: mbx
status: active
created: 2026-05-06
updated: 2026-12-29
sources:
  - Cargo.toml
  - crates/minibox-domain
  - crates/minibox-macros
  - crates/minibox-core
  - crates/minibox
  - crates/macbox
  - crates/smolbox
  - crates/winbox
  - crates/miniboxd
  - crates/mbx
  - crates/minibox-crux-plugin
  - crates/mcp
  - crates/minibox-testsuite
  - crates/minibox-bench
  - crates/minibox-tui
  - crates/minibox-signpost
  - crates/minibox-decision
  - crates/ail
  - xtask/Cargo.toml
generated: 2026-09-16
---

# Minibox Architecture Reference

> Verified 2026-12-12 against `fbed757d`/`d53dc45a` and the `minibox-decision` equality derive:
> no boundary, dependency-ring, or protocol changes — the `execve` and vsock-listener fixes are
> internal to `minibox`/`miniboxd`.
>
> Re-verified 2026-12-22 against `a1ebf424`: UID/GID range allocation was extracted to the pure
> `minibox-core::uid_range` module and the Linux runtime adapter now derives its pool from
> `/proc/self/uid_map` (#526); no crate, dependency-ring, or protocol change.
>
> Re-checked 2026-12-23 for #521: cgroup isolation tests now skip with a clear harness
> requirement instead of a misleading EBUSY; dependency rings unchanged.
>
> Re-checked 2026-12-22 for #590: the new `minibox-core::atomic_file` module owns
> crash-durable writes; dependency rings unchanged.
>
> Re-checked 2026-12-23 for #590: `atomic_file` now uses std `OpenOptions` and `rename` instead of `tempfile`, so isolated feature builds (`fuzzing`) compile without `test-utils`.
>
> Re-checked 2026-12-29 for #630 review: Daemon state and pipeline trace persistence call `write_atomic` from `spawn_blocking`, keeping blocking file I/O off the async runtime; dependency rings are unchanged.
>
> Re-checked 2026-12-29 for the image round-trip e2e suites: new `minibox` integration tests (`axum` added as a dev-dependency only) plus two adapter fixes, push now uploads the config blob and commit keeps layer mtimes on read-only files. Dependency rings are unchanged.

> Generated 2026-04-27 from automated codebase analysis.
> Updated 2026-05-05: crate count, version, dep graph, default adapter, protocol counts.
> Updated 2026-05-06: GKE adapter ImagePusher wired (OciPushAdapter via oci_push_adapter).
> Updated 2026-05-07: colima wiring note corrected (minibox crate, not macbox);
> vz wiring row corrected (selectable via macbox env-var branch, feature-gated,
> macOS only). Colima push/commit/build are now wired
> via macbox::build_colima_handler_dependencies.
> Updated 2026-05-08: vz adapter removed (code dropped); QEMU vm_image/vm_run xtask commands
> removed.
> Updated 2026-07-25: crate count corrected to 13 crates, plus xtask as the
> workspace dev-tool member (added ail and minibox-bench).
> Updated 2026-07-26: added `minibox-mcp` MCP stdio control surface.
> Updated 2026-08-08: crate count corrected to 15 crates, plus xtask (added
> `minibox-cni` and `minibox-tui`).
> Updated 2026-08-26: extracted the pure `minibox-domain` dependency ring and
> added an enforced domain -> core -> runtime dependency direction.
> Updated 2026-11-06: vz adapter moved to experimental — booted end-to-end via a
> pinned EFI disk image (see `docs/designs/2026-10-22-vz-efi-boot-design.md`).
>
> Re-checked 2026-12-29 for #629: a test-only change in `crates/miniboxd` (an unused `mut` removed from `sandbox_concurrent_runs_isolated`); no runtime, crate, or tier changes.
>
> Re-checked 2026-12-29 for #629: the all-targets build exposed a stale `ContainerSpawnConfig` initializer in the `crates/minibox-bench` `linux_spawn` bench (added `uid_range_mode`), and `crates/minibox` `legacy_glob_matches_at` was collapsed into one boolean expression for clippy; no behavior, crate, or tier changes.
>
> Re-checked 2026-12-29 for #629: `crates/minibox` gained a `serial_test` dev-dependency so the `native_adapter_isolation_tests` target compiles under the all-targets build; test-only, no runtime, crate, or tier changes.
>
> Re-checked 2026-12-29 for #629: the `dind_resource_limits` test in `crates/minibox` was updated to the current async `ImageGarbageCollector::prune` port so it compiles under the all-targets build; test-only, no runtime, crate, or tier changes.
>
> Re-checked 2026-12-29 for #629: `dind_resource_limits` test setup now builds the full `HandlerDependencies` (policy, execution policy, checkpoint, event source, metrics) so it compiles under the all-targets build; test-only, no runtime, crate, or tier changes.
>
> Re-checked 2026-12-29 for #629: `dind_resource_limits` test registry router now has an explicit override type so it compiles under the all-targets build; test-only, no runtime, crate, or tier changes.
>
> Re-checked 2026-12-29 for #629: removed unused `work` and `fake_layer` helpers from the Linux-only `native_adapter_isolation_tests` so it builds warning-free under `-D warnings`; test-only, no runtime, crate, or tier changes.
>
> Re-checked 2026-12-29 for #632: a test-only change in `crates/minibox` (`native_adapter_isolation_tests.rs` now skips when `cgroup.subtree_control` would make a process move fail with EBUSY); no runtime, crate, or tier changes.

> Re-checked 2026-12-31 for #635: test-only additions in `crates/minibox` (mem registry conformance suite, push config-blob regression test), plus a private `DurableFs` seam in `crates/minibox-core` `atomic_file` and a `prova` dev-dependency for crash-consistency tests; `write_atomic` behavior and signature unchanged, no runtime, crate, or tier changes.

> Re-checked 2026-12-30 for the minibox-cni fold-in: the `minibox-cni` crate was folded into `minibox-core` (`cni` module) and `minibox` (`adapters::cni`, plus the `minibox-cni-bridge` and `minibox-cni-verify` binaries). The workspace member list shrinks by one; no tier or support changes.

> Re-checked 2026-12-31 for #635: the push config-blob regression test now commits its image under the full registry ref; test-only change in `crates/minibox`, no runtime, crate, or tier changes.

## Workspace Overview

18 workspace members (17 crates + xtask), Rust 2024 edition, workspace version 0.34.1.

<!-- fact:crate_count=17 -->
<!-- fact:workspace_version=0.34.1 -->

```text
minibox-domain          (lib) — pure values, policies, lifecycle events, and ports
    ^
minibox-core            (lib) — protocol, clients, OCI/image services, shared adapters
    ^
minibox                 (lib, ~21.5k LOC) — Linux adapters, daemon handler/server/state, testing infra
    ^        ^        ^
macbox   smolbox   winbox  (platform libs) — krun/Colima/VZ | VM facades | Windows stub
    ^        ^        ^
miniboxd                (bin+lib, ~1.6k LOC) — daemon entry point, adapter DI composition root

minibox-cli             (package, ~3.2k LOC) — `mbx` binary; optional TUI feature
minibox-crux-plugin     (bin) — crux plugin host; exposes minibox ops over JSON-RPC stdio
minibox-mcp             (lib+bin) — MCP stdio server; exposes safe agent tools over the daemon protocol
minibox-testsuite       (lib+2 bins, internal) — conformance harness plus report runners
minibox-bench           (bench crate, ~1.2k LOC) — Criterion benchmarks over minibox/minibox-core
minibox-tui             (lib) — read-only TUI dashboard (ratatui + crossterm), used by `mbx tui`
minibox-signpost        (lib) — macOS `os_signpost` intervals for `cargo xtask profile native`
minibox-decision        (lib, experimental) — typed-question `DecisionModel` + `SystemOneClient`; not wired into runtime
ail                     (bin, stub) — placeholder crate, no dependencies, minimal implementation
xtask                   (dev tool, ~5k LOC) — CI gates, test runners, bench, VM image build

minibox-macros          (declarative macros, ~300 LOC) — no workspace dependencies of its
                        own; consumed by minibox-core, minibox, and minibox-bench, so it
                        sits beside the ladder rather than above it
```

### Cross-Crate Dependency Graph

| Crate               | Depends on (workspace)                                        |
| ------------------- | ------------------------------------------------------------- |
| minibox-macros      | --                                                            |
| minibox-domain      | --                                                            |
| minibox-core        | minibox-domain, minibox-macros                                |
| minibox             | minibox-core, minibox-macros, minibox-signpost                |
| macbox              | minibox, minibox-core, minibox-signpost                       |
| smolbox             | minibox, macbox                                               |
| winbox              | minibox, minibox-core                                         |
| miniboxd            | minibox, minibox-core, macbox/smolbox (unix), winbox (windows) |
| mbx                 | minibox-core; optional minibox-tui (feature `tui`)             |
| minibox-crux-plugin | minibox-core                                                  |
| minibox-mcp         | minibox-core                                                  |
| minibox-testsuite   | minibox, minibox-core                                         |
| minibox-bench       | minibox, minibox-core (minibox-macros as a dev-dependency)     |
| minibox-tui         | minibox-core                                                  |
| minibox-signpost    | --                                                             |
| minibox-decision    | --                                                             |
| ail                 | --                                                             |
| xtask               | (standalone)                                                  |

**What the architecture gate actually enforces.** `cargo xtask architecture`
assigns a ring to only three crates — `minibox-domain` = 0, `minibox-core` = 1,
`minibox` = 2 — and rejects any of those three depending outward on a
higher-numbered ring (`xtask/src/architecture.rs:72`). Every other crate,
including `macbox`, `winbox`, `smolbox`, and `miniboxd`, has no ring and is
therefore skipped by the ring check. The tiering shown above is a convention the
inner three honor, not a rule the gate enforces across the whole workspace.

Version comparison is likewise centralized: the `semver` crate is a workspace
dependency, and `mbx upgrade`, `xtask` bump/changelog, and CNI spec-version
validation all parse through it. No crate hand-rolls `MAJOR.MINOR.PATCH` splitting
or string-equality version checks.

---

## Domain Traits (Hexagonal Ports)

Most are defined under `crates/minibox-domain/src/`; `NetworkProvider` is in
`crates/minibox-domain/src/networking.rs`. The `minibox` crate re-exports the
domain facade from `crates/minibox/src/lib.rs`; `minibox-core::domain::*`
remains a compatibility path to the same type identities.

### Primary Ports (wired in HandlerDependencies)

| Trait                | Methods                                               | Used by                                 |
| -------------------- | ----------------------------------------------------- | --------------------------------------- |
| `ImageRegistry`      | `has_image`, `pull_image`, `get_image_layers`         | All adapter suites                      |
| `RegistryRouter`     | `route` (hostname -> registry)                        | All suites via `HostnameRegistryRouter` |
| `ImageLoader`        | `load_image` (local tarball)                          | native, gke, colima, smolvm             |
| `FilesystemProvider` | supertrait: `RootfsSetup + ChildInit`                 | All suites                              |
| `ResourceLimiter`    | `create`, `add_process`, `cleanup`                    | All suites (noop on gke/smolvm)         |
| `ContainerRuntime`   | `capabilities`, `spawn_process`, `wait_for_exit`      | All suites                              |
| `NetworkProvider`    | `setup`, `attach`, `cleanup`, `stats`                 | native (bridge/host/noop), others noop  |
| `MetricsRecorder`    | `increment_counter`, `record_histogram`, `set_gauge`  | native, gke, smolvm, krun               |
| `ExecRuntime`        | `run_in_container`                                    | native only                             |
| `ImagePusher`        | `push_image`                                          | native, gke, colima                     |
| `ContainerCommitter` | `commit`                                              | native, colima                          |
| `ImageBuilder`       | `build_image`                                         | native, colima, smolvm                  |
| `VmCheckpoint`       | `save_snapshot`, `restore_snapshot`, `list_snapshots` | noop everywhere                         |
| `PtyAllocator`       | `allocate`                                            | internal exec path                      |

### Extension Ports (defined, not in HandlerDependencies)

Defined in `crates/minibox-domain/src/extensions.rs`.

| Trait          | Status                      |
| -------------- | --------------------------- |
| `TtyProvider`  | Defined, not wired          |
| `ExecProvider` | Superseded by `ExecRuntime` |
| `LogProvider`  | Defined, not wired          |
| `StateStore`   | Defined, not wired          |

---

## Adapter Suite Coverage Matrix

| Trait              | native | gke  | colima | smolvm | krun |  vf  | hcs  | wsl2 | docker |
| ------------------ | :----: | :--: | :----: | :----: | :--: | :--: | :--: | :--: | :----: |
| ImageRegistry      |   Y    |  Y   |   Y    |   Y    |  Y   | stub | stub |  --  |   --   |
| RegistryRouter     |   Y    |  Y   |   Y    |   Y    |  Y   |  --  |  --  |  --  |   --   |
| ImageLoader        |   Y    |  Y   |   Y    |   Y    | noop |  --  |  --  |  --  |   --   |
| FilesystemProvider |   Y    |  Y   |   Y    |   Y    |  Y   | stub | stub | stub |  stub  |
| ResourceLimiter    |   Y    | noop |   Y    |   Y    |  Y   | stub | stub | stub |  stub  |
| ContainerRuntime   |   Y    |  Y   |   Y    |   Y    |  Y   | stub | stub | stub |  stub  |
| NetworkProvider    |   Y    | noop |  noop  |  noop  | noop |  --  |  --  |  --  |   --   |
| MetricsRecorder    |   Y    |  Y   |  noop  |   Y    |  Y   |  --  |  --  |  --  |   --   |
| ExecRuntime        |   Y    |  --  |   --   |   --   |  --  |  --  |  --  |  --  |   --   |
| ImagePusher        |   Y    |  Y   |   Y    |   --   |  --  |  --  |  --  |  --  |   --   |
| ContainerCommitter |   Y    |  --  |   Y    |   --   |  --  |  --  |  --  |  --  |   --   |
| ImageBuilder       |   Y    |  --  |   Y    |   Y    |  --  |  --  |  --  |  --  |   --   |
| VmCheckpoint       |  noop  | noop |  noop  |  noop  | noop |  --  |  --  |  --  |   --   |

VZ is a separate, feature-gated startup path rather than a normal dependency builder. It was
restored after its 2026-05 removal but remains nonfunctional because Linux VM boot currently fails.

Key: **Y** = real impl wired, **noop** = no-op wired, **stub** = returns Err (library only),
**--** = not implemented

Krun receives the shared metrics recorder through the composition root, matching the other
wired suites.

### Wiring Status

All `build_*_handler_dependencies` functions live in
`crates/miniboxd/src/main.rs`. Adapter selection logic is in
`crates/minibox-core/src/adapter_registry.rs:adapter_from_env`.

| Suite                         | Wired in miniboxd                   | `MINIBOX_ADAPTER` value | Platform     |
| ----------------------------- | ----------------------------------- | ----------------------- | ------------ |
| native                        | `build_native_handler_dependencies` | `native`                | Linux only   |
| gke                           | `build_gke_handler_dependencies`    | `gke`                   | Linux only   |
| colima                        | `build_colima_handler_dependencies` | `colima`                | Unix         |
| smolvm                        | `build_smolvm_handler_dependencies` | `smolvm` (default)      | Unix         |
| krun                          | `build_krun_handler_dependencies`   | `krun` (fallback)       | Unix         |
| vz                            | separate `vz_main` path (`crates/miniboxd/src/main.rs`); `start_vz` is `crates/macbox/src/lib.rs` | `vz` (feature-gated)    | macOS only   |
| vf, hcs, wsl2, docker_desktop | **not wired**                       | --                      | library only |

---

## HandlerDependencies Structure

(see `crates/minibox/src/daemon/handler/mod.rs:HandlerDependencies`)

```text
HandlerDependencies
+-- ImageDeps
|   +-- registry_router: DynRegistryRouter
|   +-- image_loader: DynImageLoader
|   +-- image_gc: Arc<dyn ImageGarbageCollector>
|   +-- image_store: Arc<ImageStore>
+-- LifecycleDeps
|   +-- filesystem: DynFilesystemProvider
|   +-- resource_limiter: DynResourceLimiter
|   +-- runtime: DynContainerRuntime
|   +-- network_provider: DynNetworkProvider
|   +-- containers_base: PathBuf
|   +-- run_containers_base: PathBuf
+-- ExecDeps
|   +-- exec_runtime: Option<DynExecRuntime>
|   +-- pty_sessions: SharedPtyRegistry
+-- BuildDeps
|   +-- image_pusher: Option<DynImagePusher>
|   +-- commit_adapter: Option<DynContainerCommitter>
|   +-- image_builder: Option<DynImageBuilder>
+-- EventDeps (`events` field)
|   +-- event_sink: Arc<dyn EventSink>
|   +-- event_source: Arc<dyn EventSource>
|   +-- metrics: DynMetricsRecorder
+-- policy: ContainerPolicy
+-- execution_policy: Option<ExecutionPolicy>
+-- checkpoint: DynVmCheckpoint
```

---

## Protocol (JSON-over-newline on Unix socket)

32 request variants, 32 response variants. Canonical source:
`crates/minibox-core/src/protocol.rs`.

### DaemonRequest Variants

Run, Stop, PauseContainer, ResumeContainer, Remove, List, Pull, LoadImage,
Exec, SendInput, ResizePty, Push, Commit, Build, SubscribeEvents, Prune,
ListImages, SearchImages, RemoveImage, ContainerLogs, RunPipeline, SaveSnapshot,
RestoreSnapshot, ListSnapshots, Update, GetManifest, VerifyManifest,
ListPipelines, ShowPipeline, GetCapabilities, RunWorkflow,
GetIsolationCapabilities

### DaemonResponse Variants

Mirrors `DaemonResponse::is_terminal()` in `protocol.rs`; keep this list in sync
when variants are added.

**Terminal** (end a request): Success, Error, ContainerStopped, ContainerList,
ContainerPaused, ContainerResumed, ImageLoaded, ImageList, SearchResults,
BuildComplete, Pruned, PipelineComplete, PipelineList, PipelineDetail,
SnapshotSaved, SnapshotRestored, SnapshotList, Manifest, VerifyResult,
WorkflowComplete, CapabilityMatrix, IsolationCapabilities, IsolationDenied

**Non-terminal** (streaming): ContainerCreated, ContainerOutput, ExecStarted,
PushProgress, BuildOutput, Event, LogLine, UpdateProgress, WorkflowStepComplete

`ContainerCreated` is deliberately non-terminal: an ephemeral run sends it, then
`ContainerOutput` chunks, then a terminal `ContainerStopped`.

Protocol evolution is guarded from three sides: protocol-shape tests in
`crates/minibox-core/tests/protocol_evolution.rs`, the canonical
`DaemonResponse::is_terminal()` classification in `protocol.rs`, and the
`protocol-variants` xtask check for variants with no handler site. A new variant
must be added to all three before `cargo xtask verify` can pass.

---

## Execution Manifest

(see `crates/minibox-domain/src/execution_manifest.rs`,
persisted in `crates/minibox/src/daemon/handler/run.rs:prepare_run`)

Every container run produces a persisted `execution-manifest.json` at
`{containers_base}/{id}/execution-manifest.json` **before** the process
is spawned. The manifest captures every measured input:

| Field                         | Source                                           |
| ----------------------------- | ------------------------------------------------ |
| `subject.image_ref`           | Image reference as provided                      |
| `subject.image.layer_digests` | Resolved layer paths                             |
| `runtime.command`             | Command and arguments                            |
| `runtime.env[].value_digest`  | SHA-256 of each env value (never plaintext)      |
| `runtime.mounts`              | Bind mount host/container paths + read-only flag |
| `runtime.resource_limits`     | Memory limit, CPU weight                         |
| `runtime.network_mode`        | Network isolation mode                           |
| `runtime.privileged`          | Privileged mode flag                             |

### Workload Digest

A deterministic `sha256` digest computed from a stable JSON projection
that excludes volatile fields (`created_at`, `manifest_path`,
`workload_digest` itself). Equal semantic inputs always produce equal
digests. Canonical implementation: `ExecutionManifest::seal()` in
`crates/minibox-domain/src/execution_manifest.rs`.

### Execution Policy

`ExecutionPolicy` evaluates a manifest against a rule set:
allowed/denied image patterns, network mode restrictions, privileged
gate, memory limit cap, mount path prefix allowlist. Loaded from JSON.
Canonical implementation:
`crates/minibox-domain/src/execution_policy.rs`.

### CLI

- `mbx manifest <id>` — print the execution manifest as JSON.
- `mbx verify <id> --policy <file>` — evaluate policy, exit 0 (allow)
  or 1 (deny).

### Future: Attestation

The manifest format is designed for future integration with Sigstore
cosign or in-toto attestation frameworks. The sealed workload digest
serves as the attestation subject.

---

## Mock System

The canonical cross-platform mocks live in `minibox-core`; `minibox::testing::mocks` re-exports
those shared doubles and adds handler-oriented helpers where needed:

| Location                        | Style                        | Unique mocks                                                                       |
| ------------------------------- | ---------------------------- | ---------------------------------------------------------------------------------- |
| `minibox-core/src/adapters/mocks.rs` | canonical cross-platform doubles | Registry, filesystem, limiter, runtime, network, image build/push/commit |
| `minibox/src/testing/mocks/` | compatibility re-exports | Handler test import surface |

---

## Container Lifecycle Flow

1. CLI sends `Run` request via Unix socket
   (see `crates/minibox-core/src/protocol.rs:DaemonRequest::Run`)
2. Daemon checks image cache, pulls from Docker Hub if missing
   (see `crates/minibox/src/daemon/handler/image.rs`)
3. Creates overlay mount (lowerdir=layers, upperdir=container_rw)
   (see `crates/minibox/src/adapters/filesystem.rs:OverlayFilesystem`)
4. `spawn_blocking` -> fork child with
   `clone(CLONE_NEWPID|NS|UTS|IPC|NET)`
   (see `crates/minibox/src/container/namespace.rs`)
5. Child: create cgroup, write PID, set limits, mount proc/sys/tmpfs,
   `pivot_root`, close extra FDs, `execve` user command
   (see `crates/minibox/src/container/process.rs:child_init`,
   `crates/minibox/src/container/filesystem.rs`)
6. Parent: track PID, spawn reaper task
7. On exit: reaper updates state to Stopped

## State Persistence

`DaemonState`
(see `crates/minibox/src/daemon/state.rs:DaemonState`) persists
container records to disk (atomic rename) on every add/remove.
Records survive daemon restart; running processes do not reattach.
State machine: Created -> Running -> Paused -> Stopped
(+ Failed, Orphaned).
See `docs/core/STATE_MODEL.mbx.md` for full detail.

---

## Reference Documents

| Document                                                          | Purpose                                       |
| ----------------------------------------------------------------- | --------------------------------------------- |
| [`FEATURE_MATRIX.mbx.md`](FEATURE_MATRIX.mbx.md)             | Per-adapter capability matrix (authoritative) |
| [`GOTCHAS.mbx.md`](GOTCHAS.mbx.md)                           | Non-obvious Rust/container/protocol pitfalls  |
| [`TEST_INFRASTRUCTURE.mbx.md`](TEST_INFRASTRUCTURE.mbx.md)   | Test categories, CI coverage, xtask commands  |
| [`STATE_MODEL.mbx.md`](STATE_MODEL.mbx.md)                   | Daemon persistence model and state machine    |
| [`SECURITY_INVARIANTS.mbx.md`](SECURITY_INVARIANTS.mbx.md)   | Security rules to preserve across changes     |
