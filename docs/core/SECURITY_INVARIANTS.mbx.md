---
title: mbx-SECURITY_INVARIANTS
doctype: SECURITY_INVARIANTS
project: mbx
status: active
created: 2026-05-02
updated: 2026-12-22
sources:
  - crates/minibox-core/src/image/layer.rs
  - crates/minibox/src/container/process.rs
  - crates/minibox/src/daemon/server.rs
  - crates/miniboxd/src/main.rs
  - crates/minibox-core/src/image/registry.rs
  - crates/minibox/src/adapters/ghcr.rs
  - crates/minibox/src/container/mount_seccomp.rs
  - crates/minibox-domain/src/execution_manifest.rs
  - crates/minibox/src/daemon/handler/run.rs
  - crates/minibox/tests/security_regression.rs
  - crates/minibox/tests/daemon_security_regression.rs
generated: 2026-09-16
---

# Security Invariants

This document maps each critical security invariant to the code path that enforces it and
the regression test that pins the behaviour. If a test listed here starts failing, a
security-critical invariant has been broken.

Reference commits: `8ea4f73` (tar extraction safety), `2fc7036` (symlink rewrite + setuid strip).

Last updated: 2026-12-31

> Re-verified 2026-12-22 against `a1ebf424`: §14 updated for UID-range derivation from the
> enclosing namespace (#526); post-spawn run failures now terminate and reap the container
> (#525).
>
> Re-checked 2026-12-22 for #590: persisted state, trace, and lease files now fsync
> before rename and fsync the parent directory; owner-only mode is enforced by the
> shared helper.
>
> Re-checked 2026-12-23 for #590: `atomic_file` now uses std `OpenOptions` and `rename` instead of `tempfile`, so isolated feature builds (`fuzzing`) compile without `test-utils`.
>
> Re-checked 2026-12-30 for the minibox-cni fold-in: `crates/miniboxd/src/main.rs` now builds `CniNetworkProvider` via `minibox::adapters::cni`; no invariant changed.

> Verified 2026-12-12 against `dba7b611`/`fbed757d`: the `execve` error path now matches
> exhaustively on `Result<Infallible, _>` instead of `unreachable!()` after `?`. Success/failure
> semantics and the declared-env-only invariant are unchanged.

---

## 1. Zip Slip / Path Traversal Prevention

**Invariant:** Tar entries whose paths contain `..` components must be rejected before any
filesystem write occurs. This prevents a malicious OCI layer from writing files outside the
container rootfs (e.g. `../../../etc/cron.d/evil`).

**Code path:**

- `crates/minibox-core/src/image/layer.rs` — `validate_tar_entry_path()` called for every
  entry before `entry.unpack_in()`.
- Rejects any path containing a `Component::ParentDir` (`..`) component.

**Fixed in:** commit `8ea4f73`

**Regression tests:**
| Test name | File |
|-----------|------|
| `regression_zip_slip_dotdot_prefix_is_rejected` | `crates/minibox/tests/security_regression.rs` |
| `regression_zip_slip_dotdot_in_middle_is_rejected` | `crates/minibox/tests/security_regression.rs` |

---

## 2. Device Node Extraction Rejection

**Invariant:** Tar entries of type `Block` or `Char` (device nodes) must be rejected outright.
Extracting them allows a container image to ship files that grant raw access to host hardware
(disks, serial ports, `/dev/mem`, etc.).

**Code path:**

- `crates/minibox-core/src/image/layer.rs` — entry type check before `unpack_in`; `Block`
  and `Char` entries return `ImageError::DeviceNodeRejected`.

**Fixed in:** commit `8ea4f73`

**Regression tests:**
| Test name | File |
|-----------|------|
| `regression_block_device_node_is_rejected` | `crates/minibox/tests/security_regression.rs` |
| `regression_char_device_node_is_rejected` | `crates/minibox/tests/security_regression.rs` |

---

## 3. Absolute Symlink Host Leakage Prevention

**Invariant:** Absolute symlink targets (e.g. `/etc/shadow`) must be rewritten to
container-relative paths so they resolve correctly after `pivot_root` without pointing into
the host filesystem. Targets that still contain `..` after relativisation (e.g.
`/../../etc/shadow` → `../../etc/shadow`) must be rejected entirely.

**Code path:**

- `crates/minibox-core/src/image/layer.rs` — `relative_path(entry_dir, abs_target)` rewrites
  the target; `has_parent_dir_component()` on the rewritten target gates rejection.
- Safe busybox applet symlinks (e.g. `bin/echo -> /bin/busybox`) are rewritten to relative
  form (`busybox`) and accepted.

**Fixed in:** commit `2fc7036`

**Regression tests:**
| Test name | File |
|-----------|------|
| `regression_absolute_symlink_with_traversal_is_rejected` | `crates/minibox/tests/security_regression.rs` |
| `regression_busybox_applet_symlink_is_rewritten_not_rejected` | `crates/minibox/tests/security_regression.rs` |

---

## 4. Setuid / Setgid Bit Stripping

**Invariant:** Regular files extracted from OCI layers must have the setuid (04000), setgid
(02000), and sticky (01000) bits stripped before writing to disk. Setuid binaries in a
container image could allow privilege escalation to root once the container process runs.

**Code path:**

- `crates/minibox-core/src/image/layer.rs` — `entry.header_mut().set_mode(mode & 0o777)`
  applied before `entry.unpack_in()` for `Regular` and `Link` entries.

**Fixed in:** commit `2fc7036`

**Static source-shape regression:**
| Test name | File |
|-----------|------|
| `regression_setuid_bits_stripped_on_extraction` | `crates/minibox/tests/security_regression.rs` |

---

## 5. FD-Leak Prevention in Child Init

**Invariant:** The container child process must close all file descriptors above stderr (FD 2)
before calling `execve`. Leaked FDs from the daemon (sockets, pipes, log handles) would be
visible inside the container, potentially leaking secrets or enabling container breakout via
daemon socket access.

**Code path:**

- `crates/minibox/src/container/process.rs` — `close_extra_fds()` called inside `child_init`
  before `execve`.
- Fast path: `SYS_close_range(3, u32::MAX, 0)` (Linux 5.9+, kernel `close_range(2)` syscall).
- Fallback: iterate `/proc/self/fd`, collect FD numbers into `Vec`, close each with `fd > 2`.

**Regression test:**
| Test name | File |
|-----------|------|
| `close_extra_fds_closes_fds_above_stderr_and_keeps_stdio` | `crates/minibox/src/container/process.rs` (unit) |

This is a behavioural test: it forks a child, opens real descriptors above stderr,
invokes `close_extra_fds()`, and checks the resulting descriptor table. The former
`regression_close_extra_fds_uses_close_range_syscall` source-shape assertion was
removed because matching source text could pass while the code and comments disagreed.

---

## 6. Environment Isolation — execve Not execvp

**Invariant:** The container child process must use `execve` (explicit `envp` parameter)
rather than `execvp` (inherits the calling process's environment). `execvp` would expose the
daemon's entire environment — including API keys, secrets, and host configuration — inside
every container.

**Code path:**

- `crates/minibox/src/container/process.rs` — `child_init` calls
  `nix::unistd::execve(&cmd, &argv, &envp)` where `envp` is built exclusively from
  `config.env` (caller-supplied container environment variables).
- The host environment (`std::env::vars()`) is never consulted.

**Regression tests:**
| Test name | File |
|-----------|------|
| `build_envp_contains_only_declared_vars` | `crates/minibox/src/container/process.rs` (unit) |
| `build_envp_empty_declaration_yields_no_inherited_env` | `crates/minibox/src/container/process.rs` (unit) |
| `build_envp_rejects_nul_bytes` | `crates/minibox/src/container/process.rs` (unit) |

These tests assert on the actual `envp` vector passed to `execve`, replacing the former
source-text assertions (`regression_child_init_uses_execve_not_execvp` and
`regression_envp_built_from_config_env_only`) that could not detect a mismatch between
comments and code.

---

## 7. SO_PEERCRED Unix Socket Authentication

**Invariant:** The daemon's Unix socket must only accept connections from UID 0 (root) when
`require_root_auth` is enabled. Non-root connections must be rejected before any request
processing occurs.

**Code path:**

- `crates/minibox/src/daemon/server.rs` — `is_authorized(creds, require_root_auth)` is the
  single authorisation predicate.
- `PeerCreds` is populated from `SO_PEERCRED` on the accepted socket.
- Socket file is created with mode `0600` (owner-only read/write) in
  `crates/miniboxd/src/main.rs`.
- Client UID and PID are logged on every connection for audit.

**Behaviour table:**

| `require_root_auth` | `creds`         | Result               |
| ------------------- | --------------- | -------------------- |
| `false`             | any / `None`    | allowed              |
| `true`              | `None`          | denied (fail-closed) |
| `true`              | `Some(uid = 0)` | allowed              |
| `true`              | `Some(uid > 0)` | denied               |

**Regression tests:**
| Test name | File |
|-----------|------|
| `root_uid_accepted_when_root_required` | `crates/minibox/tests/daemon_security_regression.rs` |
| `non_root_uid_rejected_when_root_required` | `crates/minibox/tests/daemon_security_regression.rs` |
| `uid_1_rejected_when_root_required` | `crates/minibox/tests/daemon_security_regression.rs` |
| `any_uid_accepted_when_root_not_required` | `crates/minibox/tests/daemon_security_regression.rs` |
| `missing_creds_accepted_when_root_not_required` | `crates/minibox/tests/daemon_security_regression.rs` |
| `missing_creds_rejected_when_root_required` | `crates/minibox/tests/daemon_security_regression.rs` |
| `max_uid_rejected_when_root_required` | `crates/minibox/tests/daemon_security_regression.rs` |

---

## 8. Tar Root Entry Skip

**Invariant:** The tar archive root marker entries `"."` and `"./"` must be silently skipped
rather than passed to path validation. Without this skip, `validate_tar_entry_path` produces
a false-positive path-escape error because `Path::join("./")` normalises away the `CurDir`
component.

**Code path:**

- `crates/minibox-core/src/image/layer.rs` — explicit check for `"."` and `"./"` before
  `validate_tar_entry_path`.

**Regression test:**
| Test name | File |
|-----------|------|
| `regression_root_dot_entries_are_silently_skipped` | `crates/minibox/tests/security_regression.rs` |

---

## 9. FIFO / Named Pipe Non-Crash Guarantee

**Invariant:** Tar entries of type `Fifo` (named pipe) must not cause a panic or corrupt
daemon state. FIFOs are not explicitly rejected like device nodes, but extraction must
complete without crashing.

**Code path:**

- `crates/minibox-core/src/image/layer.rs` — FIFO entries fall through to `unpack_in`;
  behaviour is platform-dependent but must not panic.

**Regression test:**
| Test name | File |
|-----------|------|
| `regression_fifo_entry_does_not_crash` | `crates/minibox/tests/security_regression.rs` |

---

## 10. Request Size Limit

**Invariant:** Daemon request reads are bounded to prevent memory exhaustion from malicious
clients sending oversized JSON.

**Code path:**

- `crates/minibox/src/daemon/server.rs` — `MAX_REQUEST_SIZE = 1_048_576` (1 MB) enforced
  before deserialisation.

**Regression tests:**
| Test name | File |
|-----------|------|
| `mutation_audit_request_size_limit_exists` | `crates/minibox/tests/security_regression.rs` |
| `test_handle_connection_oversized_request` | `crates/minibox/src/daemon/server.rs` (unit) |
| `mock_stream_oversized_request_returns_error` | `crates/minibox/src/daemon/server.rs` (unit) |

---

## 11. Image Pull Resource Limits

**Invariant:** Image pull operations enforce per-resource limits to prevent DoS via
oversized manifest or layer downloads.

**Code path:**

- `crates/minibox-core/src/image/registry.rs`:
    - `MAX_MANIFEST_SIZE` = 10 MiB -- checked against Content-Length and accumulated
      body size.
    - `MAX_LAYER_SIZE` = 10 GiB per layer -- checked against Content-Length and
      enforced via `LimitedStream` during download.
    - `MAX_TOTAL_IMAGE_SIZE` = 50 GiB aggregate across all layers in a single pull.
      Enforced in two places: (1) pre-pull manifest declared-size sum check before
      any layer download begins, and (2) a streaming `AtomicU64` counter incremented
      after each layer download completes.
- `crates/minibox/src/adapters/ghcr.rs` mirrors the per-layer constants for GHCR
  pulls.

**Regression tests:**

| Test name                                                | File                                                      |
| -------------------------------------------------------- | --------------------------------------------------------- |
| `test_constants_manifest_size`                           | `crates/minibox-core/src/image/registry.rs` (unit)        |
| `test_constants_layer_size`                              | `crates/minibox-core/src/image/registry.rs` (unit)        |
| `test_constants_total_image_size`                        | `crates/minibox-core/src/image/registry.rs` (unit)        |
| `get_manifest_errors_when_content_length_exceeds_limit`  | `crates/minibox-core/src/image/registry.rs` (integration) |
| `pull_image_rejects_manifest_exceeding_total_size_limit` | `crates/minibox-core/src/image/registry.rs` (integration) |

_(Layer size rejection is not feasible to integration-test due to 10 GiB body
requirement; enforced by the `LimitedStream` wrapper and its own unit tests in
the same file.)_

---

## 12. Execution Manifest Integrity

**Invariant:** Every container run persists an `execution-manifest.json` before the container
process is spawned. `minibox-domain` owns the manifest types and deterministic workload digest;
environment values are represented only by SHA-256 digests.

**Code path:**

- `crates/minibox-domain/src/execution_manifest.rs` — manifest types, digest computation, `seal()`.
- `crates/minibox/src/daemon/handler/run.rs` — `prepare_run()` persists it before spawn.

**Regression tests:** `env_var_value_is_never_plaintext`, `equal_inputs_produce_equal_digest`,
`volatile_fields_do_not_affect_digest`, `seal_sets_workload_digest`, and
`manifest_roundtrips_through_json`.

---

## 13. Mount Immutability Ratchet (Seccomp)

**Invariant:** Once the container's init-time mounts are in place (overlay, bind mounts,
`pivot_root`'s `proc`/`sysfs`/`dev`), no process in the container — including the exec'd
workload and anything it spawns — may widen a mount back to read-write via
`mount(2, MS_REMOUNT)`. Remounting to read-only is always allowed (tightening is safe). Fresh,
non-remount mounts created after init remain unrestricted. This mirrors the sysbox mount
interception model described in `docs/ideas/sysbox-security.md`.

**Code path:**

- `crates/minibox/src/container/mount_seccomp.rs` — `build_mount_immutability_program()`
  constructs a classic (non-eBPF) seccomp BPF program; `install_mount_immutability_filter()`
  sets `PR_SET_NO_NEW_PRIVS` then installs it via `prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER)`.
- `crates/minibox/src/container/process.rs` — `child_init()` calls
  `install_mount_immutability_filter()` immediately after `pivot_root_to()` (step 4b), before
  capability/exec setup, so the filter is in place before any workload code runs and is
  inherited across `fork`/`clone`/`execve` for the lifetime of the container process tree.

**Enforcement model (scope, read before modifying):**

The filter inspects only the raw `mount(2)` argument bits — the syscall number, target
architecture, and the low 32 bits of the `mountflags` argument (`args[3]` in
`struct seccomp_data`). It denies (`EPERM`) any call with `MS_REMOUNT` set and `MS_RDONLY`
unset, and allows everything else. This is a deliberately coarse approximation of sysbox's
per-mount policy: it cannot distinguish "this mount was originally read-only" from "this mount
was originally read-write" (classic BPF has no access to kernel mount-table state), so it
denies `remount,rw` universally rather than only for mounts that started read-only. The
practical effect matches the acceptance criteria (ro mounts can't become rw; rw mounts can be
tightened to ro; fresh mounts are unrestricted), at the cost of also denying a redundant
`remount,rw` re-assertion on an already-read-write mount.

**Deferred (not implemented):** A precise per-mount policy that also allows `remount,rw` on
mounts that started read-write would require `SECCOMP_RET_USER_NOTIF` plus a supervisor
process resolving the target from `/proc/[pid]/mountinfo` against a per-container mount
policy, or a BPF LSM hook on `security_sb_mount`. Both are substantially larger changes
(new supervisor process/IPC, or a BPF LSM program) and were out of scope for this change.

**Regression tests:**

| Test name | File |
|-----------|------|
| `program_has_expected_instruction_count` | `crates/minibox/src/container/mount_seccomp.rs` (unit) |
| `program_ends_with_allow` | `crates/minibox/src/container/mount_seccomp.rs` (unit) |
| `program_denies_remount_without_rdonly` | `crates/minibox/src/container/mount_seccomp.rs` (unit) |
| `remount_rdonly_check_masks_match_kernel_flags` | `crates/minibox/src/container/mount_seccomp.rs` (unit) |
| `interpreter_matches_documented_policy` | `crates/minibox/src/container/mount_seccomp.rs` (unit, BPF-program interpreter covering all acceptance-criteria cases) |
| `kernel_enforces_remount_rw_denial_after_filter_install` | `crates/minibox/src/container/mount_seccomp.rs` (Linux + root integration test: real `fork()`, real `mount(2)`, asserts `remount,rw` fails EPERM, `remount,ro` succeeds, and a fresh mount succeeds) |

**Verification status:** Type-checked and clippy-clean cross-compiled to
`aarch64-unknown-linux-gnu` from macOS (no cross-linker available in the dev sandbox, so the
test binary could not be linked/executed there). The `#[cfg(target_os = "linux")]`-gated
kernel integration test has not yet been run on real Linux + root — run
`cargo nextest run -p minibox mount_seccomp` on the VPS or self-hosted CI runner before
relying on this invariant in production.

---

## 14. User Namespace UID Range Isolation

**Decision:** Native containers create a user namespace and default to an exclusive, contiguous 65,536-ID host UID/GID range. Reusing a host range weakens tenant isolation because an escaped process can address files from another container with the same mapped IDs, so it requires the explicit `mbx run --shared-uid-range` opt-in. The shared pool is kept disjoint from the exclusive allocator.

The allocator derives its pool from `/proc/self/uid_map` rather than assuming fixed ids: a range is taken only from ids the current user namespace can address. This keeps minibox working when nested inside another user-namespace runtime, where an unrepresentable range makes ordinary file creation fail with `EOVERFLOW` (issue #526). When the namespace can represent the historical shared (100000) and exclusive (165536) starts they are kept unchanged; otherwise the pool is confined to the largest mapped segment, and the shared range falls back to an exclusive allocation when no room remains for both.

**Code path:** `UidRangeMode` in `crates/minibox-domain/src/runtime.rs`; pool derivation in `crates/minibox-core/src/uid_range.rs`; adapter wiring in `crates/minibox/src/adapters/runtime.rs`; `CLONE_NEWUSER` and parent-side `uid_map`/`gid_map` setup in `crates/minibox/src/container/{namespace,process}.rs`.

---

## Mutation Audit Coverage Checklist

Every invariant below has at least one test that passes **only** because the
guard is present. Removing or weakening the guard causes the test to fail.

| #   | Invariant                    | Guard location                                                                                                       | Mutation audit test(s)                                                                                                                                                 | Crate                 |
| --- | ---------------------------- | -------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------- |
| 1   | Zip Slip / path traversal    | `minibox-core/.../layer.rs` `validate_tar_entry_path`                                                                | `regression_zip_slip_dotdot_prefix_is_rejected`, `regression_zip_slip_dotdot_in_middle_is_rejected`, `mutation_audit_zip_slip_guard_exists`                            | minibox               |
| 2   | Device node rejection        | `minibox-core/.../layer.rs` entry type check                                                                         | `regression_block_device_node_is_rejected`, `regression_char_device_node_is_rejected`, `mutation_audit_device_node_rejection_exists`                                   | minibox               |
| 3   | Absolute symlink rewrite     | `minibox-core/.../layer.rs` `relative_path` + `has_parent_dir_component`                                             | `regression_absolute_symlink_with_traversal_is_rejected`, `regression_busybox_applet_symlink_is_rewritten_not_rejected`, `mutation_audit_symlink_rewrite_guard_exists` | minibox               |
| 4   | Setuid/setgid stripping      | `minibox-core/.../layer.rs` `mode & 0o777`                                                                           | `regression_setuid_bits_stripped_on_extraction`, `mutation_audit_setuid_strip_guard_exists`                                                                            | minibox               |
| 5   | FD-leak prevention           | `minibox/.../process.rs` `close_extra_fds`                                                                           | `close_extra_fds_closes_fds_above_stderr_and_keeps_stdio`                                                                                                              | minibox               |
| 6   | execve not execvp            | `minibox/.../process.rs` `child_init`                                                                                | `build_envp_contains_only_declared_vars`, `build_envp_empty_declaration_yields_no_inherited_env`, `build_envp_rejects_nul_bytes`                                       | minibox               |
| 7   | SO_PEERCRED auth             | `minibox/.../server.rs` `is_authorized`                                                                              | `root_uid_accepted_when_root_required`, `non_root_uid_rejected_when_root_required`, +5 more, `mutation_audit_peercred_guard_called_in_handler`                         | minibox               |
| 8   | Tar root entry skip          | `minibox-core/.../layer.rs` `"."` / `"./"` check                                                                     | `regression_root_dot_entries_are_silently_skipped`                                                                                                                     | minibox               |
| 9   | FIFO non-crash               | `minibox-core/.../layer.rs` fallthrough to `unpack_in`                                                               | `regression_fifo_entry_does_not_crash`                                                                                                                                 | minibox               |
| 10  | Request size limit           | `minibox/.../server.rs` `MAX_REQUEST_SIZE` + `bounded_read_line`                                                     | `mutation_audit_request_size_limit_exists`, `test_handle_connection_oversized_request`                                                                                 | minibox               |
| 11  | Image pull limits            | `minibox-core/.../registry.rs` `MAX_MANIFEST_SIZE`, `MAX_LAYER_SIZE`, `MAX_TOTAL_IMAGE_SIZE`, `LimitedStream`        | `mutation_audit_image_pull_size_limits_exist`, `test_constants_*`, `get_manifest_errors_when_content_length_exceeds_limit`                                             | minibox, minibox-core |
| 12  | Execution manifest integrity | `minibox-domain/.../execution_manifest.rs` `seal()`, SHA-256 env hashing; `minibox/.../handler/run.rs` `prepare_run()` | `mutation_audit_execution_manifest_env_hashing`, `env_var_value_is_never_plaintext`, `seal_sets_workload_digest`                                                       | minibox, minibox-domain |
| 13  | Mount immutability ratchet (seccomp) | `minibox/.../container/mount_seccomp.rs` `build_mount_immutability_program`, `install_mount_immutability_filter`; called from `minibox/.../container/process.rs` `child_init` | `program_denies_remount_without_rdonly`, `interpreter_matches_documented_policy`, `kernel_enforces_remount_rw_denial_after_filter_install` | minibox |

Last audited: 2026-08-28 (issue #449)

---

## Appendix: Newtype Wrappers for Validated Paths (Consideration)

The acceptance criteria for issue #157 mention considering newtype wrappers for validated
paths. The current implementation uses free functions (`validate_tar_entry_path`,
`validate_layer_path`) rather than newtypes.

A `ValidatedPath` newtype would make it impossible to call `entry.unpack_in()` with an
unvalidated path at the type level. This is a worthwhile future hardening step but is not
required for the current invariant regression suite.

If implemented, the newtype should live in `crates/minibox-core/src/image/layer.rs` (for
tar paths) and `crates/minibox/src/container/filesystem.rs` (for overlay paths), with
`TryFrom<&Path>` as the validated constructor.

---
