# AGENTS.md

**Single source of truth for agent guidance.** `CLAUDE.md` points here; generated
blocks must not duplicate rules. `AGENTS.md` wins conflicts. Scope work to what was
asked; no unrelated fixes, global config edits, or broader sweeps.

## Project

- Rust 2024 workspace, `resolver = "3"`, `rust-version = 1.98`, `stable`. Package
  `minibox`; CLI package `minibox-cli`, binary `mbx`; daemon `miniboxd`.
- `crates/minibox-domain`: pure canonical domain + ports, no OS/platform deps.
  `minibox_core::domain` / `minibox::domain` re-export it; `minibox_core::domain`
  only contains `pub use minibox_domain::*;`.
- `crates/minibox-core`: canonical `DaemonRequest` / `DaemonResponse` in
  `src/protocol.rs`, clients, OCI, shared adapters. `crates/minibox`: runtime,
  adapters, daemon handler/server/state. `crates/miniboxd`: daemon + composition.
  `crates/mbx`: CLI. `macbox`, `smolbox`, `winbox`, `mcp` (`minibox-mcp` package,
  `mcp` binary), `minibox-crux-plugin`, `minibox-testsuite`, `minibox-macros`,
  `minibox-decision`, `xtask`, etc. are separate members.
- Entry points: `crates/mbx/src/main.rs`, `crates/miniboxd/src/main.rs`,
  `crates/minibox/src/daemon/`, `crates/minibox-core/src/protocol.rs`,
  `xtask/src/main.rs`. `cargo xtask` alias. `Cargo.toml` lists members;
  `Cargo.lock` committed.
- `MINIBOX_ADAPTER` selection is centralized in
  `crates/minibox-core/src/adapter_registry.rs`. Unset: try `smolvm`, fall back to
  `native` on Linux or `krun` on macOS/other if `smolvm` absent. Explicit
  `MINIBOX_ADAPTER=<value>` disables fallback; invalid/unavailable values error.
  Suites: native (Linux + root), GKE (Linux), Colima, smolvm, krun, feature-gated
  VZ. `macbox`, `smolbox`, `winbox`; `winbox` Windows stub. `build_handler_deps`
  constructs `HandlerDependencies`. Don't hard-code adapters in startup scripts.
- Wire protocol JSON-over-newline on Unix socket; Windows Named Pipe. `mbx` streams
  `ContainerOutput` until `ContainerStopped`. `mcp` / `minibox-crux-plugin` expose
  daemon protocol to agents.

### References

`README.md`, `DEVELOPMENT.md`, `TESTING.md`, `CONTRIBUTING.md`;
`docs/core/ARCHITECTURE.mbx.md`, `docs/core/GOTCHAS.mbx.md`,
`docs/core/XTASK_CLI.mbx.md`, `docs/core/TEST_INFRASTRUCTURE.mbx.md`,
`docs/core/SECURITY_INVARIANTS.mbx.md`, `docs/core/FEATURE_MATRIX.mbx.md`,
`docs/core/STATE_MODEL.mbx.md`, `docs/core/CRATE_INVENTORY.mbx.md`;
`.claude/rules/rust-patterns.md`. Read relevant references for container, protocol,
adapter, or test changes. `CLAUDE.md` generated blocks aren't authority.

## Commands

Canonical repeatable gates are `cargo xtask`, not bare `cargo check`, `cargo test`,
`cargo clippy`. `just` wraps recipes; `just install-hooks`. Tools: `cargo`,
`cargo-nextest`, `just`, `rustfmt`, `clippy`, `rustup`, `rust-script`, `actionlint`
for workflows. `cargo xtask doctor` checks contributor toolchain; `mbx doctor`
checks runtime; `cargo xtask preflight` checks basic tools.

- **Verify:** `cargo xtask verify`, then `cargo xtask test unit`. Before commit:
  `cargo xtask pre-commit`. Before push: `cargo xtask prepush`. Never `--no-verify`.
  Check CI before merging. `cargo xtask verify` canonical; don't also require
  `godmode verify`. `MINIBOX_FORCE_GATES=1` / `--force`; `MINIBOX_FAIL_FAST=true`.
