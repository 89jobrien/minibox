---
title: mbx-GOTCHAS
doctype: GOTCHAS
project: mbx
status: active
created: 2026-06-13
updated: 2026-12-22
sources:
  - crates/minibox/src/lib.rs
  - crates/minibox-macros
  - crates/minibox-core/src/protocol.rs
  - crates/miniboxd/src/main.rs
  - crates/minibox-core/src/adapter_registry.rs
  - crates/minibox/src/container/process.rs
  - crates/minibox/src/container/filesystem.rs
  - crates/minibox/src/adapters/limiter.rs
  - crates/macbox
  - crates/smolbox
generated: 2026-09-16
---

# Gotchas and Non-Obvious Patterns

Last updated: 2026-12-31

> Verified 2026-12-12 against `dba7b611`/`fbed757d`: `nix::execve` returns
> `Result<Infallible, _>`, so any code after `?` on it is statically unreachable and trips
> `unreachable_code` under `-D warnings` — match the empty Ok case instead (`child_init`).
>
> Re-verified 2026-12-22 against `a1ebf424`: no new non-obvious pattern recorded; the uid-range
> pool and post-spawn run cleanup are covered by inline tests.
>
> Re-checked 2026-12-22 for #590: `rename` alone is not durable; use
> `minibox-core::atomic_file::write_atomic` for persisted state.
>
> Re-checked 2026-12-23 for #590: `atomic_file` now uses std `OpenOptions` and `rename` instead of `tempfile`, so isolated feature builds (`fuzzing`) compile without `test-utils`.
>
> Re-checked 2026-12-29 for the `crates/macbox` README sync: the README now describes VZ as experimental and opt-in via the EFI boot path, which matches the VZ entries here; no gotcha changes.
>
> Re-checked 2026-12-30 for the minibox-cni fold-in: `crates/miniboxd/src/main.rs` now builds `CniNetworkProvider` via `minibox::adapters::cni`; no gotcha changes.

Deep reference for debugging container init, cgroups, proptest, macros, and protocol edges.
For Rust coding conventions see `.claude/rules/rust-patterns.md`.

## Testing

### General

- **`std::env::set_var`/`remove_var` are `unsafe` in Rust 2024** — wrap in `unsafe {}` and
  serialise with a `static Mutex<()>` guard to prevent parallel test races (see
  `commands/mod.rs` tests for the pattern).
- **Crate extraction + dev-deps**: When moving types to a new crate, check `tests/` files in
  the source crate — they may directly use crates that were previously transitive (e.g. `sha2`).
  Add them explicitly to `[dev-dependencies]` or `cargo nextest` will catch it at push time.
- **Subprocess tests**: For daemon-backed CLI e2e tests, use
  `Command::from_std(std::process::Command::new(find_minibox()))` + the
  `MINIBOX_TEST_BIN_DIR` env var — never the legacy `Command::cargo_bin()`, which triggers a
  full recompile. Gate with `#![cfg(all(unix, feature = "subprocess-tests"))]`; run via
  `just test-cli-subprocess`.
- **CLI conformance binaries**: `crates/mbx/tests/conformance_cli.rs` uses
  `assert_cmd::cargo::cargo_bin_cmd!("mbx")`. The macro resolves the binary at compile time
  and works under nextest without the recompilation trap above; do not replace it with a
  hand-built target path.
- **`minibox::testing` import path** (`crates/minibox/src/lib.rs:80`) — `pub mod testing;`
  is gated behind `#[cfg(feature = "test-utils")]`. Enable with `--features test-utils` (or
  the workspace's default dev-profile) to import `minibox::testing::mocks::*`,
  `::fixtures::*`, `::helpers::*`, and `::backend::*` (conformance descriptors). It is
  consumed today by in-crate integration tests, `minibox-testsuite`'s conformance harness,
  and `minibox-bench`'s dispatch/state benches (`minibox::testing::helpers::daemon`
  builders). See `TESTING.md` and `docs/core/TEST_INFRASTRUCTURE.mbx.md` for
  the full helper inventory — this entry only documents the current, as-shipped behavior
  (feature-gated, workspace-internal consumers today) and takes no position on whether it
  should be promoted to documented public API for out-of-workspace downstream consumers.

