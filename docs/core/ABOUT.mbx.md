---
title: mbx-ABOUT
doctype: ABOUT
project: mbx
status: active
created: 2026-03-15
updated: 2026-12-29
sources:
  - Cargo.toml
  - crates/minibox-domain
  - crates/minibox-core
  - crates/minibox
  - crates/miniboxd
  - crates/mbx
  - crates/macbox
  - crates/smolbox
  - crates/winbox
  - crates/minibox-crux-plugin
  - crates/mcp
  - crates/minibox-testsuite
  - crates/minibox-bench
  - crates/minibox-tui
  - crates/ail
  - crates/minibox-decision
  - xtask/Cargo.toml
generated: 2026-09-16
---

# About minibox

> Verified 2026-12-12 against `fbed757d`/`d53dc45a` and the `minibox-decision` equality derive:
> the overview below is unchanged — recent fixes are internal (`execve` error path, vsock
> listener docs) with no user-facing behavior change.
>
> Re-verified 2026-12-22 against `a1ebf424`: recent work (commit-path volume masking,
> post-spawn run cleanup, UID-range derivation from the enclosing user namespace) is
> internal; the overview and platform table are unchanged.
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
> Re-checked 2026-12-23 for #521: cgroup isolation tests now skip with a clear harness
> requirement instead of a misleading EBUSY; overview and platform table unchanged.
>
> Re-checked 2026-12-29 for #632: a test-only change in `crates/minibox` (`native_adapter_isolation_tests.rs` now skips when `cgroup.subtree_control` would make a process move fail with EBUSY); no runtime, crate, or tier changes.
>
> Re-checked 2026-12-22 for #590: state, trace, and lease writes now use the durable
> `minibox-core::atomic_file` helper; no user-facing change.
>
> Re-checked 2026-12-23 for #590: `atomic_file` now uses std `OpenOptions` and `rename` instead of `tempfile`, so isolated feature builds (`fuzzing`) compile without `test-utils`.
>
> Re-checked 2026-12-29 for #630 review: Daemon state and trace writes no longer block async workers (`spawn_blocking`); no user-facing change.
>
> Re-checked 2026-12-29 for the image round-trip e2e suites: new `minibox` integration tests (`axum` added as a dev-dependency only) plus two adapter fixes, push now uploads the config blob and commit keeps layer mtimes on read-only files. Pushes now complete against registries that validate the manifest's config blob; no other user-facing change.

> Re-checked 2026-12-31 for #635: test-only additions in `crates/minibox` (mem registry conformance suite, push config-blob regression test), plus a private `DurableFs` seam in `crates/minibox-core` `atomic_file` and a `prova` dev-dependency for crash-consistency tests; `write_atomic` behavior and signature unchanged, no runtime, crate, or tier changes.

> Re-checked 2026-12-30 for the minibox-cni fold-in: CNI code moved into `minibox-core` and `minibox` (`adapters::cni`); no runtime, crate-tier, or support changes.

> Re-checked 2026-12-31 for #635: the push config-blob regression test now commits its image under the full registry ref; test-only change in `crates/minibox`, no runtime, crate, or tier changes.

A container runtime written in Rust. Daemon/CLI split, OCI image pulling, Linux namespace
isolation, cgroups v2 resource limits, and overlay filesystem support. Hexagonal architecture
keeps adapter suites swappable at startup with no recompile.