- **`verify`:** fmt check, `cargo check --workspace`, per-package feature matrix,
  clippy `-D warnings`, architecture + canonical owners, borrow fixtures, docs
  lint + audit + staleness. No unit tests. Read-only source; safe on dirty tree.
  `cargo xtask lint` shorter. `cargo xtask fix` mutates + re-stages; owned files
  only. `cargo xtask borrow-fixtures`. `cargo xtask verify` uses `-D warnings`.
- **`test unit`:** nextest `--workspace --lib` (Linux excludes `macbox`) + xtask
  `--bins` + `minibox-testsuite` zero-test guard. No integration/root.
- **Related:** `cargo xtask test property`, `cargo xtask test conformance`,
  `cargo xtask test e2e`, `cargo xtask test e2e-image-build`,
  `cargo xtask test e2e-image-thirdparty`, `cargo xtask test e2e-image-smolvm`,
  `cargo xtask test krun-conformance`,
  `cargo xtask test sandbox`,
  `cargo xtask test system-suite`, `just test-integration`,
  `just test-system`, `just test-adapters`, `just test-cli-subprocess`. Conditions
  vary; `sandbox` needs Linux/root + Docker Hub, `system-suite` needs Linux/root +
  cgroups v2. `cargo xtask test-linux`, `cargo xtask build-test-image`,
  `cargo xtask build-vm-image`, `cargo xtask nuke-test-state`.
- **Focused:** `cargo nextest run -p <package> <test-filter>`; `--lib`;
  `--test <test-target>`; `--nocapture`; `--exact`; `--release`; `--all-features`;
  `--features test-utils`; `--run-ignored`. Packages `minibox`, `minibox-core`,
  `minibox-domain`, `miniboxd`, `minibox-cli`, `xtask`. Filters substring match
  unless `--exact`. Not replacement for `cargo xtask verify`.
- **Pre-commit:** staged Rust -> `cargo fmt --all`, re-stage only previously staged
  `.rs`; clippy + architecture always; conditional agentlint/actionlint; docs lint;
  restamp staged docs; repo-clean warning. No tests. **Pre-push:** `musl-check`,
  release build, release lib tests, conformance; pushed ranges with no `.rs` /
  `.toml` (excluding `Cargo.lock`) skip; knobs `SKIP_PHASE_2`,
  `MINIBOX_REQUIRE_MUSL_CHECK`, `MINIBOX_FORCE_GATES`, `--force`,
  `MINIBOX_FAIL_FAST`. `musl-check` can skip missing target/`cargo-zigbuild`.
- **Focused checks:** `cargo xtask check protocol-drift`, `cargo xtask check protocol-sites`, `cargo xtask check protocol-variants`, `cargo xtask check stale-names`, `cargo xtask check no-unwrap`, `cargo xtask check repo-clean`, `cargo xtask check adapter-coverage`, `cargo xtask check removal-audit <name>`, `cargo xtask docs audit`, `cargo xtask docs lint`, `cargo xtask musl-check`.
- **Formatting:** `cargo fmt --all --check`. **`cargo fmt --all` rewrites all
  workspace `.rs`, incl. untracked + concurrent writers' changes.** Only on
  owned/clean tree. Never reformat files you didn't author. `.snap.new` ->
  `cargo insta review`. `proptest-regressions/` not deleted.
- **Conditional:** Linux `#[cfg(target_os = "linux")]` isn't compiled on macOS;
  gate Linux-only code + imports. macOS green proves nothing. Verify Linux or
  `rust-script scripts/qemu-linux-tests/run.rs --filter <module>`. `cargo check`
  on macOS doesn't validate Linux. Linux root tests need cgroups v2. No Colima
  instead of minibox.
- **Test helpers:** Rust 2024 `set_var` / `remove_var` unsafe; serialize shared
  `static Mutex<()>` / `serial_test`. No `Command::cargo_bin()`; `find_minibox()`
  (`MINIBOX_TEST_BIN_DIR`, `target/release`, `target/debug`) or `MINIBOX_TEST_BIN_DIR`;
  `assert_cmd::cargo::cargo_bin_cmd!("mbx")` only where existing conformance uses
  it. `MINIBOX_SOCKET_PATH`. Daemon `Stdio::piped` output needs draining; use
  `Stdio::null()` / quieter logs. No `let _ = tx.send(...);`; log dropped sends.
  No rust-analyzer / IDE diagnostic chasing unless asked.