### Proptest

- **`FileFailurePersistence` warning** — proptest can't find `lib.rs` from the `tests/`
  context; suppress with `ProptestConfig { failure_persistence: None, .. }` inside each
  `proptest!` block.
- **Async methods in proptest** — use `tokio::runtime::Runtime::new().unwrap().block_on(...)`
  to drive async calls synchronously inside proptest closures. Each closure must create its
  own `Runtime`.
- **`DaemonState` fixture** — requires `ImageStore::new(tmp.join("images"))` + a `data_dir`
  path; calls `save_to_disk` on every mutation (~256 JSON writes per proptest run). Use a named
  `TempDir` so it stays alive for the closure.
- **`CgroupManager::create()` runs `create_dir_all` before bounds checks** — proptest cgroup
  bound tests need a real cgroup2 mount and root. Gate with `#[cfg(target_os = "linux")]` and
  run under `just test-integration`.

## Macros and Doctests

- **`as_any!` macro uses `crate::domain::AsAny`** — `crate` resolves at the call site
  (minibox), not the defining crate (minibox-macros). Suppress `crate_in_macro_def` with
  `#[allow(clippy::crate_in_macro_def)]`; do not change to `$crate`.
- **`adapt!` requires `new() -> Self`** — `adapt!` calls `default_new!` which implements
  `Default` via `Self::new()`. Adapters whose `new()` returns `Result<Self>` must use
  `as_any!` only.
- **Private fn doctests** — mark with ` ```ignore ` (not `no_run`); private functions are
  inaccessible in doctest context and will fail to compile.

## Protocol (`protocol.rs` / `daemon/handler/`)

- **Single `DaemonRequest` definition** — canonical source is
  `crates/minibox-core/src/protocol.rs`. `minibox` re-exports it. Wire format snapshot tests
  pin serialization; add a snapshot test when adding a field.
- **`HandlerDependencies` construction sites** — Adding fields requires updating the four normal
  dependency builders counted by the architecture guard (native, gke, smolvm, krun) plus the
  delegated Colima builder in `macbox`. The feature-gated VZ path is separate: it bypasses normal
  handler dependency construction and starts before the Tokio runtime.
- **`handle_run` param chain** — Adding a parameter requires updating in order:
  `daemon/server.rs` dispatch → `handle_run` → `handle_run_streaming` → `run_inner_capture` →
  `run_inner`. All five sites must change together.
- **`#[serde(default)]` for backward-compatible additions** — New fields on `DaemonRequest`
  variants must use `#[serde(default)]` so existing clients that omit the field continue to
  work.
- **Build protocol path** — `mbx build` sends `DaemonRequest::Build`; the handler streams
  `BuildOutput` and then exactly one terminal `BuildComplete` or error. Conformance coverage
  lives in `minibox-testsuite/src/build_capability.rs`, and the protocol drift surface must be
  updated with the request shape. The `build_handler_tests` module is currently a TODO in
  `handler/image.rs` pending mock infrastructure, so do not cite handler unit tests as
  build coverage today.
- **Silent channel-send discards are a bug** — never `let _ = tx.send(...).await`. Use
  `if tx.send(...).await.is_err() { warn!(...) }` so dropped connections are observable.
- **Stale rust-analyzer diagnostics** — use `cargo check -p <crate>` as source of truth, not
  the IDE error count.
- **Linux-only clippy lints** — `#![cfg(target_os = "linux")]` files are invisible to macOS
  clippy. Lints like `clone_on_copy` only surface on Linux CI runners.
