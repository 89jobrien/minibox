---
title: mbx-XTASK_CLI
doctype: XTASK_CLI
project: mbx
status: active
created: 2026-07-25
updated: 2026-12-29
sources:
  - xtask/src/main.rs
  - xtask/schema/cli.schema.json
  - xtask/src/context.rs
  - xtask/src/context/model.rs
  - xtask/src/context/collect.rs
  - xtask/src/context/manifest.rs
  - xtask/src/context/test_inventory.rs
  - xtask/src/context/output.rs
  - xtask/context.toml
generated: 2026-09-16
---

# xtask CLI Reference

Last updated: 2026-12-30

> Re-checked 2026-12-29 for #590: `context/output.rs`'s `atomic_write` now delegates to
> `minibox_core::atomic_file::write_atomic` instead of `tempfile::NamedTempFile`; CLI
> subcommands and output files are unchanged, only the durability and cleanup path differs.
> Leftover-temp detection in `context/output.rs` now matches the `.tmp` suffix
> (`ends_with`) rather than any name containing `.tmp`, so files such as `a.tmp.json`
> are no longer misclassified as stale temp files.

Full command surface of `cargo xtask`, rendered from `xtask/schema/cli.schema.json`
(the machine-readable source of truth — regenerate this doc by hand alongside the
schema when `xtask/src/main.rs`'s match arms change). Every entry below is verified
directly against the current `main()` dispatcher in `xtask/src/main.rs`.

Four entries — `capabilities`, `available`, `lint-paths`, and `musl-check` — exist as
top-level match arms but are **not** listed in `cargo xtask`'s own `print_help()`
output. They're documented here for completeness but are effectively undiscoverable
from `--help`.

---

## Subcommand groups

### `test <suite>`

Bare `cargo xtask test` prints the suite list and exits 0.

| Suite | Notes |
|---|---|
| `unit` | Workspace `--lib` tests plus the `minibox-testsuite` zero-test guard; separate from conformance/property suites |
| `conformance` | Commit+build+push conformance suite + reports |
| `krun-conformance` | krun adapter conformance (HVF/KVM) |
| `turmoil` | Turmoil network simulation tests |
| `shuttle` | Shuttle concurrency tests |
| `property` | Property-based tests (proptest) |
| `quickcheck` | Quickcheck property tests |
| `integration` | cgroup + integration tests (Linux, root) |
| `e2e` | Protocol e2e tests, any platform |
| `e2e-image-build` | Dockerfile-driven build -> push -> pull round trip against an in-process registry; hermetic (mock runtime), no docker, any platform |
| `e2e-image-thirdparty` | Third-party image round trip (redis; chroma, ollama and home-assistant with `E2E_THIRDPARTY_LARGE=1`); needs network, no docker |
| `system-suite` / `e2e-suite` | Full-stack system tests (Linux, root) — both names dispatch identically |
| `sandbox` | Sandbox contract tests (Linux, root) |
| `gke-profile` | GKE profile unit tests |
| `gke-adapter` | GKE adapter integration tests |
| `cgroup` | Alias reaching `cgroup_tests::run_cgroup_tests` directly (not in the printed suite list) |

Deprecated aliases (each prints a one-time deprecation note, then dispatches to the
equivalent `test <suite>` call): `test-unit`, `test-conformance`, `test-krun-conformance`,
`test-turmoil`, `test-shuttle`, `test-property`, `test-quickcheck`, `test-integration`,
`test-e2e`, `test-system-suite`, `test-e2e-suite`, `test-sandbox`, `test-gke-profile`,
`test-gke-adapter`.

### `check <target> [flags...]`

Bare `cargo xtask check` prints the target list.

| Target | Flags | Notes |
|---|---|---|
| `stale-names` | — | Audit for banned old crate/binary names |
| `removal-audit <name>` | — | Grep tracked `.rs`/`.toml`/`.md` files plus `cargo tree -i <name>` for residual references after deleting a crate/module/dependency. Markdown hits are reported but excluded from the failure count. On-demand only, not wired into `verify`. |
| `protocol-drift` | `--update` `--warn-only` `--hook` `--sarif <path>` | Verify core contract hashes against `xtask/protocol-drift.lock`. `--update` writes new hashes instead of comparing. `--hook` reads a Claude Code PostToolUse hook JSON payload from stdin and only checks if the edited file is a tracked surface. |
| `protocol-sites` | `[<file>]` `--expected N` `--warn-only` | Verify `HandlerDependencies` construction-site count. Default file: `crates/miniboxd/src/main.rs`. Default expected: `4`. |
| `protocol-variants` | — | Scan for `DaemonRequest`/`DaemonResponse` variants with no handler sites |
| `adapter-coverage` | — | Verify each adapter has integration test files |
| `no-unwrap` | `--strict` | Scan production code for `.unwrap()`. Without `--strict`, prints a warning and exits 0; with it, exits non-zero on any hit. |
| `repo-clean` | — | Warn (non-fatal) if generated artifacts are tracked by git |

Deprecated aliases: `check-stale-names`, `check-protocol-drift`, `check-protocol-sites`,
`check-adapter-coverage`, `check-no-unwrap`, `check-repo-clean`.

### `docs <action> [flags...]`

Bare `cargo xtask docs` prints the action list.

| Action | Flags | Notes |
|---|---|---|
| `audit` | `--full` `--strict` `--stale` | Audit `docs/core/` facts against code. `--full` also rewrites the tracked `xtask/docs-audit-report.json`; `--strict` only affects Quick mode (the default when `--full` is absent). `--stale` prints the git-derived `StalenessReport` as JSON on stdout and takes precedence over `--full`/`--strict`. |
| `lint` | `--sarif <path>` | Validate frontmatter + status values and the doc provenance contract (no `source_sha`, well-formed `regenerated_from`) for every `.md` file under `docs/` (recursive). |
| `update-date` | — | Rewrite the Last-updated stamp in `FEATURE_MATRIX.mbx.md`. |
| `sync-adapters` | — | Idempotently regenerate only the marked adapter-suite and capability blocks from `xtask/context.toml`. |

Deprecated aliases: `docs-audit`, `lint-docs`, `update-feature-matrix-date`.

### `capabilities verify`

Not a flag-taking group — `verify` is the only accepted action. Anything else prints
the one-line usage plus the action list and exits 0.

| Action | Notes |
|---|---|
| `verify` | Probe the running backend and fail on drift between observed adapter capabilities and the documented matrix. |

### `info <target> [flags...]`

Bare `cargo xtask info` prints the target list.

| Target | Flags | Notes |
|---|---|---|
| `metrics` | `--save` | Aggregate crate count, test count, source lines. `--save` persists the snapshot to disk. |
| `context` | `--save` `--strict` `--validate-all` `--record-capabilities` `--evidence-dir <path>` | Emit the evidence-ledger context snapshot v3; persistence and validation policy are explicit. |
| `changes` | `[<base-ref>]` | Classify changed paths; emits GitHub Actions step outputs. Default base ref: `HEAD^`. |

Deprecated aliases: `collect-metrics`, `context`, `detect-changes`.

#### Context snapshot v3

`cargo xtask info context` emits one formatted JSON document on stdout. Snapshot v3 replaces snapshot v2 rather than extending its ambiguous summary fields. The top-level sections are `identity`, `environment`, `workspace`, `adapters`, `tests`, `context_map`, `evidence`, and `diagnostics`.

Options:

- `--save` validates first, then atomically replaces `artifacts/context/snapshot.json`, appends one compact v3 record to `history.jsonl`, and persists only exact-key current profile evidence. Without this flag the command is read-only.
- `--strict` applies the required native-profile threshold. JSON is emitted before a strict validation error produces a nonzero exit.
- `--validate-all` attempts every profile declared in `xtask/context.toml`. By itself it reports failures in JSON and exits zero.
- `--validate-all --strict` requires current validated evidence for every profile marked `required_in_ci`; optional profile failures remain diagnostics.
- `--record-capabilities` runs the `conformance_commit`, `conformance_build`, and `conformance_push` nextest targets with `MINIBOX_CAPABILITY_EVIDENCE_DIR` set to the current evidence key's directory, then reads the records. Non-blocking: a failing or missing record leaves the capability unvalidated, and the run's exit status is reported on stderr only.
- `--evidence-dir <path>` imports CI profile evidence. Exact-key records can satisfy required profiles; stale records remain visible for diagnostics but contribute no executable tests.

`cargo xtask docs sync-adapters` idempotently rewrites only the explicitly marked adapter-suite and capability tables in `docs/core/FEATURE_MATRIX.mbx.md` from `xtask/context.toml`.

##### Evidence and validation semantics

Facts carry separate `declared`, `observed`, and `validation` values. `declared` records policy or manifest intent, `observed` records runtime or source evidence, and `validation.state` distinguishes `match`, `mismatch`, `declared_only`, `observed_only`, and `unavailable`. Missing observations are never silently converted to empty strings, zero tests, or successful validation.

The repository identity includes the full commit, branch, changed paths, and a dirty-worktree fingerprint. The fingerprint covers tracked and untracked changed-path state and changed content while excluding ignored files and content outside the repository.

Profile cache freshness requires an exact match across commit, dirty-worktree fingerprint, manifest SHA-256, target triple, sorted feature set, default-feature mode, Cargo version, rustc version, and cargo-nextest version. A complete match is current evidence. Any mismatch is stale evidence. A profile with `unavailable` status is not equivalent to a validated profile containing zero tests.

Executable tests are listed per named target/profile from cargo-nextest JSON. Cross-profile counts deduplicate stable package/binary/test identities. Static Rust declarations remain separate because `#[cfg]`, target selection, required features, and macro expansion can change executable inventory.

##### Migration from v2

Machine consumers must branch on `snapshot_version` and replace their v2 field access:

| Removed v2 field | v3 replacement |
|---|---|
| top-level `commit`, `branch`, `timestamp` | `identity` plus `environment.generated_at` |
| `crates` and `crates[].deps` | `workspace.packages` and typed `dependencies` |
| `tests.total` and per-crate `test_count` | `tests.profiles` plus `validated_unique_tests` |
| `ci_workflows` and `recent_commits` | Removed; they were not validated context evidence |
| `context_map.crate_assignments` | `context_map.crates` |
| `context_map.file_assignments` | `context_map.files` and `changed_files` |
| `context_map.task_slices` | `context_map.collector_tasks` with executed statuses and evidence IDs |

The v3 schema rejects the removed `crate_assignments`, `file_assignments`, and `task_slices` fields and unknown object properties.

---

## Quality gates

| Command | Mutates files? | Description |
|---|---|---|
| `verify` | No | fmt check, workspace check, targeted clippy, architecture guard, borrow fixtures, docs lint, quick docs audit, and derived docs staleness (`enforce_staleness`, hard-fails on any stale doc). Checkpointed. |
| `lint` | No | fmt check, targeted clippy (`minibox`, domain, macros, CLI, core, macbox, miniboxd, winbox, ail), workspace check, and architecture guard. Checkpointed. |
| `fix` | **Yes** | `cargo fmt --all`, re-stage, version bump, `clippy --fix --allow-dirty --allow-staged`, re-stage again. Only runs the mutating steps if Rust files are currently staged. |
| `pre-commit` | **Yes, conditionally** | Always runs targeted clippy and the architecture guard. With staged Rust, also runs `cargo fmt --all` and re-stages tracked `.rs` changes. Conditionally runs agentlint/actionlint; always lints docs, refreshes the FEATURE_MATRIX date, and warns on tracked generated artifacts. No release build or conformance. |
| `prepush` | No | If Rust is in the push range: starts with `musl-check`, then release build (`miniboxd`, `minibox-core`, `minibox-cli`, `minibox`, `minibox-macros`), release library nextest, and conformance. `SKIP_PHASE_2=1` only skips conformance locally. |
| `musl-check` | No | Cross-build `miniboxd` and `minibox-cli` for `x86_64-unknown-linux-musl`; warns/skips when prerequisites are absent unless `MINIBOX_REQUIRE_MUSL_CHECK=1`. |
| `agentlint [--all]` | No | Lint agent config files (`.claude/`, `.codex/`, `.agents/`, `.cursor/`). Without `--all`, only staged files are linted. |
| `coverage [--open] [--lcov-only] [--html-only]` | No | Generate a coverage report; `--open` opens the HTML report afterward. |
| `coverage-check` | No | Handler module function coverage gate. |
| `architecture` | No | Enforce dependency rings and canonical type ownership. |

---

## Build / VM

| Command | Flags | Description |
|---|---|---|
| `build-test-image` | `--force` | Cross-compile the test binaries and package an OCI tarball for VM-based testing. `--force` rebuilds even if a cached image exists. |
| `setup-test-vm` | `--force` | Build/refresh a persistent smolvm VM with a Rust toolchain (macOS-side testing). |
| `test-in-vm` | `--skip-build` `--keep` `--smolfile <path>` | Dual-backend (native minibox + smolvm) test run inside a VM. `--keep` skips teardown. Not listed in `print_help()`. |
| `e2e-local` | — | macOS smoke test: build `mbx`, then pull, run, and exec against the local daemon. |
| `test-linux` | — | Cross-compile (zigbuild) + build a CPIO initramfs + run tests inside a smolvm QEMU VM. All configuration comes from `XConfig::load`, not flags. |

---

## Cleanup

| Command | Description |
|---|---|
| `clean-artifacts` | Remove non-critical build outputs. |
| `nuke-test-state` | Kill orphaned test processes, unmount leaked overlay mounts, clean stale cgroups/temp state. |

---

## CI / promotion

| Command | Flags | Description |
|---|---|---|
| `bump` | `[patch\|minor\|major]` (default `patch`), `--changelog` | Bump the workspace version; optionally promote release fragments into the changelog. |
| `preflight` | — | Verify required tools are on PATH (`cargo`, `cargo-nextest`, `gh`). |
| `doctor` | — | Full preflight diagnostics — same underlying probe as `mbx doctor`. |
| `promote` | `--from <tier>` `--to <tier>` `--dry-run` `--skip-ci-check` | Cascade-merge one stability tier into the next (`develop -> staging -> release -> main`); `--skip-ci-check` bypasses the source-branch status gate. |
| `ci-watch` | `--branch <name>` | Watch the most recent GitHub Actions run with job-level detail; defaults to the current branch. |
| `daily-orchestration` | `--ci` `--dry-run` | Run the daily maintenance orchestration pass. Unlike most xtask parsers, unrecognized flags here cause a hard usage error rather than a warning. |
| `council` | `--base <ref>` (default `main`) `--mode core\|extended` (default `core`) `--no-synthesis` `--prod` | Run devloop council analysis against a base ref. |

---

## Misc standalone

| Command | Flags | Description |
|---|---|---|
| `bench` | `--skip-bench` `--check` `--save-baseline` `--threshold <pct>` (default `15.0`) `--env <label>` (default `local`) | Run Criterion benchmarks, save results to `bench/results/`. `--check` compares against a saved baseline instead of running+saving. Unrecognized flags print a warning and are ignored (not a hard error). |
| `profile <mode>` | `--duration <t>` (default `30s`) `--attach <pid\|name>` `--adapter <name>` `--output <dir>` (default `bench/profiles`) | Capture an Apple Instruments (`xctrace`) recording of the daemon into `bench/profiles/`. See [Profiling](#profiling) below. macOS only. |
| `fuzz` | — | Run libFuzzer protocol targets. |
| `demo` | `--adapter <name>` (default `smolvm`) `--filter <name>` `--strict` | Run showcase scenarios, optionally filtered; strict mode propagates failures. |
| `borrow-fixtures` | — | Run borrow-reasoning must-pass/must-fail fixtures. |
| `clippy-sarif` | `[<path>]` (default `clippy.sarif`) | Run clippy and write results as a SARIF report. |
| `run-cgroup-tests` | — | cgroup v2 integration tests (Linux, root). |
| `clean-artifacts` | — | See Cleanup above. |
| `nuke-test-state` | — | See Cleanup above. |
| `cas-add` | `<file>` `--ref <name>` | Add a file to the content-addressed overlay store, with an optional named reference. |
| `cas-check` | — | Verify overlay refs match their CAS objects. |
| `run` | `<script> [args...]` | Run `scripts/<script>.nu`, forwarding remaining args. Errors with the available script list if not found. |
| `lint-paths` *(undocumented)* | — | Lint path-handling code. Not listed in `print_help()`. |
| `available` *(undocumented)* | — | Check whether the xtask binary itself is available/buildable. Not listed in `print_help()`. |

---

## Profiling

`cargo xtask profile` wraps `xcrun xctrace record` so Instruments captures are a
repeatable, documented step rather than a manual GUI dance. Recordings land in
`bench/profiles/` (already gitignored) and open with:

```bash
open bench/profiles/<recording>.trace
```

**macOS only.** The command compiles on every platform (cross-platform CI is
unaffected) and fails with an actionable message elsewhere, pointing at
`cargo xtask bench` and `just trace`.

| Mode | Template + instruments | Answers |
|---|---|---|
| `cpu` | Time Profiler + Thread State Trace | Where is CPU time going? |
| `mem` | Allocations + Leaks + VM Tracker | Is memory growing, and what is leaking? |
| `latency` | System Trace + System Call Trace, Disk I/O Latency, Filesystem Activity | Where does wall-clock time go during container operations? |
| `native` | System Trace + Virtual Memory Trace, Data Faults, `os_signpost` | What is the host doing underneath? |
| `list` | — | Print every template this machine's Xcode offers |

### Why the target defaults to all processes

On macOS the default adapter suite is `smolvm`, and the `krun`/`smolvm`
backends shell out to an external `smolvm` binary
(`crates/macbox/src/krun/process.rs`). The expensive work happens in a **child
process**, not in `miniboxd` — so attaching to `miniboxd` alone would record an
idle tokio loop. `--all-processes` is therefore the default; pass `--attach
<pid|name>` to narrow it deliberately.

`--adapter <name>` takes the other approach: it *launches* a fresh `miniboxd`
under the profiler with `MINIBOX_ADAPTER` set, because `xctrace` only accepts
`--env` alongside `--launch`. That resolves the release `miniboxd` binary, so run
`cargo xtask prepush` (or a release build) first. It is mutually exclusive with
`--attach`.

Note that the `vz` adapter — the genuinely native Virtualization.framework path,
and the most interesting target for System Trace — sits behind the **non-default
`vz` cargo feature**.

### Signpost markers

`crates/minibox-signpost` emits named `os_signpost` intervals so a trace can
attribute time to operations (`dispatch.run`, `smolvm.machine.start`) rather
than to sampled stacks. Markers currently sit at the daemon request router and
the smolvm machine lifecycle.

Real emission is behind the `macos-signposts` cargo feature, enabled by
default for the workspace crates that use it. It pulls in `apple-log`, which
builds a small Swift bridge, so enabling it adds a Swift toolchain requirement —
hence the opt-in. With the feature off, or on a non-macOS platform, the marker
type is zero-sized and compiles away.

```rust,ignore
// Illustrative only: minibox_signpost is a normal dependency of `minibox` and
// `macbox`, not of the doctest context this block would be compiled in.
let _span = minibox_signpost::span(c"container.create");
```

Names must be `c"..."` literals (Apple requires static storage duration) and a
guard should not be held across an `.await` unless it is ended explicitly —
signpost ids are process-unique, so a correctly ended interval is safe to move
between threads, but an abandoned guard is not.

Record with `native`, which enables the `os_signpost` instrument, then filter
the Points of Interest track on subsystem `io.minibox`.

#### Reading markers without a trace

Markers are emitted on subsystem `io.minibox`, category `performance`, at
`process` scope, so they can be read live without a trace at all:

```bash
log stream --predicate 'subsystem == "io.minibox"' --signpost --level debug
```

Each interval appears as a matched `begin`/`end` pair carrying a `spid`, which
confirms the marker fired and gives the interval length.

#### Known limitation: xctrace may not collect daemon markers

On the machine this was developed against, `xcrun xctrace record` captures
**zero** signpost rows for a fully started `miniboxd` — under `--attach`,
`--launch`, and `--all-processes` alike — while a concurrent probe process is
captured in the same window. The daemon is still instrumented: its pid appears
in the trace TOC with time samples and thread snapshots. The gap is in signpost
collection specifically, not in whether the process is traced.

The trigger has not been isolated. A probe binary that emits one marker and then
idles is collected; the same binary with full daemon startup is not, but that
A/B changed more than one variable, so image startup is a hypothesis rather than
a confirmed cause. Because the markers are provably emitted (use the `log stream`
recipe above), they stay in the code; treat the Points of Interest track as
best-effort for daemon-side markers until this is understood. Bisecting
`run_daemon` startup stage by stage is the experiment that would settle it.

The Phase 1 modes do not depend on this. `cpu`, `mem`, `latency`, and `native`
all capture process behaviour through sampling and system-trace instruments,
which are unaffected.

### Relationship to the other perf tools

| Tool | Use it for |
|---|---|
| `cargo xtask bench` | Criterion microbenchmarks with baselines and regression thresholds |
| `just trace` | `uftrace` function tracing, Linux (cross-compiled, run under Colima) |
| `cargo xtask profile` | Whole-process native behaviour on macOS: VM faults, syscalls, allocations, signposts |

---

## Notes on the schema file

`xtask/schema/cli.schema.json` is a JSON Schema (draft 2020-12) describing this same
command surface as a `oneOf` over one object schema per command, each with a
`command` const and an `args` object matching the flags above. It's hand-maintained
against `xtask/src/main.rs` — there's no build-time generator, so schema and this doc
can drift from source if `main.rs`'s match arms change without a corresponding update
here.
