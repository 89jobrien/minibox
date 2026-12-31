---
title: mbx-SUPPORT_TIERS
doctype: SUPPORT_TIERS
project: mbx
status: active
created: 2026-06-13
updated: 2026-12-29
sources:
  - crates/minibox-core
  - crates/minibox-domain
  - crates/minibox
  - crates/miniboxd
  - crates/mbx
  - crates/macbox
  - crates/smolbox
  - crates/minibox/src/adapters/colima.rs
  - crates/winbox
  - crates/minibox/src/adapters/docker_desktop.rs
  - crates/minibox-tui
generated: 2026-09-16
---

# Support Tiers

Formal support-tier definitions for minibox crates and adapters.

Last updated: 2026-12-31

> Verified 2026-12-12 against `fbed757d`/`d53dc45a`: support tiers are unchanged — the
> `execve` error-path refactor and the vsock listener doc fix do not affect platform support.
>
> Re-verified 2026-12-22 against `a1ebf424`: no support-tier change; nested user-namespace UID
> allocation is now derived from the enclosing namespace rather than assumed.
>
> Re-checked 2026-12-23 for #521: cgroup isolation tests now skip with a clear harness
> requirement instead of a misleading EBUSY; no support-tier change.
>
> Re-checked 2026-12-22 for #590: no support-tier change.
>
> Re-checked 2026-12-23 for #590: `atomic_file` now uses std `OpenOptions` and `rename` instead of `tempfile`, so isolated feature builds (`fuzzing`) compile without `test-utils`.
>
> Re-checked 2026-12-29 for #630 review: No tier changes: the #630 review only moved durable state and trace writes onto `spawn_blocking`.
>
> Re-checked 2026-12-29 for the image round-trip e2e suites: new `minibox` integration tests (`axum` added as a dev-dependency only) plus two adapter fixes, push now uploads the config blob and commit keeps layer mtimes on read-only files. No tier changes.

See also: `docs/core/STABILITY_CHECKLIST.mbx.md` (mandatory gate list), `docs/core/FEATURE_MATRIX.mbx.md`
(per-adapter capability breakdown), `docs/core/CRATE_TIERS.mbx.md` (architectural layer
classification — Core/Platform/Experimental/Internal/External).

> **Relationship to CRATE_TIERS.mbx.md:** This document classifies by *support commitment level*
> (SLA, CI coverage, breaking-change policy). CRATE_TIERS classifies by *architectural role*
> (stable API contract, adapter suite, dev tooling). The two axes are independent: a crate can
> be Platform-tier architecturally while still being Stub-tier by support level (e.g. `winbox`),
> or Experimental-tier by support level while being Platform-tier architecturally (e.g. `macbox`
> adapters). When in doubt, CRATE_TIERS answers "where does this code live?"; this document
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

### Tier 1 — Production

Fully supported. All six mandatory stability gates must pass continuously. Breaking changes require a
deprecation cycle of at least one minor release with a compiler or runtime warning before removal.
Security issues receive a response within 72 hours. Crates in this tier are covered by CI on every
PR and every push to `develop`.

### Tier 2 — Experimental

Best-effort support. CI coverage is best-effort; gates may be partially met. Breaking changes may
occur between any release without a prior deprecation cycle, but will be noted in CHANGELOG.md.
Security issues are addressed on a best-effort basis. Promotion to Tier 1 requires meeting all
six mandatory gates plus the advisory review prompts and human sign-off (see Promotion below).

### Tier 3 — Stub

Not yet implemented or explicitly unwired. No CI coverage required. May be removed without notice
in any release. No security response commitment. Exists to document intent or reserve a namespace.

---

## Release Channels and Self-Update

`mbx upgrade` compares the running binary against the latest release tag using semver
precedence, not string equality. The Tier 1 CLI guarantee is:

- a final release (`0.33.0`) is never replaced by a pre-release (`0.33.0-rc1`);
- a pre-release upgrades to the corresponding final release (`0.33.0-rc1` -> `0.33.0`);
- build metadata (`0.33.0+dirty`) is not a version change;
- a local build newer than the latest tag is reported as newer, never replaced;
- an unparseable local version or release tag errors instead of reinstalling.