- **Linux-only cfg-gated imports** — manually verify all `use` statements in Linux-only modules
  (`cgroup_tests.rs`, `bridge.rs`, etc.) — the macOS compiler won't catch missing imports.

## Adapters (`MINIBOX_ADAPTER`)

Selection logic is centralized in `crates/minibox-core/src/adapter_registry.rs`; read that
file's module doc for the authoritative flow. Summary, grounded in the current code:

- **Valid values** (`adapter_registry::VALID_ADAPTERS`): `native`, `gke`, `colima`, `smolvm`,
  `krun`, and feature-gated `vz`. `native`/`gke` are compiled only on Linux; the normal Unix
  VM adapters are available according to their platform gates; VZ is experimental — the guest
  boots through firmware, GRUB, kernel, and initramfs to a virtiofs-mounted root on macOS
  26.x via the EFI path (see the VZ boot triage entry below), but remains opt-in and
  unverified for full agent traffic. See per-adapter descriptions in
  `adapter_registry::all_adapters()`.
- **VZ boot triage** — the EFI boot path (`crates/macbox/src/vz/boot.rs`, `vm.rs`) diagnoses
  which stage failed by what the serial console shows, not by the generic `code=1` the
  framework returns for almost any failure below it. `wait_for_running` appends a remediation
  trailer naming the three likeliest causes whenever the completion handler's error contains
  `"code=1"`; `EfiBootAssets::check_boot_assets()` catches a missing/mismatched ESP before the
  VM ever starts. Use this table to go from symptom to cause once a VM is actually running:

  | Symptom (serial console)                     | Cause                                                  |
  | ---------------------------------------------- | -------------------------------------------------------- |
  | No output at all, `code=1` at start            | Entitlement / start refused before firmware ran — run `just sign-vz`. |
  | Firmware banner, then "no bootable device"     | ESP layout wrong; `BOOTAA64.EFI` not at the expected path — rebuild with `just build-vm-image --force`. |
  | GRUB prompt or `error: file not found`         | `grub.cfg` paths or the kernel/initrd are missing from the ESP — rebuild the image. |
  | Kernel panic, `VFS: Unable to mount root fs`   | `minibox-rootfs` virtiofs tag absent or kernel cmdline drift. |
  | Boots, agent unreachable on vsock              | Guest init changed; not a boot-loader problem — check `minibox-agent` inside the image. |
- **Unset `MINIBOX_ADAPTER`** — `adapter_from_env()` probes for the `smolvm` binary on PATH
  (`smolvm --version`). If found, uses `smolvm` (`DEFAULT_ADAPTER_SUITE`). If absent, silently
  falls back to `FALLBACK_ADAPTER_SUITE`: `native` on Linux, `krun` on macOS/other.
- **Explicit `MINIBOX_ADAPTER=<value>`** — disables the fallback entirely. The value is parsed
  via `parse_adapter()`; there is no silent substitution once the env var is set.
- **Unrecognized value** (not in `VALID_ADAPTERS`) — hard error at daemon startup:
  `AdapterSelectionError` with message `"unknown MINIBOX_ADAPTER value ..."`, listing valid
  options.
- **Known but platform-unavailable value** (e.g. `MINIBOX_ADAPTER=native` on a macOS build) —
  also a hard error, message `"... is known but not available in this build"`, distinct from
  the unknown-value error text (both are asserted by name in
  `adapter_registry::tests::adapter_selection_error_unknown_message_format` and
  `unavailable_adapter_error_message_says_not_available`).
- **`native` without root** — parsing succeeds because `native` is a known Linux adapter, but
  daemon startup emits a warning and then rejects the suite unless UID is 0. Namespace,
  overlay, and cgroup setup therefore never starts in a non-root native daemon.
- See `docs/core/FEATURE_MATRIX.mbx.md` for the full per-adapter capability matrix and
  `docs/core/ARCHITECTURE.mbx.md` for the adapter trait/composition overview.

### Migration pointer for removed docs

