# minibox

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

> **Status**: The stabilization freeze was lifted on 2026-08-18. The standing promotion
> gates remain in force; see [CONTRIBUTING.md](CONTRIBUTING.md) and
> [docs/core/STABILITY_CHECKLIST.mbx.md](docs/core/STABILITY_CHECKLIST.mbx.md).

An agent-controllable container runtime written in Rust. Daemon/CLI split, OCI image pulling,
Linux namespace isolation, cgroups v2 resource limits, and overlay filesystem support. Hexagonal
architecture keeps adapter suites swappable at startup with no recompile. A built-in MCP stdio
server exposes policy-gated daemon operations directly to MCP clients so agents can drive container
lifecycle without shelling out to the CLI.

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
- Image management — local `search`, `prune` / `rmi` with lease-based GC
- Bind mounts and privileged mode — `-v`/`--mount`, `--privileged`
- Log capture — `mbx logs <id>` for stored stdout/stderr
- Container events — `mbx events` streams lifecycle events

### Experimental-ish

- **Container exec** — `setns`-based exec with PTY support (`mbx exec -i`, or `--tty -i`);
  Linux (`native`) only
- **Bridge networking** — veth pairs, NAT via iptables DNAT (`MINIBOX_NETWORK_MODE=bridge`); Linux only
- **macOS adapters** — run/stop/ps via smolvm or krun (VM-backed); exec/logs not supported;
  Colima available as an alternative via Lima VM
- **Docker-in-Docker** — `mbx run --dind` implies `--privileged`, stages
  the host `miniboxd`/`mbx` binaries plus a wrapper script into a temp dir,
  bind-mounts them along with host-backed state dirs and `/sys/fs/cgroup`,
  and boots a nested `miniboxd` on its own socket before handing off to the
  container's own command; Linux only

---

## Quick Start

Requires Linux, root, kernel 5.0+, cgroups v2, overlay FS.

First-time contributors: run `just install-hooks` and `cargo xtask doctor` to verify your
toolchain and environment before building — see
[`DEVELOPMENT.md`](DEVELOPMENT.md). For per-environment usage workflows (systemd, GKE,
WSL2, and macOS adapters) see [`USAGE.md`](USAGE.md).

Anyone installing minibox (not just contributors) should run `mbx doctor` first. It is
built into the binary, needs no cargo or workspace, and reports whether this host can
actually run containers. It exits non-zero if a check fails.

```bash
# Build
cargo build --release

# Start daemon
sudo ./target/release/miniboxd

# Pull and run
sudo ./target/release/mbx pull alpine
sudo ./target/release/mbx search alpine
sudo ./target/release/mbx run alpine -- /bin/echo "hello from minibox"

# Manage containers
sudo ./target/release/mbx ps
sudo ./target/release/mbx logs <id>
sudo ./target/release/mbx stop <id>
sudo ./target/release/mbx rm <id>

# Check whether this host can run containers (built in; no cargo needed)
./target/release/mbx doctor
./target/release/mbx doctor --json    # same report as data
```

### Commit and image volumes

`mbx commit <container> <image:tag>` captures the container writable layer. Paths declared by the source image with Dockerfile `VOLUME` (stored as `config.Volumes` in the image config) are excluded by default, matching container-runtime commit semantics. If an excluded path contains data, the command prints a warning naming the path. Use `--include-volumes` to deliberately capture that data:

```bash
sudo ./target/release/mbx commit <id> my-image:latest --include-volumes
```

Host bind-mount contents are never captured. `--include-volumes` is currently supported by the native overlay adapter; Colima rejects the option rather than silently ignoring it.

---

## Platform Support

| Platform              | Status         | Adapter         | Notes                                     |
| --------------------- | -------------- | --------------- | ----------------------------------------- |
| Linux x86_64          | **Production** | `native`        | Full namespace/cgroup v2/overlay          |
| Linux aarch64         | **Production** | `native`        | Same as x86_64                            |
| Linux (GKE)           | **Production** | `gke`           | Unprivileged pods via proot + copy-FS     |
| macOS (Apple Silicon) | Experimental   | `smolvm`/`krun` | exec/logs limited; opt-in VZ experimental |
| macOS (Intel)         | Experimental   | `colima`        | exec/logs limited                         |
| Windows               | Planned        | `winbox` stub   | Returns error unconditionally             |

