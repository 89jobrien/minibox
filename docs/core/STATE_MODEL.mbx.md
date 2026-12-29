---
title: mbx-STATE_MODEL
doctype: STATE_MODEL
project: mbx
status: active
created: 2026-04-19
updated: 2026-12-29
sources:
  - crates/minibox/src/daemon/state.rs
generated: 2026-08-28
---

# State Persistence Model

How minibox tracks container state across daemon restarts.

Last updated: 2026-12-29

> Updated 2026-12-29 for #590: both `JsonFileRepository::save_containers` and the
> debounced snapshot writer call `minibox_core::atomic_file::write_atomic` (see Atomic
> Write Protocol); the file format and save points are unchanged. Per the #630 review,
> `DaemonState::save_to_disk` and the pipeline trace store now run those writes in
> `spawn_blocking` and log failures with structured fields.

---

## Overview

`DaemonState` (defined in
`crates/minibox/src/daemon/state.rs:DaemonState`) is the single
shared data structure for all container metadata. It is held behind
`Arc<RwLock<...>>` (verified against source 2026-05-06) so many readers
proceed concurrently while writes are exclusive.

State is persisted to a JSON file after **every mutation** (add, remove, state
transition, PID assignment). The file is written through the crash-durable
`write_atomic` protocol below (temp file, `fsync`, rename, directory `fsync`), so
readers never see a partial write. The daemon runs this blocking I/O inside
`tokio::task::spawn_blocking`, never directly on an async worker.

## What Survives a Restart

| Data                                                                  | Survives? | Notes                                                  |
| --------------------------------------------------------------------- | --------- | ------------------------------------------------------ |
| Container records (ID, image, command, creation time)                 | Yes       | Loaded from `state.json` on startup                    |
| Container state (Created, Running, Paused, Stopped, Failed, Orphaned) | Yes       | Adjusted on load — see below                           |
| Host PID                                                              | Conditional | Used only for immediate startup reconciliation      |
| Overlay mount                                                         | No        | Mount namespace is gone after daemon exit              |
| Cgroup tree                                                           | No        | Cgroup dirs may persist on disk but are not reattached |
| Allocated bridge IPs                                                  | No        | `allocated_ips` map is in-memory only                  |

## State File Location

- Default: `$MINIBOX_DATA_DIR/state.json`
    - Linux root: `/var/lib/minibox/state.json`
    - Linux non-root: `~/.minibox/cache/state.json`
    - macOS: `~/Library/Application Support/minibox/state.json`
      (falls back to `/tmp/minibox/state.json` in sandboxed/CI environments)
- Override: set `MINIBOX_DATA_DIR` explicitly (takes precedence on all platforms)

## Atomic Write Protocol

Persistence goes through `minibox_core::atomic_file::write_atomic`:

1. Serialise container map to pretty-printed JSON.
2. Create a uniquely named sibling temp file
   (`.minibox-atomic-{pid}-{uuid}.tmp`) with `create_new` and mode `0o600`
   (owner-only, POSIX only), so the contents are never readable by others.
3. Write the JSON and `fsync` the temp file.
4. `rename(temp, state.json)` — atomic on POSIX filesystems.
5. `fsync` the parent directory so the rename survives a crash (tolerated as
   a no-op where the filesystem rejects directory `fsync`; skipped on
   non-Unix).

A crash leaves either the previous `state.json` or the complete new one, never
a truncated file. If a step fails, the temp file is removed (best effort, with
a `warn!` if cleanup itself fails). A crash between steps 2 and 4 can leak a
`.minibox-atomic-*.tmp` file; nothing sweeps these.

Failures at any step are logged as warnings but do not crash the daemon.
State writes are best-effort.

## Startup Reconciliation

On daemon start, `load_from_disk()` followed by `reconcile_on_startup()`
adjusts stale records:

| Previous state        | Action on reload  | Rationale                                         |
| --------------------- | ----------------- | ------------------------------------------------- |
| `Created`             | Set to `Stopped`  | Process was never forked or fork did not complete |
| `Paused` (PID alive, `cgroup.freeze=1`) | Keep `Paused` | Process remains frozen; daemon PID tracking is cleared |
| `Paused` (otherwise)  | Set to `Orphaned` | Process or freezer state cannot be safely recovered |
| `Running` (any PID state) | Set to `Orphaned` | A surviving process is unmonitored after restart |
| `Stopped`             | Unchanged         | Already terminal                                  |
| `Failed`              | Unchanged         | Already terminal                                  |
| `Orphaned`            | Unchanged         | Already terminal                                  |

Reconciliation runs immediately after loading state. PID liveness is checked through the `ProcessChecker` port
(see `crates/minibox/src/daemon/state.rs:ProcessChecker`; default
adapter uses `kill(pid, 0)`). Tests inject doubles that always
return alive or dead.

## Container State Machine

```text
Created ──► Running ──► Stopped
              │   │
              │   └──► Failed
              │
              ├──► Paused ──► Running  (resume)
              │           └──► Stopped
              │
              └── (daemon restart) ──► Orphaned
```

Valid transitions are enforced by
`crates/minibox/src/daemon/state.rs:update_container_state`.
Invalid transitions return an error.

## Persistence Port

The `StateRepository` trait abstracts persistence:

```rust,ignore
pub trait StateRepository: Send + Sync + 'static {
    fn load_containers(&self) -> Result<HashMap<String, ContainerRecord>>;
    fn save_containers(&self, containers: &HashMap<String, ContainerRecord>) -> Result<()>;
}
```

- **Production adapter**: `JsonFileRepository`
  (see `crates/minibox/src/daemon/state.rs:JsonFileRepository`)
  -- atomic JSON file.
- **Test adapter**: in-memory doubles or `TempDir`-backed
  `DaemonState`.

`DaemonState::with_repository()` accepts an `Arc<dyn StateRepository>` for
dependency injection. This is the preferred constructor for tests. The production
daemon uses `DaemonState::new()`, which operates directly on the raw `state_file`
path without a repository; both paths coexist by design (not an in-progress
migration).

## What Is NOT Persisted

- **Running processes**: PIDs are recorded but processes are not reattached. Startup
  reconciliation marks every previously `Running` record `Orphaned`, including when the PID is
  still alive, because the new daemon has no reaper attached. A previously `Paused` record alone
  may retain its state when its PID is alive and `cgroup.freeze` still reads `1`.
- **Network state**: Bridge IP allocations, veth pairs, and iptables rules
  are ephemeral. Containers lose network connectivity after a daemon restart.
- **Mount state**: Overlay mounts are gone. The layer directories on disk
  remain, but the merged view is not recreated.

## Security

- State file is restricted to `0o600` (owner-read/write only).
- Contains PIDs and rootfs paths — should not be world-readable.
- `SO_PEERCRED` auth on the daemon socket prevents unauthorized state queries.