`--dry-run` reports the same decision without downloading or replacing the binary.

---

## Crate and Adapter Assignments

### Tier 1 — Production

| Crate / Component | Type    | Notes                                              |
| ----------------- | ------- | -------------------------------------------------- |
| `minibox-domain`  | Crate   | Canonical domain values, policies, events, and ports |
| `minibox-core`    | Crate   | Protocol/client/OCI infrastructure and compatibility re-exports |
| `minibox`         | Crate   | Linux and shared runtime adapter implementations    |
| `miniboxd`        | Binary  | Daemon process; socket server and handler dispatch |
| `minibox-cli`     | Package | User-facing `mbx` binary                           |
| `native` adapter  | Adapter | Linux namespace/cgroup/overlay runtime             |
| `gke` adapter     | Adapter | Unprivileged GKE pod runtime (proot-based)         |

### Tier 2 — Experimental

| Crate / Component | Type    | Notes                                                   |
| ----------------- | ------- | ------------------------------------------------------- |
| `macbox`          | Crate   | Owns krun plus Colima composition and feature-gated VZ  |
| `smolbox`         | Crate   | Compatibility facade over minibox/macbox VM adapters    |
| `smolvm` adapter  | Adapter | Default macOS adapter; implementation owned by minibox  |
| `krun` adapter    | Adapter | Fallback VM adapter; implementation owned by macbox     |
| `colima` adapter  | Adapter | Delegates to `nerdctl`/`limactl`; exec/logs are limited |
| `vz` adapter      | Adapter | Feature-gated; EFI boot works, full agent traffic unverified |
| `minibox-tui`     | Crate   | Read-only dashboard used by optional `minibox-cli/tui`  |

### Tier 3 — Stub

| Crate / Component        | Type    | Notes                                                       |
| ------------------------ | ------- | ----------------------------------------------------------- |
| `winbox`                 | Crate   | Windows adapter crate; Phase 2 (Named Pipe/HCS) not started |
| `winbox` adapter         | Adapter | Returns error unconditionally                               |
| `docker_desktop` adapter | Adapter | Code exists but not wired into `AdapterSuite` or the daemon |

The `vz` adapter stays Tier 2 rather than Tier 3: it boots a guest end-to-end on macOS 26.x
through `VZEFIBootLoader`, but full agent traffic over vsock and the isolation suite are not
yet verified. See `docs/core/FEATURE_MATRIX.mbx.md` for the capability-level gaps.

---

## Support Criteria Summary

| Criterion                  | Tier 1 — Production                       | Tier 2 — Experimental              | Tier 3 — Stub           |
| -------------------------- | ----------------------------------------- | ---------------------------------- | ----------------------- |
| **Mandatory CI gates**     | All 6 gates must pass on every PR         | Best-effort; partial gate coverage | None required           |
| **Breaking change policy** | Deprecation cycle (min 1 minor release)   | May break without prior notice     | May be removed any time |
| **Security response**      | Within 72 hours                           | Best-effort                        | No commitment           |
| **Removal policy**         | Requires deprecation + major version bump | Noted in CHANGELOG                 | No notice required      |

The six mandatory gates are defined in `docs/core/STABILITY_CHECKLIST.mbx.md`. In-memory mock
doubles and the other qualitative checks are advisory review prompts, not a seventh hard gate.

---

## Promotion: Tier 2 → Tier 1

A Tier 2 adapter or crate may be promoted to Tier 1 when all of the following are satisfied:

1. All six mandatory stability gates pass on the promotion branch, with CI evidence and maintainer sign-off.
2. The adapter has at least one integration test that runs in CI (Gate 3).
3. Handler coverage for any new handler code meets the >= 80% function coverage threshold (Gate 2).
4. A PR is opened on the current `develop` → `staging` → `release` → `main` promotion path
   with a title prefixed `promote(<adapter>): Tier 2 → Tier 1`
   and a checklist confirming each gate.
5. A maintainer reviews and approves. Approval constitutes the human sign-off.

There is no automated promotion. A passing CI run alone is not sufficient — the maintainer review
ensures qualitative criteria (no `.unwrap()` in production paths, structured tracing, SAFETY
comments on unsafe blocks) are also met.
