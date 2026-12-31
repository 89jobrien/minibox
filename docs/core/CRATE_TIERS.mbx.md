---
title: mbx-CRATE_TIERS
doctype: CRATE_TIERS
project: mbx
status: active
created: 2026-06-13
updated: 2026-12-29
sources:
  - Cargo.toml
  - crates/minibox-domain
  - crates/minibox-core
  - crates/minibox
  - crates/miniboxd
  - crates/mbx
  - crates/minibox-crux-plugin
  - crates/macbox
  - crates/smolbox
  - crates/winbox
  - crates/mcp
  - crates/ail
  - crates/minibox-bench
  - xtask/Cargo.toml
  - crates/minibox-macros
  - crates/minibox-testsuite
  - crates/minibox-tui
  - crates/minibox-signpost
  - crates/minibox-decision
generated: 2026-09-16
---

# Crate Support Tiers

This document classifies every crate in the minibox workspace by support tier,
defines ownership, and sets the stabilization policy that governs adding new
crates and wiring new adapter suites.

Last updated: 2026-12-31

> Verified 2026-12-12 against `fbed757d`/`d53dc45a` and the `minibox-decision` equality derive:
> no crate moves tiers — the `minibox`/`miniboxd` fixes are internal and the derive is additive.
>
> Re-verified 2026-12-22 against `a1ebf424`: no crate moves tiers; the uid-range allocator
> extraction is a module-level move within `minibox-core`.
>
> Re-checked 2026-12-23 for #521: cgroup isolation tests now skip with a clear harness
> requirement instead of a misleading EBUSY; no crate tier change.
>
> Re-checked 2026-12-22 for #590: no crate moves tiers; `atomic_file` is a module
> within `minibox-core`.
>
> Re-checked 2026-12-23 for #590: `atomic_file` now uses std `OpenOptions` and `rename` instead of `tempfile`, so isolated feature builds (`fuzzing`) compile without `test-utils`.
>
> Re-checked 2026-12-29 for #630 review: No crate changes tier: the #630 review moved daemon state and trace writes into `spawn_blocking` inside `minibox`.
>
> Re-checked 2026-12-29 for the image round-trip e2e suites: new `minibox` integration tests (`axum` added as a dev-dependency only) plus two adapter fixes, push now uploads the config blob and commit keeps layer mtimes on read-only files. No crate changes tier.

See also: `docs/core/SUPPORT_TIERS.mbx.md` (support commitment level — Tier 1 Production /
Tier 2 Experimental / Tier 3 Stub — SLA, CI coverage, breaking-change policy).

> **Relationship to SUPPORT_TIERS.mbx.md:** This document classifies by *architectural role*
> (Core/Platform/Experimental/Internal/External). SUPPORT_TIERS classifies by *support
> commitment level*. The axes are independent: a Platform crate can be Tier 3 (Stub) support
> (e.g. `winbox`); an Experimental crate architecturally may still receive best-effort (Tier 2)
> support. When in doubt, this document answers "where does this code live?"; SUPPORT_TIERS
> answers "what guarantees does it carry?"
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

> Re-checked 2026-12-30 for the minibox-cni fold-in: CNI code moved into `minibox-core` and `minibox` (`adapters::cni`); no runtime, crate-tier, or support changes.

> Re-checked 2026-12-31 for #635: the push config-blob regression test now commits its image under the full registry ref; test-only change in `crates/minibox`, no runtime, crate, or tier changes.

---

## Tier Definitions

| Tier             | Meaning                                                                                                                          |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| **Core**         | Stable API contract. Breaking changes require a semver bump and a migration note. Highest test coverage expectation.             |
| **Platform**     | Adapter suites for specific execution environments. APIs may evolve; no cross-platform compatibility guarantee between adapters. |
| **Experimental** | Unstable. APIs may change or modules may move without notice. Not suitable for external consumers.                               |
| **Internal**     | Dev tooling. Never shipped as a library or binary in releases.                                                                   |
| **External**     | Non-Rust module. Governed by its own toolchain and release process.                                                              |

---

## crates.io Publishing Policy (library-first)

This workspace uses a **library-first** crates.io model.

### Public crates intended for crates.io

These crates are intended to resolve fully from crates.io and are treated as public packages:

| Crate            | Publish intent | Why it is public                                                                 |
| ---------------- | -------------- | --------------------------------------------------------------------------------- |
| `minibox-macros` | Yes            | Reusable declarative macros consumed by public/shared runtime crates.             |
| `minibox-domain` | Yes            | Canonical pure domain values, policies, lifecycle events, and ports.              |
| `minibox-core`   | Yes            | Stable shared domain/protocol library for clients and integrations.               |
| `minibox-mcp`    | Yes            | MCP integration surface for agent/tooling workflows (experimental but published). |
| `minibox-tui`    | Yes            | Reusable read-only terminal dashboard library.                                   |
| `minibox-cli`    | Yes            | Package containing the user-facing `mbx` binary.                                 |