## Architecture

- Rings: `minibox-domain` -> `minibox-core` -> `minibox`; inner can't depend outward.
  Adapters implement domain. No shadow canonical `minibox_core::domain`,
  `DaemonRequest`, `DaemonResponse`, `ContainerState`, shared errors. Keep `minibox`
  re-exports needed by `as_any!` / `adapt!`; `adapt!` needs no-arg `Self::new`.
  `cargo xtask architecture`.
- **Protocol:** changes start in `crates/minibox-core/src/protocol.rs`; update
  handlers, CLI, clients, conformance, snapshots, protocol-drift, docs; search all
  matches. Add `#[serde(default)]` for backward-compatible added request fields
  (and other wire fields when compatibility requires); don't invent fields.
- **`DaemonResponse::is_terminal` canonical.** `ContainerOutput` **non-terminal**;
  also `ContainerCreated`, `ExecStarted`, `BuildOutput`, `LogLine`, `PushProgress`,
  `Event`, `UpdateProgress`, `WorkflowStepComplete`. Terminal incl. `ContainerStopped`,
  `Success`, `Error`, `BuildComplete`, `PipelineComplete`, list/image/manifest/
  capability responses. Adding variants classify `is_terminal`, server, clients,
  tests. `ContainerOutput` data base64. `ContainerCreated` + output + `ContainerStopped`
  ephemeral; `ContainerCreated` then close non-ephemeral. `ExecStarted` -> output ->
  `ContainerStopped`. `BuildOutput` -> `BuildComplete`. `RunPipeline` -> output ->
  `PipelineComplete`.
- **`HandlerDependencies`:** update every construction site, not only
  `crates/miniboxd/src/main.rs`. Native, GKE, smolvm, krun, feature-gated VZ,
  `macbox::build_colima_handler_dependencies`, `macbox` VZ, `macbox`, tests, mocks.
  Groups `ImageDeps`, `LifecycleDeps`, `ExecDeps`, `BuildDeps`,
  `EventDeps`; `policy`, `execution_policy`, `checkpoint`. Run `cargo xtask check protocol-sites`;
  CI checks four normal miniboxd + macbox Colima. New adapters update composition +
  adapter coverage.
- **Drift:** `cargo xtask check protocol-drift --update` regenerates
  `xtask/protocol-drift.lock`; `cargo xtask check protocol-drift` verifies. Review
  intentional changes; don't blindly regenerate. Tracked surfaces include protocol, domain,
  `minibox_core::domain`, `events`, `typestate`, `client`, `error`. `check-protocol-drift` deprecated alias. Separately `taskit.toml [[protocol.surfaces]]`; renamed/
  deleted listed files update list + `taskit protocol drift --update` ->
  `taskit-protocol.lock`.
- **Component removal:** search source, TOML, docs, workflows, scripts, re-exports,
  conditional compilation, disabled + conformance tests, artifacts, `.gitignore`,
  `Cargo.lock`, `taskit.toml`, `CRATE_INVENTORY`, `ARCHITECTURE`, `FEATURE_MATRIX`,
  `DEVELOPMENT`, `CHANGELOG`, `AGENTS`, `CLAUDE`; `cargo tree -i`. Run
  `cargo xtask check removal-audit <name>`, `cargo xtask verify`, `cargo xtask test unit`, `cargo build --all-features --release`, `cargo build --no-default-features`, `cargo xtask check repo-clean`, `cargo xtask check stale-names`. `removal-audit`: Rust/TOML hits fail, Markdown informational. `CHANGELOG` if user-visible. No stale artifacts.
- **Version bumps:** update `<!-- fact:workspace_version=X.Y.Z -->` in
  `docs/core/ARCHITECTURE.mbx.md` + `docs/core/CRATE_INVENTORY.mbx.md`, or docs-audit
  fails.

