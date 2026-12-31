---
title: mbx-TEST_INFRASTRUCTURE
doctype: TEST_INFRASTRUCTURE
project: mbx
status: active
created: 2026-05-06
updated: 2026-12-29
sources:
  - crates/minibox
  - crates/minibox-core
  - crates/minibox-domain
  - crates/miniboxd
  - crates/mbx
  - crates/macbox
  - crates/minibox-testsuite
  - crates/smolbox
  - crates/winbox
  - crates/minibox-macros
  - crates/minibox-crux-plugin
  - crates/minibox-bench
  - crates/minibox-tui
  - crates/mcp
  - crates/ail
  - xtask/schema/cli.schema.json
  - .github/workflows
generated: 2026-09-16
---

# Test Infrastructure Report

> Verified 2026-12-12 against `45151623`: `ci.yml` now checks out with `fetch-depth: 0` so the
> docs-staleness audit runs on full history in CI; the gate set itself is unchanged.
> Updated 2026-12-13 against `3de817cf`: self-hosted e2e jobs (`test-e2e`, `test-integration`,
> `test-protocol-e2e-linux`) are gated on `vars.ENABLE_SELFHOSTED_E2E` while the runner is
> decommissioned; `ci-ok` treats them as skipped.
> Re-verified 2026-12-22 against `a1ebf424`: added five inline allocator tests in
> `minibox-core::uid_range` and one inline regression test for post-spawn run cleanup; no suite
> or workflow change.
> Re-checked 2026-12-22 for #116: CI now has an all-targets Linux compile check and a handler
> coverage gate (`cargo xtask coverage-check`, 80% threshold).
>
> Re-checked 2026-12-23 for #521: cgroup isolation tests now check the move-back cgroup
> before moving the test process and skip with a clear harness requirement under raw
> `cargo test`; no suite or workflow change.
> Re-checked 2026-12-22 for #590: added four inline `atomic_file` tests in
> `minibox-core`; no suite or workflow change.
>
> Re-checked 2026-12-23 for #590: `atomic_file` now uses std `OpenOptions` and `rename` instead of `tempfile`, so isolated feature builds (`fuzzing`) compile without `test-utils`.
>
> Re-checked 2026-12-29 for #630 review: The atomic-write conformance test in `daemon_conformance_boundaries.rs` now asserts the directory listing is exactly `["state.json"]`, proving no temp file is left behind.