### Internal / non-publish crates

All other workspace crates are internal and **not** part of the crates.io distribution
contract today. Most are explicitly `publish = false`; the remainder are treated as
non-publish by policy until explicitly promoted.

Rationale:

- Runtime/operator binaries other than the published `minibox-cli` package (`miniboxd`, adapter crates, test/tooling crates) are
  released through repository workflows and release artifacts, not crates.io.
- Keeping these crates internal avoids accidental API/distribution commitments while the
  runtime surface continues stabilization.

### Current distribution model

- crates.io: `minibox-domain`, `minibox-core`, `minibox-macros`, `minibox-mcp`,
  `minibox-tui`, and the `minibox-cli` package (binary `mbx`).
- Not yet crates.io: `miniboxd`, `minibox-crux-plugin`, platform adapter stacks,
  CNI, tests, benchmarks, and internal tooling.

Any change to this policy must update this document and release automation in the same PR.

---

## Core Tier

These crates define the stable runtime contract. Any API change in a Core crate
that breaks callers outside the workspace is a semver-major event.

| Crate                 | Path                         | Role                                                                                                                                                                                                        |
| --------------------- | ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `minibox-domain`      | `crates/minibox-domain`      | Pure inner ring: domain values, lifecycle events, policies, and ports. Contains no production async-runtime, HTTP, process, socket, or filesystem adapter dependencies.                                  |
| `minibox-core`        | `crates/minibox-core`        | Cross-platform shared infrastructure: protocol, client transport, OCI image storage/registry, preflight, tracing, and compatibility re-exports from `minibox-domain`.                                  |
| `minibox`             | `crates/minibox`             | Linux container primitives (namespaces, cgroups v2, overlay FS, process init) + daemon handler/server/state. Re-exports `minibox-core` for macro compatibility.                                             |
| `miniboxd`            | `crates/miniboxd`            | Async daemon entry point. Dispatches to the appropriate platform adapter suite at startup.                                                                                                                  |
| `minibox-cli`         | `crates/mbx`                 | Package containing the `mbx` binary. Command set and flag schema are the public UX contract.                                                                                                                |
| `minibox-crux-plugin` | `crates/minibox-crux-plugin` | Crux plugin binary. Exposes minibox ops over JSON-RPC stdio for crux agent pipelines.                                                                                                                       |

**Stability expectations for Core crates:**

- `cargo xtask pre-commit` must pass before merging any PR that touches these crates.
- Handler coverage in `crates/minibox/src/daemon/` must stay at or above the current baseline;
  the target is >= 80% function coverage.
- Protocol wire format is pinned by snapshot tests in `minibox-core`. Do not remove or
  rename existing variants without a deprecation period.
- Version comparison uses the `semver` crate. `mbx upgrade` refuses downgrades and
  pre-release regressions, and `xtask` bump/changelog reject non-semver release versions.

---

## Platform Tier

Adapter suites for specific host environments. Each `{platform}box` crate implements
the ports from `minibox-domain` through the compatibility paths in `minibox-core`.

| Crate    | Path            | Role                                                                                                                                                        |
| -------- | --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `macbox` | `crates/macbox` | Krun implementation, Colima dependency composition, and the feature-gated VZ implementation path.                                                         |
| `smolbox` | `crates/smolbox` | Compatibility facade re-exporting smolvm implementations from `minibox` and krun implementations from `macbox`.                                           |
| `winbox` | `crates/winbox` | Windows adapter suite. Currently a stub — `winbox::start()` returns an error unconditionally. Phase 2 (Named Pipe server, HCS/WSL2 wiring) has not started. |
| `minibox-signpost` | `crates/minibox-signpost` | macOS `os_signpost` intervals. Not an adapter suite, but macOS-only and consumed by the platform layer; kept separate so `minibox-core` stays OS-free. |

Note: `dockerbox` and `tailbox` were extracted to the separate `minibox-plugins`
workspace and are no longer members of this workspace.

**Stability expectations for Platform crates:**

- Each wired adapter (`MINIBOX_ADAPTER` value accepted by the daemon) must have at least
  one integration test exercising the real adapter path before it leaves experimental
  status.
- Platform crates may have platform-conditional compilation (`#[cfg(target_os = ...)]`).
  CI gates clippy on Linux and macOS; Windows clippy is best-effort.

---

## Experimental Tier

Unstable crates. APIs may change or crates may be merged, split, or removed. Do not
take a public dependency on these crates from outside the workspace.