## Rust Conventions

- No `.unwrap()` in production; `?` + context (`.context`, `.wrap_err`, miette
  equivalent). Avoid `.expect`, `panic!`, `todo!`, `unimplemented!`; workspace denies
  `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `io_other_error`,
  `get_first`, `len_zero`; clippy `all`, `pedantic`, `nursery`; `-D warnings`.
  Tests `expect("reason")`, no bare `.unwrap()`; targeted per-module allows when
  required. `missing_docs = deny`. `std::io::Error::other`, `.first()`, `.is_empty()`.
- No daemon `println!` / `eprintln!`; `tracing`, `key = value`. No secrets/log secrets.
  No emojis. No Python / `pip` / `uv`. Rust + Nushell for new scripts. Prefer
  existing files; remove unused code; don't comment out. No repo-root working files.
- Every `unsafe` needs `// SAFETY:`. Container fork/clone/exec syscalls in
  `tokio::task::spawn_blocking`, not inline async. Tokio socket I/O. `let _ = mutex.lock()`
  drops guard; named. `set_var` / `remove_var` serialized; daemon startup `set_var`
  single-threaded. Resource creation cleans up on error + `warn!` secondary failure.
- Validate external paths; reject `..`, absolute escape, symlink escape;
  canonicalize + prefix inside target root. Boundary-specific `validate_layer_path`,
  `validate_tar_entry_path`, `validate_layer_path(path, base_dir)`, canonical checks;
  never bare `Path::join(user_input)`.

## Security Invariants

- **Tar:** reject `..`, absolute tar paths, Block/Char devices, escape. **Absolute
  symlinks rewritten container-relative**, not rejected just for `/`; reject rewritten
  `..`. Busybox `/bin/busybox` symlinks work. **FIFOs not rejected**, no panic/
  corruption. `"."` / `"./"` skipped. Strip setuid/setgid/sticky; `mode & 0o777`.
  **`tar::Builder::append_dir_all` follows symlinks**; `.follow_symlinks(false)`
  before tarring extracted layer/rootfs. Container symlinks like `etc/mtab -> ../proc/mounts`
  may resolve only inside mount namespace. See
  `crates/minibox/src/adapters/{commit,push,colima_push}.rs`.
- Overlay/path validation inside target root. Native Unix `SO_PEERCRED`;
  `is_authorized(..., require_root_auth=true)` only UID 0; missing creds denied;
  auth before requests. Default socket `0600`; `MINIBOX_SOCKET_MODE` /
  `MINIBOX_SOCKET_GROUP` overrides. Preserve socket auth + root checks. Native root.
- Image pull `MAX_MANIFEST_SIZE` 10 MiB, `MAX_LAYER_SIZE` 10 GiB,
  `MAX_TOTAL_IMAGE_SIZE` 50 GiB, `MAX_REQUEST_SIZE` 1 MiB; check declared +
  streaming. Container init `execve`, explicit `envp` only `config.env`, no `execvp`,
  no inherited env, reject NUL; close FDs > stderr. `execution-manifest.json` before
  spawn; env SHA-256, no plaintext. `MINIBOX_ALLOW_BIND_MOUNTS`, `MINIBOX_ALLOW_PRIVILEGED`, `MINIBOX_ALLOW_DIND`. Don't weaken protections.

## Git & Concurrent Writers

- `develop` -> `staging` -> `release` -> `main` -> `v*`. `develop` working; feature/
  hotfix/chore on `develop`. `git branch --show-current`; `main`, `staging`, `release`
  STOP. Never commit unless explicitly asked. If asked commit/push, explicit paths,
  no clarifying. No `git add -A`. Stage only files you changed.
  `git diff --cached --stat` before commit; `git show --stat <sha>` after; verify
  intended paths. Check `git status --porcelain`. Conventional `type(scope): summary`.
  No `--no-verify`, secrets, force-push, destructive reset, shared history rewrite.
  No rebase branches containing merge commits; `git merge` unless told rebase.