> Generated 2026-04-27 from automated codebase analysis.
> Updated 2026-05-07: macOS nextest cross-platform count updated (506, was ~760).
> Updated 2026-06-14: macOS nextest count updated to 789 (789 passed, 1 skipped). minibox
> integration test file count updated to 54. minibox-testsuite and smolbox crates added to
> the crate table.
> Updated 2026-07-25: integration test file counts corrected against current
> crates/*/tests/ contents (minibox 54->56, minibox-core 7->10, miniboxd 6->13,
> mbx 2->3, smolbox 0->2, winbox 0->1). Per-crate/category test-count estimates
> not re-derived — file counts only.
> Updated 2026-11-06: integration test file counts refreshed again (minibox 58,
> minibox-core 13, miniboxd 15, minibox-cli 4, minibox-macros 1; 102 total).
> Annotation tallies updated to ~1,100 integration / ~1,660 inline.
> Updated 2026-12-01: the workflow inventory now includes `ci-runner-supervisor.yml`;
> `mbx` CLI conformance resolves its binary with `cargo_bin_cmd!` so it runs under
> nextest, and build-capability conformance is tracked in
> `crates/minibox-testsuite/src/build_capability.rs`.
>
> Re-checked 2026-12-29 for #629: a test-only change in `crates/miniboxd` (an unused `mut` removed from `sandbox_concurrent_runs_isolated`); no runtime, crate, or tier changes.
>
> Re-checked 2026-12-29 for #629: CI now compiles test targets with `--all-features`, and the nightly coverage job installs `cargo-nextest` alongside `cargo-llvm-cov`.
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

> Re-checked 2026-12-30 for the minibox-cni fold-in: CNI code moved into `minibox-core` and `minibox` (`adapters::cni`); no runtime, crate-tier, or support changes.

> Re-checked 2026-12-31 for #635: the push config-blob regression test now commits its image under the full registry ref; test-only change in `crates/minibox`, no runtime, crate, or tier changes.

## Test Counts

| Location                                  | Tests (est.) |
| ----------------------------------------- | ------------ |
| Integration test files (`crates/*/tests/*.rs`) | 102 files / ~1,100 annotations |
| Inline (`#[cfg(test)]` in `src/`)              | ~1,660 annotations            |
| **Source annotations**                         | **more than 2,700**            |

These are source-level annotations, not a single-platform executed-test count. Linux-only,
feature-gated, ignored, and root-required tests are selected by dedicated suites.

---

## Tests by Crate

| Crate              | Integration files | Integration tests | Inline tests |
| ------------------ | ----------------- | ----------------- | ------------ |
| minibox            | 58                | ~479              | ~255         |
| minibox-core       | 13                | ~126              | ~285         |
| miniboxd           | 15                | ~72               | ~24          |
| minibox-cli        | 4                 | ~32               | ~96          |
| macbox             | 5                 | ~30               | ~63          |
| minibox-testsuite  | 0                 | 0                 | ~24          |
| smolbox            | 2                 | 0                 | ~3           |
| winbox             | 1                 | 0                 | ~5           |
| minibox-macros     | 1                 | 0                 | 0            |
| minibox-domain     | inline            | —                 | included     |
| minibox-crux-plugin| integration       | —                 | included     |
| minibox-mcp        | integration       | —                 | included     |
| minibox-bench      | benches           | —                 | fixture tests|
| minibox-tui        | inline            | —                 | included     |
| ail                | 0                 | 0                 | 0            |
| xtask              | 0                 | 0                 | 0            |

---

## Test Categories

| Category                                     | Tests (est.) | Platform    | Root?  | In CI?      |
| -------------------------------------------- | ------------ | ----------- | ------ | ----------- |
| Unit (inline lib)                            | ~1,660 annotations | any    | no     | yes         |
| Handler + daemon conformance                 | ~209         | any         | no     | partial     |
| minibox-core conformance                     | 126          | any         | no     | yes         |
| Adapter isolation (colima/gke/native/smolvm) | ~66          | varies      | varies | partial     |
| Property tests (proptest)                    | ~46          | any         | no     | yes         |
| Borrow-reasoning fixtures                    | 19           | any         | no     | yes         |
| Security regression                          | ~19          | any         | no     | yes         |
| Cgroup integration                           | 16           | Linux       | yes    | promotion branches |
| Protocol E2E                                 | varies       | any         | no     | promotion branches |
| Full-stack daemon+CLI system                 | 15           | Linux       | yes    | promotion branches |
| Sandbox                                      | ~17          | Linux       | yes    | **no**      |
| CLI subprocess                               | 30           | any         | no     | **no**      |
| krun conformance                             | ~29          | macOS/Linux | no     | yes         |
| Protocol evolution                           | 11           | any         | no     | yes         |

Version-ordering behavior is covered by inline unit tests in
`crates/mbx/src/commands/upgrade.rs` (equal versions, local-newer, rc -> release,
release -> rc, `+build` metadata, unparseable input) together with the `xtask`
bump/changelog and CNI spec-version suites, so `cargo xtask test unit` exercises
the semver rules on any platform.

---

## CI Workflows

CI responsibilities are listed by workflow name rather than a hard-coded count:

| Workflow              | Trigger                                          | Key jobs                                                                                                                                                   |
| --------------------- | ------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ci.yml`, `merge.yml` | Main CI, PR, and push/merge-group gates; clippy, unit, e2e, docs, audit, deny, machete, actionlint, and the `promote-staging`/`promote-release` promotions |
| `macos.yml` | macOS formatting |
| `conformance.yml` | conformance, property, krun, CLI, borrow, quickcheck |
| `stability-gates.yml` | doc-sync, adapter/no-unwrap/compile, stale names, construction-site count |
| `protocol-drift.yml` | protocol hash and variant drift |
| `ci-runner-supervisor.yml` | hourly schedule + manual dispatch; supervises the self-hosted runner via `ops/ci-runner/supervisor.sh` |
| `nightly.yml` | scheduled audits, handler `coverage-check`, all-features, shuttle, turmoil, archive tests, bench baselines |
| `release.yml`, `publish-mbx.yml` | release and CLI publishing |
| `pages.yml` | publishes `site/` to GitHub Pages |
| `summary.yml` | issue summary automation |

`pr.yml`, `rust-clippy.yml`, `protocol-sites.yml`, `promote.yml`, and
`context-snapshot.yml` no longer exist; their responsibilities now live in the
workflows listed above. Handler function coverage is a `nightly.yml` job
(`coverage-check`, `continue-on-error`), not a per-push gate.

---

## CI Coverage Gaps

### Not tested in any CI workflow

| Test category    | Command                             | Tests missed                     |
| ---------------- | ----------------------------------- | -------------------------------- |
| Sandbox tests    | `cargo xtask test sandbox`          | ~17 sandbox tests                |
| CLI subprocess   | `just test-cli-subprocess`          | 30 CLI e2e tests                 |

`crates/mbx/tests/conformance_cli.rs` is separate from the daemon-backed subprocess suite:
it uses `assert_cmd::cargo::cargo_bin_cmd!("mbx")` and runs in the normal nextest flow.
Build-capability conformance coverage is `crates/minibox-testsuite/src/build_capability.rs`;
the incomplete build handler unit-test module is a TODO in `handler/image.rs`.

---

## xtask Commands

| Command                 | What                                                     |
| ----------------------- | -------------------------------------------------------- |
| `verify`                | read-only fmt/check/clippy + borrow fixtures + docs-lint |
| `borrow-fixtures`       | standalone Rust borrow must-pass/must-fail fixtures      |
| `pre-commit`            | conditional fmt/restage + clippy/architecture + docs/date checks |
| `prepush`               | musl-check + release build/library tests + conformance   |
| `test unit`             | workspace library tests                                  |
| `test conformance`      | commit/build/push/report conformance suite               |
| `test krun-conformance` | krun-specific conformance                                |
| `test property`         | proptest suites                                          |
| `test integration`      | cgroup tests (Linux+root)                                |
| `test e2e-image-build`  | Dockerfile build -> push -> pull round trip (in-process registry, mock runtime, any platform) |
| `test e2e-image-thirdparty` | third-party image round trip (redis; chroma/ollama/home-assistant with `E2E_THIRDPARTY_LARGE=1`; network) |
| `test system-suite`     | daemon+CLI e2e (Linux+root)                              |
| `test sandbox`          | sandbox tests (Linux+root)                               |
| `coverage-check`        | handler module function coverage >= 80% gate             |
| `architecture`          | dependency-ring and canonical-owner guard                |
| `musl-check`            | release cross-build for Linux musl targets               |
| `bench`                 | criterion benchmarks in crates/minibox-bench (8 targets) |
| `check stale-names`     | audit workspace for banned old crate/binary names        |
| `check removal-audit <name>` | residual-reference audit after deleting a crate/module/dependency |
| `nuke-test-state`       | kill orphans, unmount overlays, clean cgroups            |

---

## Test Helpers

**`minibox::testing`** (behind `test-utils` feature):

- `mocks/` — MockRegistry, MockFilesystem, MockLimiter, MockRuntime,
  MockNetwork, MockExecRuntime, MockImagePusher, MockContainerCommitter,
  MockImageBuilder
- `fixtures/` — ContainerFixture, ImageFixture, BuildContextFixture,
  PushTargetFixture, UpperDirFixture
- `helpers/` — `create_test_deps_with_dir`, GC helpers, daemon helpers
- `backend/` — BackendCapability, BackendDescriptor (conformance)

**Image round-trip e2e** (`crates/minibox/tests/`, feature `registry`):

- `common/mem_registry.rs` — `MemRegistry`, an in-process axum OCI registry bound to
  `127.0.0.1:0`; aborted on drop. No docker, no fixed port.
- `image_build_roundtrip_e2e.rs` — Dockerfile-driven build -> push -> pull -> digest equality.
- `image_thirdparty_e2e.rs` — `#[ignore]`d; rebuilds redis (default), chroma, ollama, home-assistant from
  `e2e-images/<name>/`.
- The runtime and filesystem are mocks, so `RUN` steps and running the pulled image are not
  exercised; that needs a real adapter (smolvm, krun, or native with root).

**`minibox-core::adapters`** (behind `test-utils`):

- `mocks.rs` — canonical cross-platform mock adapters; `minibox::testing::mocks` re-exports them
- `test_fixtures.rs` — shared fixtures
- `conformance.rs` — conformance harness