See [`docs/core/FEATURE_MATRIX.mbx.md`](docs/core/FEATURE_MATRIX.mbx.md) for the full per-adapter capability
breakdown.

---

## Architecture

18 crates plus `xtask` (19 workspace members), Rust 2024 edition:

```text
minibox-macros          declarative macros (as_any!, adapt!)
    ^
minibox-domain          canonical domain values, policies, events, and ports
    ^
minibox-core            protocol, clients, OCI services, shared adapters
    ^
minibox                 Linux adapters, daemon handler/server/state, test infra
    ^        ^        ^
macbox   smolbox   winbox  krun/Colima/VZ | VM facades | Windows stub
    ^        ^        ^
miniboxd                daemon entry point, adapter dependency injection

mbx                     CLI client — connects via Unix socket
minibox-tui             read-only TUI dashboard (ratatui) — live container table + event log
minibox-crux-plugin     crux agent bridge over JSON-RPC stdio
minibox-mcp             MCP stdio server for agent-controlled minibox tools
minibox-testsuite       conformance test harness for adapter trait contracts
minibox-bench           benchmark crate
minibox-cni             CNI plugin exec protocol and chain orchestration
minibox-signpost        macOS os_signpost intervals for `cargo xtask profile native`
minibox-decision        typed-question decision models
ail                     placeholder crate
xtask                   CI gates, test runners, bench, VM image build
```

**Agentic tooling.** Three surfaces exist specifically for agent-driven operation, layered on
top of the same daemon protocol the CLI uses:

- `minibox-mcp` (`mcp` binary) — local MCP stdio server. Read-only inspection tools are exposed
  by default; run/pull/stop/rm are gated behind explicit agent policy.