**Status:** Active development — `v0.34.1`. Linux runs natively and is production-ready; macOS feels like native but requires `smolvm`
(VM-backed). See the [Platform Support](#platform-support) table.

---

## Why

Most container runtimes are large, opaque, and hard to embed or extend. Minibox is an
intentionally small Rust implementation where every layer — protocol, domain traits, adapters,
daemon — is readable and swappable. It exists as both a working runtime and a reference for
how I structure systems software in Rust: hexagonal architecture, async/sync boundaries,
structured tracing, property testing.

---

## What Works Today

### Linux (production)

- Container lifecycle — pull, run, stop, rm, ps, pause/resume
- OCI image pull — Docker Hub v2 + ghcr.io, anonymous auth, parallel layers
- Image management — `prune` / `rmi` with lease-based GC
- Bind mounts and privileged mode — `-v`/`--mount`, `--privileged`
- Log capture — `mbx logs <id>` for stored stdout/stderr
- Container events — `mbx events` streams lifecycle events
- CLI self-update — `mbx upgrade` orders versions with semver precedence, so it refuses
  downgrades and pre-release regressions and ignores `+build` metadata

### Experimental-ish

- **Container exec** — `setns`-based exec with PTY support (`-it`); Linux (`native`) only
- **Bridge networking** — veth pairs, DNS configuration, and port-forwarding DNAT (`MINIBOX_NETWORK_MODE=bridge`); Linux only
- **macOS adapters** — run/stop/ps via smolvm or krun (VM-backed); exec/logs not supported;
  Colima available as an alternative via Lima VM; feature-gated VZ is restored but currently
  blocked by a boot failure

---

## Quick Start

Requires Linux, root, kernel 5.0+, cgroups v2, overlay FS.

```bash
# Build
cargo build --release

# Start daemon
sudo ./target/release/miniboxd

# Pull and run
sudo ./target/release/mbx pull alpine
sudo ./target/release/mbx run alpine -- /bin/echo "hello from minibox"

# Manage containers
sudo ./target/release/mbx ps
sudo ./target/release/mbx logs <id>
sudo ./target/release/mbx stop <id>
sudo ./target/release/mbx rm <id>

# Check compiled adapter info (no daemon needed)
./target/release/mbx doctor
```

---

## Platform Support

| Platform              | Status         | Adapter         | Notes                                      |
| --------------------- | -------------- | --------------- | ------------------------------------------ |
| Linux x86_64          | **Production** | `native`        | Full namespace/cgroup v2/overlay           |
| Linux aarch64         | **Production** | `native`        | Same as x86_64                             |
| Linux (GKE)           | **Production** | `gke`           | Unprivileged pods via proot + copy-FS      |
| macOS (Apple Silicon) | Experimental   | `smolvm`/`krun` | exec/logs limited; VZ opt-in but blocked   |
| macOS (Intel)         | Experimental   | `colima`        | exec/logs limited                          |
| Windows               | Planned        | `winbox` stub   | Returns error unconditionally              |

---

## Architecture

17 crates plus `xtask` (18 workspace members), Rust 2024 edition:

```text
minibox-macros          declarative macros (as_any!, adapt!)
    ^
minibox-domain          pure domain values, policies, events, and ports
    ^
minibox-core            protocol, client transport, OCI/image services, compatibility re-exports
    ^
minibox                 Linux adapters, daemon handler/server/state, test infra
    ^        ^        ^
macbox   smolbox   winbox  macOS krun/Colima/VZ | VM facades | Windows stub
    ^        ^        ^
miniboxd                daemon entry point, adapter dependency injection

minibox-cli             package containing the `mbx` CLI binary
minibox-crux-plugin     crux agent bridge over JSON-RPC stdio
minibox-mcp             MCP stdio server for agent-controlled minibox tools
minibox-testsuite       conformance test harness for adapter trait contracts
minibox-bench           benchmark crate
minibox-tui             read-only terminal dashboard, used by feature-gated `mbx tui`
minibox-signpost        macOS os_signpost intervals for `cargo xtask profile native`
minibox-decision        typed-question decision models; standalone, not wired into runtime
ail                     placeholder crate
xtask                   CI gates, test runners, bench, VM image build
```

**Hexagonal ports.** Domain traits (`ImageRegistry`, `FilesystemProvider`, `ResourceLimiter`,
`ContainerRuntime`, `NetworkProvider`, …) live under `crates/minibox-domain/src/`. Adapters implement them.
Tests use mock adapters — no real HTTP or filesystem required.

**Async/sync boundary.** Tokio handles socket I/O. Container operations (fork/clone/exec) run
in `spawn_blocking` to avoid blocking the runtime.

**Protocol.** JSON-over-newline on a Unix socket. 32 request variants, 32 response variants.
Canonical source: `crates/minibox-core/src/protocol.rs`.

Full architecture reference: [`ARCHITECTURE`](ARCHITECTURE.mbx.md).

---

## Security Model

| Area           | Protection                                                          |
| -------------- | ------------------------------------------------------------------- |
| Socket auth    | Native adapter: `SO_PEERCRED` UID 0 only; socket mode `0600`        |
| Path traversal | `canonicalize()` + `..` rejection in overlay FS and tar extraction  |
| Tar extraction | Rejects `..`, absolute symlinks, device nodes; strips setuid/setgid |
| DoS limits     | 1 MB request, 10 MB manifest, 10 GiB/layer, 50 GiB total image      |
| Mount flags    | `MS_NOSUID`, `MS_NODEV`, `MS_NOEXEC` on proc/sys/tmpfs              |
| PID limit      | 1024 per container (default)                                        |

**Not yet implemented:** default capability dropping, general-purpose seccomp profiles, user
namespace remapping, and rootless support. A narrow seccomp filter does prevent widening mounts
with `mount(MS_REMOUNT)` after container initialization.

---

## Configuration

Configuration is layered from defaults, then project TOML, system TOML, user TOML,
and finally environment-variable overrides.

**Config files** (later overrides earlier):

1. `minibox.toml` (project — discovered by walking up from the working
   directory; lowest precedence, opt-in, gitignored)
2. `/etc/minibox/config.toml` (system)
3. `~/.config/minibox/config.toml` (user)

The project layer lets a checkout carry its own dev settings without mutating host
config. Being the weakest layer, a checked-in file can never weaken a system-level
lockdown, and env vars can always override it back to deny.

```toml
adapter = "smolvm"
log_level = "info"

[policy]
allow_privileged = false
allow_bind_mounts = false
```

`max_image_size_mb` is parsed from TOML but is not yet wired into runtime policy enforcement.
`log_level` is also parsed but tracing currently follows `RUST_LOG`.

**Environment variables** (override config file values):

| Variable                    | Default                                         | Purpose                   |
| --------------------------- | ----------------------------------------------- | ------------------------- |
| `MINIBOX_ADAPTER`           | auto: `smolvm`; Linux `native` / macOS `krun` fallback | Adapter suite selection   |
| `MINIBOX_DATA_DIR`          | Linux root: `/var/lib/minibox`; macOS: Application Support | Image + container storage |
| `MINIBOX_RUN_DIR`           | Linux: `/run/minibox`; macOS: `/tmp/minibox`    | Socket + runtime state    |
| `MINIBOX_CGROUP_ROOT`       | `/sys/fs/cgroup/minibox.slice/miniboxd.service` | Cgroup root               |
| `MINIBOX_ALLOW_BIND_MOUNTS` | `false`                                         | Permit `-v` bind mounts   |
| `MINIBOX_ALLOW_PRIVILEGED`  | `false`                                         | Permit `--privileged`     |
| `RUST_LOG`                  | —                                               | Tracing log level         |

---

## Testing

```bash
cargo xtask test unit        # workspace library tests (any platform)
cargo xtask test property    # property tests
cargo xtask test conformance # OCI adapter conformance matrix
just test-integration        # cgroup tests (Linux + root)
just test-e2e                # protocol end-to-end tests (any platform)
just test-system             # daemon + CLI full-stack tests (Linux + root)
```

The conformance inventory runs 123 backend-agnostic adapter and port contract tests. Unit tests
run on macOS without root. See [`TEST_INFRASTRUCTURE`](TEST_INFRASTRUCTURE.mbx.md).

---

## Developer Workflow

```bash
cargo xtask pre-commit       # conditional fmt/restage + clippy/architecture + docs/date
cargo xtask prepush          # musl-check + release build/tests + conformance
just --list                  # all available recipes
mbx doctor                   # preflight: show compiled adapters and capabilities
```

See [`DEVELOPMENT.md`](../../DEVELOPMENT.md) for the full workflow.

---

## Contributing

Issues and PRs are welcome. A few things to know before contributing:

- Run `cargo xtask pre-commit` before committing and `cargo xtask prepush` before pushing.
- New adapters implement the domain traits under `crates/minibox-domain/src/`.
- Protocol changes start in `crates/minibox-core/src/protocol.rs`; update handlers, CLI paths, and
  snapshot tests together.
- Linux-only code must be gated with `#[cfg(target_os = "linux")]` so macOS `cargo check`
  still passes.
- No `.unwrap()` in production paths — use `.context("description")?`.

---

## Roadmap

| Feature                | Status                                                                 |
| ---------------------- | ---------------------------------------------------------------------- |
| Bridge networking      | Experimental                                                           |
| OCI push/commit/build  | Experimental                                                           |
| macOS VZ.framework     | Restored behind `vz`; boots via EFI path (experimental, not yet fully verified) |
| Seccomp / capabilities | Planned                                                                |
| Rootless support       | Planned                                                                |
| Port forwarding / DNS  | Implemented for native bridge mode                                     |
| Windows (WSL2)         | Planned                                                                |
| MCP control surface    | MCP stdio server implemented                                           |

Full details: [`ROADMAP`](ROADMAP.mbx.md).

---

## License

Licensed under either of [MIT](../../LICENSE-MIT) or
[Apache-2.0](../../LICENSE-APACHE) at your option.

<sup>Previously named `mbx` during early development.</sup>
