# Platform Support

This document summarizes which minibox adapters work on which platforms and what
capabilities each adapter provides. It is written for end users of minibox.

Last updated: 2026-12-31

---

## Quick Reference

| Adapter  | macOS | Linux | Windows | Status       | Use when...                                  |
| -------- | :---: | :---: | :-----: | ------------ | -------------------------------------------- |
| `smolvm` |  Yes  |  Yes  |   No    | Experimental | Preferred Unix default when available        |
| `krun`   |  Yes  |  Yes  |   No    | Experimental | Fallback when `smolvm` is not on PATH        |
| `native` |  No   |  Yes  |   No    | Production   | Linux with root, full isolation              |
| `gke`    |  No   |  Yes  |   No    | Production   | Unprivileged GKE pods                        |
| `colima` |  Yes  |  Yes  |   No    | Experimental | Colima/Lima VM environment                   |
| `vz`     |  Yes  |  No   |   No    | Experimental | Opt-in; `vz` feature, entitlement, EFI image |
| `winbox` |  No   |  No   | (stub)  | Stub         | Not yet functional                           |

---

## Adapter Selection

miniboxd selects an adapter automatically at startup:

1. If `MINIBOX_ADAPTER=<name>` is set, that adapter is used with no fallback.
2. Otherwise, `smolvm` is used if the `smolvm` binary is present on PATH.
3. If `smolvm` is absent, the fallback is:
   - `native` on Linux
   - `krun` on macOS

To pin an adapter explicitly:

```sh
MINIBOX_ADAPTER=native miniboxd
MINIBOX_ADAPTER=krun   miniboxd
MINIBOX_ADAPTER=colima miniboxd
```

---

## Prerequisites by Adapter

### `smolvm` (default)

- **Platforms:** macOS, Linux
- **Requirements:**
  - `smolvm` binary on PATH (subsecond-boot lightweight VM manager)
  - No root required on macOS
  - On Linux, root or appropriate capabilities may be required depending on host setup
  - **Guest-side `docker`:** image pull/load/inspect operations run `docker` _inside_ the
    guest VM (a stock `ubuntu:24.04` cloud image, which does not ship a container runtime).
    `SmolVmRegistry` self-heals by installing `docker.io` via `apt-get` on first use inside
    a given VM instance; this adds `apt-get update && apt-get install` latency to the first
    pull/load/run after a fresh VM boot. No user action is required, but expect a slower
    first request per VM lifetime.
- **Isolation:** provided by the smolvm VM, not Linux namespaces

### `krun` (macOS fallback)

- **Platforms:** macOS, Linux
- **Requirements:**
  - `libkrun` installed; the `krun` feature must be compiled in
  - No root required on macOS
- **Isolation:** provided by the krun VM (libkrun)

### `native` (Linux production)

- **Platforms:** Linux only (x86_64 and arm64)
- **Requirements:**
  - Root (UID 0); native daemon startup rejects non-root execution
  - cgroups v2 mounted at `/sys/fs/cgroup`
  - Overlay filesystem support in the kernel
- **Isolation:** Linux PID, mount, network, UTS, and IPC namespaces + cgroups v2

#### Optional: CNI-based bridge networking (`cni` feature)

`native`'s bridge networking (`MINIBOX_NETWORK_MODE=bridge`) has two implementations, selected
at compile time:

- **Off (default):** the built-in `BridgeNetwork` adapter — veth pairs, IP allocation, and DNAT
  implemented directly in Rust, no external dependencies.
- **On (`cargo build -p miniboxd --features cni`):** real CNI-spec plugin
  execution via `minibox::adapters::cni`, gaining in-container DNS through the standard `dnsname` plugin.
  Requires:
  - The standard `containernetworking/plugins` release binaries — `bridge`, `host-local`,
    `portmap`, `dnsname` — on `MINIBOX_CNI_PATH` (colon-separated, default `/opt/cni/bin`)
  - A `.conflist` at `MINIBOX_CNI_CONFIG_DIR/10-minibox.conflist` (default
    `/etc/cni/net.d/10-minibox.conflist`) listing the plugin chain
  - Run `mbx doctor` to check plugin binary presence before relying on this feature — with the
    feature compiled in but the plugins missing, container runs fail fast at the network-setup
    step rather than silently falling back to the built-in implementation

This is scoped to the `native` adapter only — `gke`, `colima`, `smolvm`, and `krun` have no
host-visible per-container network namespace for a CNI plugin to attach to.

### `gke`

- **Platforms:** Linux (GKE pods)
- **Requirements:**
  - No root required; designed for unprivileged pod environments
  - Uses `proot` for filesystem isolation
- **Isolation:** proot (no kernel namespaces or cgroups — not available in unprivileged pods)

### `colima`

- **Platforms:** macOS, Linux (requires Colima + Lima installed)
- **Requirements:**
  - Colima running with a Lima VM (`colima start`)
  - `nerdctl` and `limactl` available
- **Isolation:** provided by the Lima VM

---

## Capability Matrix

Legend:

- **Yes** — implemented and tested
- **No** — not implemented for this adapter
- **Limited** — partially working, known gaps
- **VM** — isolation is provided by the underlying VM, not minibox namespaces
- **Copy** — uses copy-based layer strategy instead of overlay

### Container Lifecycle