- `minibox-crux-plugin` — bridges minibox into [crux](https://github.com/89jobrien/crux) agent
  pipelines over JSON-RPC stdio.
- `minibox-tui` (`mbx tui`, behind the `tui` cargo feature) — read-only live dashboard
  (container table + streaming lifecycle events) for watching what an agent is doing to the
  daemon in real time.

[`agentbox`](agentbox/) (a separate Go module in this repo) is the multi-role review/task-decomposition
agent runtime used to develop minibox itself — not a minibox subcommand, but worth knowing about
if you're exploring the repo.

**Hexagonal ports.** Domain traits (`ImageRegistry`, `FilesystemProvider`, `ResourceLimiter`,
`ContainerRuntime`, `NetworkProvider`, …) live in `minibox-domain`; `minibox-core` provides a
compatibility facade. Adapters implement the domain traits.
Tests use mock adapters — no real HTTP or filesystem required.

**Async/sync boundary.** Tokio handles socket I/O. Container operations (fork/clone/exec) run
in `spawn_blocking` to avoid blocking the runtime.

**Protocol.** JSON-over-newline on a Unix socket. 32 request variants, 32 response variants.
Canonical source: `crates/minibox-core/src/protocol.rs`.

Full architecture reference: [`docs/core/ARCHITECTURE.mbx.md`](docs/core/ARCHITECTURE.mbx.md).

---

## Security Model

| Area           | Protection                                                          |
| -------------- | ------------------------------------------------------------------- |
| Socket auth    | Native adapter: `SO_PEERCRED` UID 0 only; socket mode `0600`        |
| Path traversal | `canonicalize()` + `..` rejection in overlay FS and tar extraction  |
| Tar extraction | Rejects `..`, absolute symlinks, device nodes; strips setuid/setgid |
| DoS limits     | 1 MiB request, 10 MiB manifest, 10 GiB/layer, 50 GiB total image    |
| Mount flags    | `MS_NOSUID`, `MS_NODEV`, `MS_NOEXEC` on proc/sys/tmpfs              |
| PID limit      | 1024 per container (default)                                        |

**Not yet implemented:** default capability dropping, general-purpose seccomp profiles,
user namespace remapping, and rootless support. A narrow seccomp rule already prevents
mount-remount widening after container initialization.

---

## Configuration

Configuration is layered from defaults, then project TOML, system TOML, user TOML, and finally
environment-variable overrides.

**Config files** (later overrides earlier):

1. `minibox.toml` (project — discovered by walking up from the working directory; lowest precedence, opt-in)
2. `/etc/minibox/config.toml` (system)
3. `~/.config/minibox/config.toml` (user)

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

| Variable                    | Default                                                    | Purpose                   |
| --------------------------- | ---------------------------------------------------------- | ------------------------- |
| `MINIBOX_ADAPTER`           | auto: `smolvm`; Linux `native` / macOS `krun` fallback     | Adapter suite selection   |
| `MINIBOX_DATA_DIR`          | Linux root: `/var/lib/minibox`; macOS: Application Support | Image + container storage |
| `MINIBOX_RUN_DIR`           | Linux: `/run/minibox`; macOS: `/tmp/minibox`               | Socket + runtime state    |
| `MINIBOX_CGROUP_ROOT`       | `/sys/fs/cgroup/minibox.slice/miniboxd.service`            | Cgroup root               |
| `MINIBOX_ALLOW_BIND_MOUNTS` | `false`                                                    | Permit `-v` bind mounts   |
| `MINIBOX_ALLOW_PRIVILEGED`  | `false`                                                    | Permit `--privileged`     |
| `RUST_LOG`                  | —                                                          | Tracing log level         |

---

## Backup Setup

This project has a local rustic repository configured by the SOPS-backed just recipes:

- `RUSTIC_REPOSITORY=/Users/joe/.local/share/rustic/minibox`
- `RUSTIC_PASSWORD_FILE=~/.config/rustic/password`

The repository password is stored as an encrypted SOPS secret in
`secrets/rustic.sops.yaml`. Do not commit the materialized password file under
`~/.config/rustic/password`; regenerate it from SOPS when needed:

```bash
just rustic-password-materialize
```

Initialize and verify the local repository with:

```bash
just rustic-init
just rustic-verify
```

The recipes default to the paths above and respect `RUSTIC_REPOSITORY` /
`RUSTIC_PASSWORD_FILE` overrides. `just rustic-verify` runs `rustic snapshots` and should
report that the repository password is correct. A newly initialized repository reports
`0 snapshot(s)`.

---

## Testing

```bash
cargo xtask test unit        # workspace library tests only (any platform)
cargo xtask test conformance # OCI adapter conformance matrix
cargo xtask test property    # property-test suites
just test-integration        # cgroup tests (Linux + root)
just test-e2e                # protocol end-to-end tests (any platform)
just test-system             # daemon + CLI full-stack tests (Linux + root)
```

The unit gate runs workspace `--lib` targets and a zero-test guard for `minibox-testsuite`;
conformance and property tests remain separate suites. Unit tests run on macOS without root.
See [`TESTING.md`](TESTING.md) for the full test
strategy and [`docs/core/TEST_INFRASTRUCTURE.mbx.md`](docs/core/TEST_INFRASTRUCTURE.mbx.md) for how
the harness is built.

---

## Developer Workflow

```bash
cargo xtask pre-commit       # staged fmt/clippy + config/docs checks
cargo xtask prepush          # release build + release nextest + conformance
just --list                  # all available recipes
mbx doctor                   # runtime preflight: host, adapters, daemon, storage
mbx doctor --tools           # ...plus the contributor toolchain probes
cargo xtask doctor           # toolchain readiness for building and testing
```

See [`DEVELOPMENT.md`](DEVELOPMENT.md) for the full workflow.

---

## Contributing

Issues and PRs are welcome. A few things to know before contributing:

- Run `cargo xtask pre-commit` before committing and `cargo xtask prepush` before pushing.
- New adapters implement ports from `crates/minibox-domain/src/`; the
  `minibox_core::domain` facade preserves compatibility paths.
- Protocol changes start in `crates/minibox-core/src/protocol.rs`; update handlers, CLI paths, and
  snapshot tests together.
- Linux-only code must be gated with `#[cfg(target_os = "linux")]` so macOS `cargo check`
  still passes.
- No `.unwrap()` in production paths — use `.context("description")?`.

---

## Roadmap

| Feature                | Status                                           |
| ---------------------- | ------------------------------------------------ |
| Bridge networking      | Experimental                                     |
| OCI push/commit/build  | Experimental                                     |
| macOS VZ.framework     | Experimental; boots via EFI disk image (opt-in)  |
| Seccomp / capabilities | Planned                                          |
| Rootless support       | Planned                                          |
| Port forwarding / DNS  | Implemented for Linux `native` bridge networking |
| Windows (WSL2)         | Planned                                          |
| MCP control surface    | Initial MCP stdio server implemented             |

Full details: [`docs/core/ROADMAP.mbx.md`](docs/core/ROADMAP.mbx.md).

---

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.