- `main` PR + `CI passed`, stability gates, `actionlint`, up-to-date. `staging` /
  `release` no force-push/delete + `CI passed`. `staging` CI before `release`;
  `release` CI before `main`. `release -> main` can auto-PR; `cargo xtask promote`.
  `.ctx/HANDOFF.*.*.yaml` `git add -f` only intentionally.
- Shared checkout: another writer can commit, checkout, stage, edit, reformat,
  commit; `git merge` can say "Already up to date" while merging nothing. Reconcile
  unknown commits/work; don't reformat/stage/commit others'; preserve pre-existing
  staged/unstaged. `cargo xtask pre-commit` `cargo fmt --all` + re-stage + concurrent
  writer can capture staged files. After accidental sweep check `git show --stat`;
  don't reset/amend shared history; re-land only your unlanded changes as new commit;
  leave concurrent landed work; reset/amend only if nothing else committed/built on.
- Parallel: isolated worktrees; per-worktree `CARGO_TARGET_DIR`; cap 5; serialize
  cargo shared `target/`; no parallel check/clippy/test/nextest same target; no
  `cargo fmt --all` shared dirty. `git worktree add ../<repo>-<name> -b <name>/<task> <base>`.
  Merge back + remove worktree + verify commits; no orphaned. No `git add -A`. Concrete
  target; `git status` clean before tests; `git log --oneline -3` + committed changes
  after. No unrelated fixes. Retry failed tests up to 3 after debugging, changing
  approach; don't repeat identical.
- **Multi-step:** complete requested chain incl. final; don't claim shipped before
  push; verify subagent committed. No auto commit/push/ship without ask. No blocked
  repetition. Report changed, checks run, pass/fail, not run, pre-existing vs
  introduced, preserve other work.

## Environment, Memory, OpenCode

- **Shell:** all Bash calls `nu -c "..."`; no bare / `bash -c`. No `cd`; `workdir`
  / `git -C`. Nushell `&&` invalid; `;`; `$HOME`->`$env.HOME`; `$VAR`->`$env.VAR`;
  `2>/dev/null`->`| ignore`; `cmd > f`->`cmd | save -f f`; `open --raw /dev/stdin | from json`; `do { ... } | complete`. Parse error in `;` chain aborts whole line;
  nothing runs. Never chain risky + destructive/verifying. Quote spaces.
- **Tools:** `Read`, `Grep`, `Glob`, `Edit` / OpenCode `read`, `grep`, `glob`,
  `edit`, `shell`, `write`. Not `grep`, `ls`, `find`, `cat`, `sed`, `head`, `tail`.
- **Hooks:** `.claude/settings.json`. SessionStart `nu scripts/preflight.nu` read-
  only + non-fatal. `.githooks/pre-commit` `cargo xtask pre-commit` + optional
  `$HOME/.claude/hooks/rust-gate-pre-commit.nu` + optional
  `$HOME/.config/git/hooks/pre-commit`. `.githooks/pre-push`
  `hooklings resolve-push-range` + `cargo xtask prepush`. `.githooks/commit-msg`.
  Secret scans + config/doc checks; don't disable.
- **Memory:** `.ctx/memory-bank` read before substantive work; update after
  milestones. `.mbx.md` `project-brief`, `product-context`, `system-patterns`,
  `tech-context`, `active-context`, `progress`. `.ctx` local unless tracked. If
  Godmode tasks `.ctx/godmode/tasks.yaml`, **not** `.ctx/GODMODE.tasks.yaml`;
  `godmode task`; `depends_on`. Fuzz `**/fuzz/{seeds,corpus,artifacts}/`; don't
  commit.
- **OpenCode:** `opencode.json` adds `/plan`, `/act`, `/verify`, `/ship`. OPAVS
  `planner`, `implementer`, `verifier`, `shipper`. Phase-gate `.ctx/.opavs-phase`;
  no auto-transition. `planner` ORIENT/PLAN edit-denied; `implementer` ACT
  edit-allowed; `verifier` VERIFY edit-denied + bash-allowed; `shipper` SHIP
  stage/commit/push only. `planner` + `verifier` can't edit. OPAVS generated prompts
  suggesting bare cargo don't override `cargo xtask`.