Several one-off design/plan documents were deleted or consolidated during doc cleanups
(`8377af53` pruned `docs/superpowers/plans/*`, `1d3a3579` archived stale plan statuses,
and `109a9683` removed the then-current `docs/notes/` content; new notes have since been
added there, and plans/specs now live in `docs/plans/` and `docs/specs/`). The flat
`docs/*.md` files that used to hold canonical reference content were moved to
`docs/core/*.mbx.md`; a few flat stubs such as `docs/FEATURE_MATRIX.md` survive as
one-line pointers to their `docs/core/` replacement. If a link or search result points at
an old flat `docs/<NAME>.md` path or a `docs/superpowers/...` path that 404s, the canonical
replacement is almost always the matching `docs/core/<NAME>.mbx.md` file. Start from the
"Read First" list in `AGENTS.md` for the current canonical doc set — `CLAUDE.md` is only a
pointer to `AGENTS.md`.

## macbox

- **Package versus binary name** — the package is `minibox-cli` and its binary is `mbx`.
  The `macbox` crate was never named `mbx`; references to an `mbx` package are stale.
- **VZ guest init files** — `crates/macbox/src/vz/agent_init.rs` was removed. `cargo xtask
  build-vm-image` now generates the guest init files in `xtask/src/vm_image.rs`, while
  `minibox_core::vm_boot::KERNEL_RELEASE` remains the shared module-path contract between the
  image builder and guest init. Do not look for the old `agent_init` module.

## Container Init (`filesystem.rs` / `process.rs`)

- **Pipe fds across `clone()`** — both parent and child get copies of any `OwnedFd` after
  clone. Use `std::mem::forget` on fds before the clone call, then manage raw fds manually.
  Child: `dup2` write end into stdout/stderr, then close both raw fds. Parent: drop write end
  after clone, keep read end for output streaming.
- **`pivot_root` requires `MS_PRIVATE` first** — after `CLONE_NEWNS` the child inherits shared
  mount propagation; `pivot_root` fails EINVAL unless you call
  `mount("", "/", MS_REC|MS_PRIVATE)` before the bind-mount.
- **`close_extra_fds` uses `close_range(2)` fast path** — tries syscall first (kernel 5.9+).
  Falls back to `/proc/self/fd` iteration which must collect FD numbers into a `Vec` before
  closing (iterating and closing in the loop would close `ReadDir`'s own FD). The behavioral
  test `close_extra_fds_closes_fds_above_stderr_and_keeps_stdio` pins the real descriptor
  table; do not replace it with source-text matching.
- **`no_new_privs` is set by the mount filter** — `child_init` installs the mount-immutability
  seccomp filter before exec; that filter sets `PR_SET_NO_NEW_PRIVS`, so a separate
  no-new-privs call is not required on this path.
- **Absolute symlink rewrite in `layer.rs`** — `strip_prefix("/")` gives a path relative to
  the container root, not the symlink's directory. Use `relative_path(entry_dir, abs_target)`
  to get the correct relative target; otherwise busybox applet symlinks break.
- **Tar root entries** — `"."` and `"./"` entries must be skipped before path validation;
  `Path::join("./")` normalizes away the CurDir component, causing a false path-escape error.
- **`child_init` uses `execve` not `execvp`** — `execvp` inherits the daemon's host env.
  `child_init` calls `execve` with an explicit `envp` from `config.env`. Do not revert to
  `execvp`.

## Cgroup v2 (`cgroups.rs`)

- `io.max` requires `MAJOR:MINOR` of a real block device — Colima VM uses virtio (`vda` =
  253:0). Use `find_first_block_device()` (reads `/sys/block/*/dev`) rather than hardcoding.
- PID 0 is silently accepted by kernel 6.8 but is never valid — validate before writing to
  `cgroup.procs`.
- A cgroup cannot have both processes AND children (v2 "no internal process" rule). Tests run
  inside `minibox-test-slice/runner-leaf` via `cargo xtask test cgroup`.