| Operation    | smolvm | krun | native | gke | colima  |
| ------------ | :----: | :--: | :----: | :-: | :-----: |
| pull         |  Yes   | Yes  |  Yes   | Yes |   Yes   |
| run          |  Yes   | Yes  |  Yes   | Yes |   Yes   |
| stop         |  Yes   | Yes  |  Yes   | Yes |   Yes   |
| rm           |  Yes   | Yes  |  Yes   | Yes |   Yes   |
| ps           |  Yes   | Yes  |  Yes   | Yes |   Yes   |
| restart      |  Yes   | Yes  |  Yes   | Yes |   Yes   |
| pause/resume |   No   |  No  |  Yes   | No  |   No    |
| exec (-it)   |   No   |  No  |  Yes   | No  | Limited |
| logs         |   No   |  No  |  Yes   | No  | Limited |
| events       |   No   |  No  |  Yes   | Yes |   No    |

Note: `pause`/`resume` requires cgroups v2 (`native` adapter, Linux only). `exec`
into a running container requires `native` on Linux — not available on VM-based
adapters.

### Image Management

| Operation             | smolvm | krun | native | gke | colima |
| --------------------- | :----: | :--: | :----: | :-: | :----: |
| Docker Hub pull       |  Yes   | Yes  |  Yes   | Yes |  Yes   |
| ghcr.io pull          |  Yes   | Yes  |  Yes   | Yes |  Yes   |
| Parallel layer pull   |  Yes   | Yes  |  Yes   | Yes |  Yes   |
| prune / rmi           |   No   |  No  |  Yes   | No  |   No   |
| push (experimental)   |   No   |  No  |  Yes   | Yes |  Yes   |
| commit (experimental) |   No   |  No  |  Yes   | No  |  Yes   |
| build (experimental)  |  Yes   |  No  |  Yes   | No  |  Yes   |

### Isolation

| Mechanism         | smolvm | krun | native | gke  | colima  |
| ----------------- | :----: | :--: | :----: | :--: | :-----: |
| PID namespace     |   VM   |  VM  |  Yes   |  No  | Lima VM |
| Mount namespace   |   VM   |  VM  |  Yes   |  No  | Lima VM |
| Network namespace |   VM   |  VM  |  Yes   |  No  | Lima VM |
| UTS namespace     |   VM   |  VM  |  Yes   |  No  | Lima VM |
| IPC namespace     |   VM   |  VM  |  Yes   |  No  | Lima VM |
| cgroups v2        |   VM   |  No  |  Yes   |  No  | Lima VM |
| Overlay FS        |   No   |  No  |  Yes   | Copy | nerdctl |

### Networking

| Feature               | smolvm | krun | native | gke | colima |
| --------------------- | :----: | :--: | :----: | :-: | :----: |
| Bridge (experimental) |   No   |  No  |  Yes   | No  |   No   |
| Port forwarding       |   No   |  No  |  Yes   | No  |   No   |
| DNS                   |   No   |  No  |  Yes   | No  |   No   |

Bridge networking, port forwarding, and DNS configuration are experimental and
Linux-only (`native` adapter).

### Mounts and Privileges

| Feature          | smolvm | krun | native | gke | colima |
| ---------------- | :----: | :--: | :----: | :-: | :----: |
| Bind mounts (-v) |   No   |  No  |  Yes   | No  |   No   |
| Privileged mode  |   No   |  No  |  Yes   | No  |   No   |

Bind mounts and privileged mode are only available on the `native` Linux adapter
and require root.

---

## Security

All adapters enforce the following image and request protections regardless of platform:

- **Tar path validation** — rejects `..` components and absolute paths in image layers
- **Setuid stripping** — removes setuid/setgid bits when extracting layers
- **Device node rejection** — block and character device entries in layers are rejected

The `native` adapter additionally rejects non-root Unix-socket callers through
`SO_PEERCRED`. VM-backed adapters rely on their host/VM boundary and socket file
permissions instead of enabling that native-only peer policy.

The following are available on all adapters except the Windows stub:

- Layer digest verification
- Request frame size limits
- Environment variable redaction in logs (values stored as SHA-256 digests, never plaintext)
- Execution manifest persistence (recorded before container start)
- Admission policy gate (configurable image allowlist, network restrictions,
  privileged gate, memory cap)

---

## Execution Manifest and Policy

Every container run produces an execution manifest persisted to disk before the
process starts. The manifest records the image reference, layer digests, command,
environment (as digests), mounts, resource limits, network mode, and privileged
flag.

You can inspect and verify manifests with the `mbx` CLI:

```sh
mbx manifest <container-id>                # print manifest as JSON
mbx verify   <container-id> --policy <file> # evaluate admission policy (exit 0 = allow)
```

Execution manifests are supported on all adapters that implement `run`.

---

## Observability

Structured tracing and OTLP export are available on all adapters (except `winbox`).

| Feature            | Env variable            | Notes                                           |
| ------------------ | ----------------------- | ----------------------------------------------- |
| OTLP trace export  | `MINIBOX_OTLP_ENDPOINT` | Requires the `otel` feature                     |
| Prometheus metrics | `MINIBOX_METRICS_ADDR`  | e.g. `0.0.0.0:9090`; `metrics` feature required |

---

## Windows

The `winbox` adapter is a stub. It returns an error for all operations. Named Pipe
server support and HCS/WSL2 wiring have not been implemented. Windows is not a
supported platform in the current release.

---

## Further Reading

- [Architecture reference](core/ARCHITECTURE.mbx.md) — crate layout, adapter wiring,
  domain traits, protocol overview
- [Feature matrix (developer)](core/FEATURE_MATRIX.mbx.md) — detailed capability matrix
  with source references
- [Security invariants](core/SECURITY_INVARIANTS.mbx.md) — security rules that must be
  preserved across changes
- [Execution manifest](core/ARCHITECTURE.mbx.md#execution-manifest) — execution manifest
  format and verification flow
  and attestation path