| Crate         | Path         | Role                                                                                 |
| ------------- | ------------ | ------------------------------------------------------------------------------------ |
| `minibox-mcp` | `crates/mcp` | MCP stdio server for agent-controlled minibox tools. First slice is implemented.     |
| `minibox-tui` | `crates/minibox-tui` | Read-only terminal dashboard, consumed by optional `minibox-cli/tui`.       |
| `minibox-decision` | `crates/minibox-decision` | Typed-question `DecisionModel` + `SystemOneClient`; standalone, not wired into container runtime. Not published. |
| `ail`         | `crates/ail` | Placeholder binary for the agent-improvement loop. Minimal implementation today.     |

Several former experimental crates (`minibox-agent`, `minibox-secrets`, `mbxctl`)
were removed during the consolidation in sessions 29-31 (2026-04-21 to 2026-04-26)
to reduce maintenance surface. `minibox-bench` was re-added as a benchmarking
crate in v0.31.0.

**Stability expectations for Experimental crates:**

- No API stability guarantee. Breaking changes are acceptable without a version bump
  while the crate remains in this tier.
- Must compile as part of `cargo check --workspace`. Build failures in Experimental
  crates block CI like any other crate.
- May be promoted to Core or Platform tier only after meeting all gates in
  `docs/core/STABILITY_CHECKLIST.mbx.md`.

---

## Internal Tier

Dev tooling. These crates are workspace members but are never published or included
in release binaries.

| Crate                 | Path                         | Role                                                                                                               |
| --------------------- | ---------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `xtask`               | `xtask`                      | Cargo xtask runner: `pre-commit`, `prepush`, `test unit`/`test conformance`, `bench`, `build-test-image`, and more. |
| `minibox-testsuite` | `crates/minibox-testsuite` | Conformance test harness (`run-conformance`, `generate-report`). Not published.                                    |
| `minibox-bench`       | `crates/minibox-bench`       | Criterion benchmark crate and benchmark fixtures. Not published.                                                   |
| `minibox-signpost`    | `crates/minibox-signpost`    | macOS `os_signpost` intervals; real emission is behind `macos-signposts`. Not published.                            |

**Stability expectations for Internal crates:**

- No external API contract. Can be restructured freely.
- Must not appear in `[dependencies]` of any crate outside the workspace.
- `xtask bump` and `xtask changelog` parse versions with the `semver` crate; bump still
  requires a plain `MAJOR.MINOR.PATCH` and rejects pre-release or build metadata.

---

## External Tier

Non-Rust modules with their own toolchain and release lifecycle.

`agentbox/` is an active Go module for multi-provider agent/review tooling used while
developing Minibox. It is not a Rust workspace member and follows its own Go module lifecycle.

---

## Stabilization Policy

### No new Core or Platform crates until stabilization gates are met

The workspace currently has 17 crates under `crates/`, plus the
`xtask` workspace dev-tool member. Adding more crates before the core runtime is
hardened increases maintenance surface without shipping value.

**A new crate MAY be added to the Core or Platform tier only when ALL of the
following gates in `docs/core/STABILITY_CHECKLIST.mbx.md` are green:**

1. Protocol types have a single source of truth (currently met — minibox-core #122/#128).
2. Handler coverage >= 80% function coverage in `crates/minibox/src/daemon/handler/`.
3. All wired adapters have at least one integration test.
4. `cargo xtask pre-commit` passes on macOS (staged fmt/clippy plus config/docs checks).
5. `cargo xtask test unit` passes on the supported cross-platform subset.
6. `cargo deny check` passes (license + advisory audit).

Until these gates are met:

- New Experimental crates may be added when a clearly scoped capability cannot be
  cleanly housed in an existing crate. The PR must include a rationale comment
  referencing this document.
- New Internal crates (tooling only) may be added freely.
- Wiring a new `MINIBOX_ADAPTER` value requires the adapter integration test gate
  (item 3 above) to be met for the new adapter before it lands on `main`.

### Promotion path

```text
Experimental ──(gates met)──► Core or Platform
Internal      ──(never)──► any other tier
```

Promotion requires:

1. A PR that demonstrates the gate criteria are met (coverage report, test output).
2. Review and merge to `main`.
3. Update this document's tier table to reflect the new classification.

### Freeze notice (issues #117 and #127)

This document was created as part of a stabilization milestone declared in issues
#117 and #127. The freeze applied to **net-new Core and Platform crates**. Existing
crates in all tiers continue to receive fixes and enhancements.

**Freeze lifted 2026-08-18** (issue #127 closed). All six stabilization gates were
verified green on the integration branch. New Core and Platform crates may now be proposed
subject to the standard PR gate process described above.
