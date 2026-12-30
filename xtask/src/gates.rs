//! Workspace quality gates and their checkpoint-aware orchestration.

use anyhow::{Context, Result};
use minibox_testsuite::harness::ConformanceResult;
use std::{
    fs,
    path::{Path, PathBuf},
};
use xshell::{Shell, cmd};

use crate::checkpoint::{self, FileCheckpointStore, GateId, GitTreeProbe};
use crate::{borrow_fixtures, bump, docs_audit, docs_lint, utils::cargo_target_dir};

/// Run a gate body with checkpoint skip/record logic.
///
/// If a valid checkpoint exists for `gate` at the current tree hash, the gate
/// is skipped. On success the checkpoint is recorded (if the tree is clean).
/// Set `MINIBOX_FORCE_GATES=1` or pass `--force` to bypass.
fn gated<F>(gate: GateId, root: &Path, f: F) -> Result<()>
where
    F: FnOnce() -> Result<()>,
{
    let hasher = GitTreeProbe;
    let store = FileCheckpointStore::default_for_workspace(root);
    checkpoint::run_gated(gate, &hasher, &store, f)
}

/// Agent config directories that trigger agentlint.
const AGENT_DIRS: &[&str] = &[".claude/", ".codex/", ".agents/", ".cursor/"];

/// Features that cannot build on the current host, with the reason.
///
/// `cargo check --workspace` only builds default features, so a declared feature
/// can rot indefinitely without anything noticing. That is how all three of
/// `miniboxd`'s non-default paths went stale at once: `cni` constructed
/// `minibox_cni::CniNetworkProvider` without `miniboxd` declaring the dependency,
/// and `tailnet` referenced the external `tailbox` crate, which is not a
/// workspace member, from a function that could not compile with the feature on.
///
/// Excluding a feature here costs coverage. Including one that cannot build costs
/// CI. When genuinely unsure, exclude it and say why.
#[cfg(target_os = "linux")]
const HOST_EXCLUDED_FEATURES: &[(&str, &str)] =
    &[("vz", "Virtualization.framework / objc2 are macOS-only")];

#[cfg(not(target_os = "linux"))]
const HOST_EXCLUDED_FEATURES: &[(&str, &str)] = &[];

/// Every `(package, feature)` pair declared by a workspace member, excluding
/// `default` and anything in [`HOST_EXCLUDED_FEATURES`].
///
/// Members that declare no `[features]` table contribute nothing, so this is
/// cheap for the majority of the workspace.
fn declared_feature_combinations(root: &Path) -> Result<Vec<(String, String)>> {
    let workspace_manifest = root.join("Cargo.toml");
    let raw = fs::read_to_string(&workspace_manifest)
        .with_context(|| format!("read {}", workspace_manifest.display()))?;
    let workspace: toml::Table = raw
        .parse()
        .with_context(|| format!("parse {}", workspace_manifest.display()))?;

    let members = workspace
        .get("workspace")
        .and_then(toml::Value::as_table)
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array)
        .context("workspace.members missing from the root manifest")?;

    let mut combos = Vec::new();
    for member in members.iter().filter_map(toml::Value::as_str) {
        let member_manifest = root.join(member).join("Cargo.toml");
        let Ok(raw) = fs::read_to_string(&member_manifest) else {
            continue;
        };
        let Ok(manifest) = raw.parse::<toml::Table>() else {
            continue;
        };
        let Some(features) = manifest.get("features").and_then(toml::Value::as_table) else {
            continue;
        };
        let package = manifest
            .get("package")
            .and_then(toml::Value::as_table)
            .and_then(|p| p.get("name"))
            .and_then(toml::Value::as_str)
            .unwrap_or(member);

        for feature in features.keys() {
            if feature == "default" {
                continue;
            }
            if let Some((_, reason)) = HOST_EXCLUDED_FEATURES
                .iter()
                .find(|(excluded, _)| *excluded == feature.as_str())
            {
                eprintln!("feature matrix: skipping {package}/{feature} — {reason}");
                continue;
            }
            combos.push((package.to_string(), feature.clone()));
        }
    }
    Ok(combos)
}

/// Build every non-default feature of every workspace member.
///
/// A feature that is declared but never compiled is a claim, not a capability.
/// This turns each claim into a compile so rot surfaces at the gate rather than
/// in a deployment. Deliberately part of `verify` and not `lint`: it costs one
/// `cargo check` per combination, which is not worth paying on every commit.
fn feature_matrix(sh: &Shell, root: &Path) -> Result<()> {
    let combos = declared_feature_combinations(root)?;
    for (package, feature) in &combos {
        eprintln!("feature matrix: cargo check -p {package} --features {feature}");
        sh.cmd("cargo")
            .args([
                "check",
                "-p",
                package.as_str(),
                "--features",
                feature.as_str(),
            ])
            .run()
            .with_context(|| format!("declared feature {package}/{feature} does not build"))?;
    }
    eprintln!("feature matrix passed: {} combination(s)", combos.len());
    Ok(())
}

/// Lint gate: fmt --check + clippy + cargo check (matches CI lint jobs).
///
/// Includes all workspace crates. On macOS, macbox is included in clippy;
/// on Linux it compiles but has gated code — still linted for syntax.
pub fn lint(sh: &Shell) -> Result<()> {
    let root = sh.current_dir();
    let sh = sh.clone();
    gated(GateId::Lint, &root, move || {
        cmd!(sh, "cargo fmt --all --check")
            .run()
            .context("cargo fmt --check failed")?;
        cmd!(
            sh,
            "cargo clippy -p minibox -p minibox-domain -p minibox-macros -p minibox-cli -p minibox-core -p macbox -p miniboxd -p winbox -p ail -- -D warnings"
        )
        .run()
        .context("cargo clippy failed")?;
        cmd!(sh, "cargo check --workspace")
            .run()
            .context("cargo check --workspace failed")?;
        crate::architecture::run(&sh.current_dir()).context("architecture check failed")?;
        eprintln!("lint gate passed");
        Ok(())
    })
}

/// Read-only local verification gate: fmt check, workspace check, clippy,
/// feature matrix, borrow fixtures, and docs lint. Does not modify files.
pub fn verify(sh: &Shell, root: &Path) -> Result<()> {
    let sh = sh.clone();
    let root = root.to_path_buf();
    let root_ref = root.clone();
    gated(GateId::Verify, &root_ref, move || {
        eprintln!("--- verify: fmt check ---");
        cmd!(sh, "cargo fmt --all --check")
            .run()
            .context("cargo fmt --check failed")?;

        eprintln!("--- verify: workspace check ---");
        cmd!(sh, "cargo check --workspace")
            .run()
            .context("cargo check --workspace failed")?;

        eprintln!("--- verify: feature matrix ---");
        feature_matrix(&sh, &root)?;

        eprintln!("--- verify: clippy ---");
        cmd!(
            sh,
            "cargo clippy -p minibox -p minibox-domain -p minibox-macros -p minibox-cli -p minibox-core -p macbox -p miniboxd -p winbox -p ail -- -D warnings"
        )
        .run()
        .context("cargo clippy failed")?;

        eprintln!("--- verify: architecture ---");
        crate::architecture::run(&root)?;

        eprintln!("--- verify: borrow fixtures ---");
        borrow_fixtures::run(&root)?;

        eprintln!("--- verify: docs lint ---");
        docs_lint::lint_docs(&root, None)?;

        eprintln!("--- verify: docs audit (quick) ---");
        docs_audit::run(&sh, &root, docs_audit::Mode::Quick { strict: false })?;

        eprintln!("--- verify: docs staleness ---");
        docs_audit::enforce_staleness(&sh, &root)?;

        eprintln!("verify gate passed");
        Ok(())
    })
}

/// Fix gate: version bump + fmt + clippy --fix + re-stage (macOS-safe, fast)
///
/// This applies clippy fixes; `pre-commit` only formats/re-stages staged Rust and validates.
pub fn fix(sh: &Shell) -> Result<()> {
    let rust_staged = staged_rust_files(sh)?;

    if rust_staged {
        let staged_before = staged_rust_paths(sh)?;
        cmd!(sh, "cargo fmt --all").run().context("fmt failed")?;
        // Re-stage only the .rs files that were already staged, so rustfmt's
        // output lands in this commit without pulling in unrelated dirty files.
        // See `restage_staged_rust` for why the `*.rs` glob is not equivalent.
        restage_staged_rust(sh, &staged_before)?;
        auto_bump(sh)?;
        cmd!(
            sh,
            "cargo clippy -p minibox -p minibox-domain -p minibox-macros -p minibox-cli -p minibox-core -p macbox -p miniboxd -p ail --fix --allow-dirty --allow-staged"
        )
        .run()
        .context("clippy --fix failed")?;
        // Re-stage any files clippy --fix modified, restricted to paths already
        // staged so unrelated dirty files stay out of the commit.
        let to_restage = staged_rust_paths(sh)?;
        if !to_restage.is_empty() {
            cmd!(sh, "git add -u -- {to_restage...}")
                .run()
                .context("git add -u after clippy --fix failed")?;
        }
    }

    eprintln!("fix gate passed");
    Ok(())
}

/// Pre-commit gate: staged formatting, clippy, and repository checks (macOS-safe, fast).
///
/// Formatting and re-staging are scoped to the staged set; clippy and the
/// architecture check always run. clippy fixes are not applied here.
/// Release build and conformance suite run at pre-push time, not here.
pub fn pre_commit(sh: &Shell) -> Result<()> {
    let rust_staged = staged_rust_files(sh)?;

    if rust_staged {
        let staged_before = staged_rust_paths(sh)?;
        cmd!(sh, "cargo fmt --all").run().context("fmt failed")?;
        // Re-stage only the .rs files that were already staged, so rustfmt's
        // output lands in this commit without pulling in unrelated dirty files.
        // See `restage_staged_rust` for why the `*.rs` glob is not equivalent.
        restage_staged_rust(sh, &staged_before)?;
    }

    // Unconditional: neither depends on the staged set. Gating them on
    // `rust_staged` let this hook print "pre-commit checks passed" for a
    // docs- or config-only commit without compiling a single line.
    cmd!(
        sh,
        "cargo clippy -p minibox -p minibox-domain -p minibox-macros -p minibox-cli -p minibox-core -p macbox -p miniboxd -p ail -- -D warnings"
    )
    .run()
    .context("clippy failed")?;
    crate::architecture::run(&sh.current_dir()).context("architecture check failed")?;

    // Agent config lint: validate .claude/, .codex/, .agents/, .cursor/ files.
    if staged_agent_files(sh)? {
        agentlint_staged(sh).context("agentlint failed")?;
    }

    // Workflow lint: run actionlint when .github/workflows/ files are staged.
    if staged_workflow_files(sh)? {
        let config = ".github/actionlint.yaml";
        // actionlint does not accept a bare directory path; collect .yml files explicitly.
        let wf_files: Vec<_> = fs::read_dir(".github/workflows")
            .context("read .github/workflows")?
            .filter_map(std::result::Result::ok)
            .filter(|e| {
                e.path()
                    .extension()
                    .is_some_and(|ext| ext == "yml" || ext == "yaml")
            })
            .map(|e| e.path().to_string_lossy().into_owned())
            .collect();
        cmd!(sh, "actionlint -config-file {config} {wf_files...}")
            .run()
            .context("actionlint failed — fix workflow errors before committing")?;
    }

    // Docs frontmatter lint (fast, no external tools).
    let root = sh.current_dir();
    docs_lint::lint_docs(&root, None).context("docs-lint failed")?;
    // Keep the `Last updated:` stamps current, but only for the docs this
    // commit actually changes. A blanket sweep restamped every doc in
    // `docs/` on every commit, so any commit produced a wall of date-only
    // diffs across docs/core/*.mbx.md. A doc whose only staged change is the
    // stamp itself is skipped, so the date can never drift forward on its own.
    restamp_staged_docs(sh, &root)?;
    // Warn (non-fatal) if generated artifacts are tracked by git.
    check_repo_cleanliness(sh);
    eprintln!("pre-commit checks passed");
    Ok(())
}

/// Advance the `Last updated:` stamp of each staged doc that has a real
/// content change, then re-stage exactly those files.
///
/// The stamp is bumped in the working tree and re-staged only for docs that
/// were *already* staged, mirroring `restage_staged_rust`'s discipline: a
/// broad pathspec would sweep in another agent's or a parallel worktree's
/// uncommitted doc edits.
fn restamp_staged_docs(sh: &Shell, root: &Path) -> Result<()> {
    let candidates = staged_doc_paths(sh, root)?;
    if candidates.is_empty() {
        return Ok(());
    }

    let mut to_restage: Vec<PathBuf> = Vec::new();
    for path in &candidates {
        if staged_change_beyond_stamp(sh, path)? {
            to_restage.push(path.clone());
        }
    }

    if to_restage.is_empty() {
        eprintln!("doc-dates: no staged doc content changes — stamps left alone");
        return Ok(());
    }

    let outcome = crate::feature_matrix_date::update_staged_docs(&to_restage);
    if outcome.updated == 0 {
        return Ok(());
    }

    let owned: Vec<String> = to_restage
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let paths: Vec<&str> = owned.iter().map(String::as_str).collect();
    cmd!(sh, "git add -u -- {paths...}")
        .run()
        .context("git add after doc-date update failed")?;
    Ok(())
}

/// Pre-push gate: release build → lib tests → conformance suite
///
/// One release compile covers both nextest (--release) and the conformance
/// harness, so the full gate costs a single incremental release build.
pub fn prepush(sh: &Shell) -> Result<()> {
    if !pushed_rust_files(sh)? {
        eprintln!("pre-push: no Rust files in push range, skipping build and tests");
        return Ok(());
    }
    let root = sh.current_dir();
    let sh = sh.clone();
    gated(GateId::Prepush, &root, move || {
        musl_check(&sh)?;
        cmd!(
            sh,
            "cargo build --release -p minibox -p minibox-macros -p minibox-cli -p minibox-core -p miniboxd"
        )
        .run()
        .context("release build failed")?;
        let fail_fast = fail_fast_flag();
        cmd!(
            sh,
            "cargo nextest run --release -p minibox -p minibox-macros -p minibox-cli -p minibox-core --lib {fail_fast...}"
        )
        .run()
        .context("nextest failed")?;
        if phase_2_skipped() {
            eprintln!(
                "pre-push: SKIP_PHASE_2 set — skipping conformance suite (Phase 2) locally. \
                 CI always runs the full sequence regardless of this env var."
            );
        } else {
            test_conformance(&sh)?;
        }
        Ok(())
    })
}

/// Returns true if `SKIP_PHASE_2` is set to a truthy value (`1` or `true`).
///
/// Local-dev convenience only, mirroring `fail_fast_flag()`'s env-var-gated
/// escape-hatch pattern. Skips the conformance suite step of `prepush`
/// (Phase 2 of the pre-push gate). This var must never be set from CI —
/// CI always runs the full sequence regardless of this check; nothing in
/// `.github/workflows/*.yml` sets or forwards it.
fn phase_2_skipped() -> bool {
    matches!(std::env::var("SKIP_PHASE_2").as_deref(), Ok("1" | "true"))
}

/// Musl cross-check gate: a release cross-build for `x86_64-unknown-linux-musl`
/// of the two crates the release workflow actually cross-compiles (`miniboxd`,
/// `mbx`; see `.github/workflows/release.yml`'s `build` job, which uses `cross build
/// --release --target x86_64-unknown-linux-musl -p miniboxd -p minibox-cli`).
///
/// Catches `#[cfg(target_os = "linux")]` compile failures *and* link-time musl
/// failures locally, before push — macOS `cargo check` alone doesn't validate
/// Linux-gated code paths (see `docs/core/GOTCHAS.mbx.md`), and `cargo check`
/// doesn't link, so it can pass while the release `cross build` still fails at
/// link time. Would have prevented the 2026-05-22 cluster of 5 iterative
/// CI-fix-push cycles. See `.ctx/memory-bank/mistakes.md`.
///
/// Uses `cargo zigbuild` when available. A plain `cargo build --target
/// <musl>` cannot link on a macOS host: Apple's `ld` rejects the GNU linker
/// options rustc passes for an ELF target (`--as-needed`, `-Bstatic`,
/// `--gc-sections`, ...). zig ships a cross-capable linker and is what
/// `test_linux::ZigbuildCompiler` already uses for the same reason. On Linux,
/// the native toolchain links musl directly, so plain `cargo build` is used.
///
/// Two prerequisites, each skipped with a loud banner rather than failing the
/// whole prepush gate — both are one-time local setup, not something this gate
/// should force on every invocation:
/// - the `x86_64-unknown-linux-musl` rustup target
/// - on macOS, `cargo-zigbuild`
///
/// Set `MINIBOX_REQUIRE_MUSL_CHECK=1` to turn either skip into a hard failure
/// (e.g. for CI or a machine that must never silently skip this gate).
pub fn musl_check(sh: &Shell) -> Result<()> {
    const TARGET: &str = "x86_64-unknown-linux-musl";

    let installed = cmd!(sh, "rustup target list --installed")
        .read()
        .unwrap_or_default();
    if !installed.lines().any(|l| l == TARGET) {
        return musl_check_skip(
            &format!("target {TARGET} not installed"),
            &format!("Run `rustup target add {TARGET}` to enable this gate"),
        );
    }

    // zigbuild is required on macOS (Apple ld cannot link ELF) and harmless
    // elsewhere; prefer it whenever it is installed.
    // `cargo zigbuild --version` is not accepted by the subcommand; `--help`
    // is the cheapest invocation that exits 0 only when it is actually installed.
    let has_zigbuild = cmd!(sh, "cargo zigbuild --help")
        .quiet()
        .ignore_stdout()
        .run()
        .is_ok();
    if !has_zigbuild && cfg!(target_os = "macos") {
        return musl_check_skip(
            "cargo-zigbuild not installed (required to link musl on macOS)",
            "Run `cargo install cargo-zigbuild` and install zig to enable this gate",
        );
    }

    let build: &[&str] = if has_zigbuild {
        &["zigbuild"]
    } else {
        &["build"]
    };
    eprintln!(
        "--- musl-check: cargo {} --release --target {TARGET} -p miniboxd -p minibox-cli ---",
        build.join(" ")
    );
    cmd!(
        sh,
        "cargo {build...} --release --target {TARGET} -p miniboxd -p minibox-cli"
    )
    .run()
    .context("musl cross-check failed (release cross-build for x86_64-unknown-linux-musl)")?;
    eprintln!("musl-check passed");
    Ok(())
}

/// Report a skipped musl gate with an unmissable banner, or fail hard when
/// `MINIBOX_REQUIRE_MUSL_CHECK` demands the gate actually run.
fn musl_check_skip(reason: &str, remedy: &str) -> Result<()> {
    if musl_check_required() {
        anyhow::bail!(
            "musl-check: REQUIRED but did not run — {reason}. \
             {remedy}, or unset MINIBOX_REQUIRE_MUSL_CHECK to allow a skip."
        );
    }
    eprintln!(
        "\n\
         ################################################################\n\
         # musl-check: SKIPPED — {reason}\n\
         # This gate did NOT run. Link-time musl failures will not be\n\
         # caught locally and may only surface in CI.\n\
         # {remedy}, or set\n\
         # MINIBOX_REQUIRE_MUSL_CHECK=1 to make this skip fatal.\n\
         ################################################################\n"
    );
    Ok(())
}

/// Returns true if `MINIBOX_REQUIRE_MUSL_CHECK` is set to a truthy value (`1` or
/// `true`). When set, an unrunnable musl gate fails `musl_check` instead of
/// silently skipping it.
fn musl_check_required() -> bool {
    matches!(
        std::env::var("MINIBOX_REQUIRE_MUSL_CHECK").as_deref(),
        Ok("1" | "true")
    )
}

/// Unit tests (any platform, matches CI).
///
/// Runs `--lib` tests for the workspace, plus `--bins` tests for xtask. xtask is
/// a binary crate, so its inline tests live outside `--lib` and need their own
/// run. No integration test files that require Linux root or a running daemon.
/// On Linux, excludes macbox (macOS-only crate) to match CI behavior.
/// Integration and e2e tests have dedicated gates.
///
/// Set `MINIBOX_FAIL_FAST=true` to stop on the first test failure.
pub fn test_unit(sh: &Shell) -> Result<()> {
    let root = sh.current_dir();
    let sh = sh.clone();
    gated(GateId::TestUnit, &root, move || {
        let fail_fast = fail_fast_flag();
        if cfg!(target_os = "macos") {
            cmd!(sh, "cargo nextest run --workspace --lib {fail_fast...}")
                .run()
                .context("nextest workspace --lib tests failed")?;
        } else {
            cmd!(
                sh,
                "cargo nextest run --workspace --exclude macbox --lib {fail_fast...}"
            )
            .run()
            .context("nextest workspace --lib tests failed")?;
        }
        cmd!(sh, "cargo nextest run -p xtask --bins {fail_fast...}")
            .run()
            .context("nextest xtask --bins tests failed")?;
        check_minibox_testsuite_has_tests(&sh)?;
        Ok(())
    })
}

/// Zero-test guard for `minibox-testsuite` inline unit tests.
///
/// Running `cargo nextest run -p minibox-testsuite` through the `--workspace
/// --lib` invocation in `test_unit` does not catch a per-package zero-test
/// case: `--no-tests=fail` on a workspace run succeeds as long as *any* other
/// package has tests, silently masking `minibox-testsuite` losing all of its
/// inline tests (e.g. from a stray `#[cfg(...)]` gate or a broken
/// `conformance_test!` macro expansion).
///
/// This dedicated `-p minibox-testsuite` invocation with `--no-tests=fail`
/// (available since nextest 0.9.112) closes the gap: nextest exits 1 if the
/// package contributes zero matched tests, making what would otherwise look
/// like a pass into a hard build failure.
fn check_minibox_testsuite_has_tests(sh: &Shell) -> Result<()> {
    cmd!(sh, "cargo nextest run --no-tests=fail -p minibox-testsuite")
        .run()
        .context(
            "minibox-testsuite zero-test guard: no tests ran for \
             `-p minibox-testsuite`; a cfg gate or broken conformance_test! \
             expansion may have silently removed all inline tests",
        )
}

/// Conformance suite: builds and runs the `minibox-testsuite` harness.
///
/// The harness executes all adapter conformance tests and emits JSON + `JUnit` XML
/// reports to `artifacts/conformance/` via the `generate-report` binary.
///
/// Set `CONFORMANCE_ADAPTER=<name>` to restrict to a single adapter.
/// Set `CONFORMANCE_ARTIFACT_DIR=<path>` to override the output directory.
pub fn test_conformance(sh: &Shell) -> Result<ConformanceResult> {
    // Build the harness binaries first so errors surface before test execution.
    cmd!(sh, "cargo build --release -p minibox-testsuite --bins")
        .run()
        .context("failed to build minibox-testsuite")?;

    // Run the full suite via `run-conformance` (fast, exits 1 on failure).
    let output = cmd!(
        sh,
        "cargo run --release -p minibox-testsuite --bin run-conformance"
    )
    .output()
    .context("run-conformance failed to launch")?;

    // Surface test output regardless of pass/fail.
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stdout.trim().is_empty() {
        eprint!("{stdout}");
    }
    if !stderr.trim().is_empty() {
        eprint!("{stderr}");
    }

    if !output.status.success() {
        anyhow::bail!("conformance tests failed");
    }

    // Generate JSON + JUnit XML reports.
    let report_output = cmd!(
        sh,
        "cargo run --release -p minibox-testsuite --bin generate-report"
    )
    .output()
    .context("generate-report failed to launch")?;

    if !report_output.status.success() {
        let code = report_output
            .status
            .code()
            .map_or_else(|| "signal".to_string(), |c| c.to_string());
        let stderr = String::from_utf8_lossy(&report_output.stderr);
        let stdout = String::from_utf8_lossy(&report_output.stdout);
        anyhow::bail!("generate-report exited with {code}\nstderr: {stderr}\nstdout: {stdout}");
    }

    let report_stdout = String::from_utf8_lossy(&report_output.stdout);
    for line in report_stdout.lines() {
        if line.starts_with("conformance:") {
            if let Some(rest) = line.strip_prefix("conformance:json=") {
                eprintln!("  report.json  : {rest}");
            } else if let Some(rest) = line.strip_prefix("conformance:junit=") {
                eprintln!("  report.junit : {rest}");
            } else if let Some(rest) = line.strip_prefix("conformance:summary ") {
                eprintln!("  summary      : {rest}");
            }
        }
    }

    let result = parse_conformance_result(&sh.current_dir(), &report_stdout)?;
    eprintln!("conformance suite passed");
    Ok(result)
}

fn parse_conformance_result(root: &Path, report_stdout: &str) -> Result<ConformanceResult> {
    let reported_path = report_stdout
        .lines()
        .find_map(|line| line.strip_prefix("conformance:json="))
        .context("generate-report did not emit a conformance JSON path")?;
    let reported_path = Path::new(reported_path);
    let json_path = if reported_path.is_absolute() {
        reported_path.to_path_buf()
    } else {
        root.join(reported_path)
    };
    let contents = fs::read(&json_path).with_context(|| {
        format!(
            "failed to read conformance result at {}",
            json_path.display()
        )
    })?;
    serde_json::from_slice(&contents).with_context(|| {
        format!(
            "failed to parse conformance result at {}",
            json_path.display()
        )
    })
}

/// krun adapter conformance tests (macOS HVF / Linux KVM, requires `MINIBOX_KRUN_TESTS=1`).
///
/// Run serially — parallel krun invocations collide on the VM hypervisor socket.
pub fn test_krun_conformance(sh: &Shell) -> Result<()> {
    // smolvm must be on PATH for krun conformance tests to succeed.
    if cmd!(sh, "which smolvm").quiet().run().is_err() {
        eprintln!("skipping krun conformance: smolvm not found on PATH");
        return Ok(());
    }
    let _env = sh.push_env("MINIBOX_KRUN_TESTS", "1");
    cmd!(
        sh,
        "cargo test -p macbox --test krun_conformance_tests -- --test-threads=1"
    )
    .run()
    .context("krun_conformance_tests failed")?;
    cmd!(
        sh,
        "cargo test -p macbox --test krun_adapter_conformance -- --test-threads=1"
    )
    .run()
    .context("krun_adapter_conformance tests failed")?;
    eprintln!("krun conformance suite passed");
    Ok(())
}

/// Turmoil network simulation tests
pub fn test_turmoil(sh: &Shell) -> Result<()> {
    let fail_fast = fail_fast_flag();
    cmd!(
        sh,
        "cargo nextest run -p minibox --test turmoil_network_tests {fail_fast...}"
    )
    .run()
    .context("turmoil network simulation tests failed")?;
    eprintln!("turmoil network simulation tests passed");
    Ok(())
}

/// Runs the Shuttle concurrency suite with deterministic random scheduling.
pub fn test_shuttle(sh: &Shell) -> Result<()> {
    cmd!(
        sh,
        "cargo nextest run -p minibox --test shuttle_concurrency"
    )
    .run()
    .context("shuttle concurrency tests failed")?;
    Ok(())
}

/// Runs the gated release-mode property suites for minibox and its daemon.
pub fn test_property(sh: &Shell) -> Result<()> {
    let root = sh.current_dir();
    let sh = sh.clone();
    gated(GateId::TestProperty, &root, move || {
        cmd!(sh, "cargo test --release -p minibox --test proptest_suite")
            .run()
            .context("minibox property tests failed")?;
        cmd!(
            sh,
            "cargo test --release -p minibox --test daemon_proptest_suite"
        )
        .run()
        .context("daemon property tests failed")?;
        Ok(())
    })
}

/// Proptest property-based tests (cross-platform, consolidated).
pub fn test_quickcheck(sh: &Shell) -> Result<()> {
    cmd!(
        sh,
        "cargo test --release -p minibox --test proptest_properties"
    )
    .run()
    .context("proptest property tests failed")?;
    eprintln!("proptest property tests passed");
    Ok(())
}

/// Cgroup + integration tests (Linux, root required)
///
/// Builds release binaries first, then runs each test suite under `sudo -E`
/// so the tests have the kernel privileges they need (cgroups v2, namespaces).
/// `MINIBOX_TEST_BIN_DIR` is forwarded so helpers can locate `miniboxd`/`mbx`.
pub fn test_integration(sh: &Shell) -> Result<()> {
    require_linux_host("integration")?;

    cmd!(sh, "cargo build --release -p miniboxd -p minibox-cli")
        .run()
        .context("release build failed")?;

    // Build cgroup test binary without running.
    cmd!(
        sh,
        "cargo test --release -p miniboxd --test cgroup_tests --no-run"
    )
    .run()
    .context("failed to build cgroup_tests binary")?;

    // Build integration test binary without running.
    cmd!(
        sh,
        "cargo test --release -p miniboxd --test integration_tests --no-run"
    )
    .run()
    .context("failed to build integration_tests binary")?;

    let target = cargo_target_dir();
    let bin_dir = target.join("release");

    let cgroup_bin = find_test_binary(
        &target.join("release/deps").to_string_lossy(),
        "cgroup_tests",
    )
    .context("could not locate cgroup_tests binary")?;

    let integration_bin = find_test_binary(
        &target.join("release/deps").to_string_lossy(),
        "integration_tests",
    )
    .context("could not locate integration_tests binary")?;

    cmd!(
        sh,
        "sudo -E env MINIBOX_TEST_BIN_DIR={bin_dir} {cgroup_bin} --test-threads=1 --nocapture"
    )
    .run()
    .context("cgroup tests failed")?;

    cmd!(
        sh,
        "sudo -E env MINIBOX_TEST_BIN_DIR={bin_dir} {integration_bin} --test-threads=1 --nocapture --ignored"
    )
    .run()
    .context("integration tests failed")?;

    Ok(())
}

/// Protocol e2e tests — any platform, no root required.
///
/// Starts a real `miniboxd` process and exercises the JSON-over-Unix-socket
/// protocol without Linux namespaces, cgroups, or root. On macOS the daemon
/// dispatches to macbox; on Linux it uses the native adapter (but avoids
/// operations that require root).
///
/// Uses `--release` to match CI behavior and catch optimisation-sensitive bugs.
pub fn test_e2e(sh: &Shell) -> Result<()> {
    // Build daemon + CLI in release mode so find_binary() can locate them.
    cmd!(sh, "cargo build --release -p miniboxd -p minibox-cli")
        .run()
        .context("failed to build miniboxd/mbx for protocol e2e tests")?;
    cmd!(
        sh,
        "cargo test -p miniboxd --test protocol_e2e_tests --release -- --test-threads=1 --nocapture"
    )
    .run()
    .context("protocol e2e tests failed")?;
    eprintln!("protocol e2e tests passed");
    Ok(())
}

/// Build -> push -> pull image round trip against an in-process registry.
///
/// The test binary starts its own in-memory OCI registry on an ephemeral
/// localhost port, so no docker, container or external process is involved.
pub fn test_e2e_image_build(sh: &Shell) -> Result<()> {
    cmd!(
        sh,
        "cargo nextest run -p minibox --test image_build_roundtrip_e2e"
    )
    .run()
    .context("image build round-trip e2e failed")?;
    eprintln!("image build round-trip e2e passed");
    Ok(())
}

/// Pull real third-party images, rebuild, push to an in-process registry and
/// pull back. Needs network access to the upstream registries; `#[ignore]`d
/// in the default suite, so `--run-ignored all` is passed here. Set
/// `E2E_THIRDPARTY_LARGE=1` to include the multi-GB images.
/// Build, push, pull, then boot the pulled image in a smolvm machine.
/// Skips inside the test when `smolvm` is not on PATH.
pub fn test_e2e_image_smolvm(sh: &Shell) -> Result<()> {
    cmd!(
        sh,
        "cargo nextest run -p minibox --test image_smolvm_e2e --run-ignored all"
    )
    .run()
    .context("smolvm image e2e failed")?;
    eprintln!("smolvm image e2e passed");
    Ok(())
}

pub fn test_e2e_image_thirdparty(sh: &Shell) -> Result<()> {
    cmd!(
        sh,
        "cargo nextest run -p minibox --test image_thirdparty_e2e --run-ignored all"
    )
    .run()
    .context("third-party image e2e failed")?;
    eprintln!("third-party image e2e passed");
    Ok(())
}

/// Guard for suites whose test binary is `#![cfg(target_os = "linux")]`.
///
/// `crates/miniboxd/tests/system_tests.rs` carries that attribute at the crate
/// root, so on a non-Linux host the test binary compiles to zero tests. Reaching
/// `sudo` anyway spends a full release build to execute nothing — and once
/// `sudo` *does* authenticate (via a TTY or an askpass helper) the empty run
/// would report success, turning "did not run" into a false pass. Fail fast
/// with the requirement and the supported alternative instead.
fn require_linux_host(suite: &str) -> Result<()> {
    if cfg!(not(target_os = "linux")) {
        anyhow::bail!(
            "{suite} is Linux-only and requires root, but this host is {}. \
             The test binary is gated to Linux and compiles to zero tests here, so \
             there is nothing to run. Use `cargo xtask test-linux` to execute the \
             suite inside a minibox container, or invoke the suite on Linux.",
            std::env::consts::OS,
        );
    }
    Ok(())
}

/// System tests: full-stack daemon+CLI tests (Linux, root, cgroups v2 required).
///
/// Renamed from `test_e2e_suite` — these tests exercise real kernel facilities
/// (namespaces, overlay FS, cgroups v2) and live above integration tests in
/// the tier hierarchy.
pub fn test_system_suite(sh: &Shell) -> Result<()> {
    require_linux_host("system-suite")?;

    cmd!(sh, "cargo build --release")
        .run()
        .context("build failed")?;

    cmd!(
        sh,
        "cargo test -p miniboxd --test system_tests --release --no-run"
    )
    .run()
    .context("failed to build system test binary")?;

    let target = cargo_target_dir();
    let binary = find_test_binary(
        &target.join("release/deps").to_string_lossy(),
        "system_tests",
    )
    .context("could not locate system test binary in target/release/deps")?;

    let bin_dir = target.join("release");
    cmd!(
        sh,
        "sudo -E env MINIBOX_TEST_BIN_DIR={bin_dir} {binary} --test-threads=1 --nocapture"
    )
    .run()
    .context("system tests failed")?;
    Ok(())
}

/// Sandbox contract tests (Linux, root, Docker Hub required)
pub fn test_sandbox(sh: &Shell) -> Result<()> {
    require_linux_host("sandbox")?;

    cmd!(sh, "cargo build --release")
        .run()
        .context("build failed")?;

    cmd!(
        sh,
        "cargo test -p miniboxd --test sandbox_tests --release --no-run"
    )
    .run()
    .context("failed to build sandbox test binary")?;

    let target = cargo_target_dir();
    let binary = find_test_binary(
        &target.join("release/deps").to_string_lossy(),
        "sandbox_tests",
    )
    .context("could not locate sandbox test binary in target/release/deps")?;

    let bin_dir = target.join("release");
    cmd!(
        sh,
        "sudo -E env MINIBOX_TEST_BIN_DIR={bin_dir} {binary} --test-threads=1 --ignored --nocapture"
    )
    .run()
    .context("sandbox tests failed")?;
    Ok(())
}

/// Full HTML + lcov coverage report for local inspection and CI upload.
///
/// Runs `cargo llvm-cov nextest` on the two main crates and writes:
/// - `target/coverage/html/` — browseable HTML (open `index.html`)
/// - `target/coverage/lcov.info` — lcov format for codecov/CI badge upload
///
/// Pass `--open` to open the HTML report on macOS after generation.
/// Pass `--lcov-only` to skip HTML (faster, for CI).
/// Pass `--html-only` to skip lcov (default for local dev).
pub fn coverage(sh: &Shell, open: bool, lcov_only: bool, html_only: bool) -> Result<()> {
    let cov_dir = sh.current_dir().join("target/coverage");
    std::fs::create_dir_all(&cov_dir).context("create target/coverage dir")?;

    if !lcov_only {
        let html_dir = cov_dir.join("html");
        cmd!(
            sh,
            "cargo llvm-cov nextest -p minibox -p minibox-core --features test-utils --html --output-dir {html_dir}"
        )
        .run()
        .context("cargo llvm-cov nextest --html failed (is cargo-llvm-cov installed?)")?;

        eprintln!(
            "coverage: HTML report → file://{}/index.html",
            html_dir.display()
        );

        if open && cfg!(target_os = "macos") {
            let index = html_dir.join("index.html");
            cmd!(sh, "open {index}").run().ok();
        }
    }

    if !html_only {
        let lcov_path = cov_dir.join("lcov.info");
        cmd!(
            sh,
            "cargo llvm-cov nextest -p minibox -p minibox-core --features test-utils --lcov --output-path {lcov_path}"
        )
        .run()
        .context("cargo llvm-cov nextest --lcov failed")?;

        eprintln!("coverage: lcov         → {}", lcov_path.display());
    }

    Ok(())
}

/// Coverage-check gate: run llvm-cov on the handler module and fail when
/// function coverage drops below the threshold.
///
/// Uses `--json --summary-only` which emits a JSON document to stdout
/// containing per-file function coverage summaries. We aggregate all files
/// under `daemon/handler/` (the module was split from a single `handler.rs`
/// into `handler/mod.rs` + submodules) and compute a combined function
/// coverage percentage.
///
/// # Threshold rationale
///
/// The report aggregates all functions in `daemon/handler/`, including
/// compiler-generated async state-machine closures. The threshold therefore
/// protects the handler module's observable behavior rather than serving as a
/// line-coverage target.
///
/// The published 80% function-coverage threshold is intentionally enforced in
/// CI on Linux, where `cargo llvm-cov` and the complete test selection run.
pub fn coverage_check(sh: &Shell) -> Result<()> {
    const THRESHOLD: f64 = 80.0;

    let output = cmd!(
        sh,
        "cargo llvm-cov nextest --package minibox --features test-utils --json --summary-only"
    )
    .ignore_status()
    .output()
    .context("failed to spawn cargo llvm-cov nextest")?;

    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!(
            "cargo llvm-cov nextest exited with {}\nstdout:\n{}\nstderr:\n{}",
            output.status,
            stdout.trim(),
            stderr.trim()
        );
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let result = parse_handler_fn_coverage(&stdout).with_context(|| {
        // Include a snippet of the JSON to aid debugging when the schema changes.
        let preview: String = stdout.chars().take(500).collect();
        format!(
            "could not extract handler module coverage from llvm-cov output \
             (no files matching `daemon/handler/`). JSON preview:\n{preview}"
        )
    })?;

    let status = if result.percent >= THRESHOLD {
        "PASS"
    } else {
        "FAIL"
    };

    // Per-file breakdown for visibility.
    for (name, count, covered) in &result.per_file {
        let pct = if *count > 0 {
            *covered as f64 / *count as f64 * 100.0
        } else {
            0.0
        };
        eprintln!("  {name}: {covered}/{count} fns ({pct:.1}%)");
    }
    eprintln!(
        "handler module function coverage: {:.2}% ({}/{} fns) \
         [threshold: {THRESHOLD:.2}%] [{status}]",
        result.percent, result.covered, result.count,
    );

    if result.percent < THRESHOLD {
        anyhow::bail!(
            "handler module function coverage {:.2}% ({}/{} fns) \
             is below the {THRESHOLD:.2}% threshold",
            result.percent,
            result.covered,
            result.count,
        );
    }

    Ok(())
}

/// Warn (non-fatal) if generated artifacts are tracked by git.
///
/// Checks for files under `target/`, `artifacts/`, `traces/`, or with `.profraw`/`.crate`
/// extensions that should never be committed. Prints a warning for each found file but does
/// not fail — callers that need a hard failure should use `check_repo_cleanliness_strict`.
pub fn check_repo_cleanliness(sh: &Shell) {
    let patterns = &[
        "target/",
        "artifacts/conformance/",
        "traces/",
        "*.profraw",
        "*.crate",
    ];

    let output = cmd!(sh, "git ls-files")
        .output()
        .unwrap_or_else(|_| std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: vec![],
            stderr: vec![],
        });

    let tracked = String::from_utf8_lossy(&output.stdout);
    let mut found: Vec<&str> = Vec::new();

    for line in tracked.lines() {
        for pat in patterns {
            let matches = if pat.ends_with('/') {
                line.starts_with(pat) || line.contains(&format!("/{pat}"))
            } else if pat.starts_with("*.") {
                let ext = pat.trim_start_matches('*');
                line.ends_with(ext)
            } else {
                line == *pat
            };
            if matches {
                found.push(line);
                break;
            }
        }
    }

    if !found.is_empty() {
        eprintln!("warning: the following generated artifacts are tracked by git:");
        for f in &found {
            eprintln!("  {f}");
        }
        eprintln!("warning: run `git rm -r --cached <path>` to untrack them (see issue #154)");
    }
}

/// Aggregated handler module coverage result.
struct HandlerCoverage {
    /// Total function symbols across all handler files.
    count: u64,
    /// Covered function symbols across all handler files.
    covered: u64,
    /// Combined percentage (covered / count * 100).
    percent: f64,
    /// Per-file breakdown: (short filename, count, covered).
    per_file: Vec<(String, u64, u64)>,
}

/// Parse function coverage for the `daemon/handler/` module from
/// `cargo llvm-cov nextest --json --summary-only` stdout.
///
/// The JSON schema (llvm.coverage.json.export v3) looks like:
/// ```json
/// {"data":[{"files":[
///   {"filename":"…/daemon/handler/mod.rs",
///    "summary":{"functions":{"count":80,"covered":50,"percent":62.5}}},
///   {"filename":"…/daemon/handler/run.rs",
///    "summary":{"functions":{"count":30,"covered":20,"percent":66.7}}}
/// ]}]}
/// ```
///
/// We aggregate `functions.count` and `functions.covered` across every
/// file whose path contains `daemon/handler/`, then compute a combined
/// percentage.
fn parse_handler_fn_coverage(output: &str) -> Option<HandlerCoverage> {
    let root: serde_json::Value = serde_json::from_str(output).ok()?;

    let files = root
        .get("data")?
        .as_array()?
        .first()?
        .get("files")?
        .as_array()?;

    let mut total_count: u64 = 0;
    let mut total_covered: u64 = 0;
    let mut per_file: Vec<(String, u64, u64)> = Vec::new();

    for file in files {
        let filename = file.get("filename")?.as_str()?;
        if !filename.contains("daemon/handler/") {
            continue;
        }

        let fns = file.get("summary")?.get("functions")?;
        let count = fns.get("count")?.as_u64()?;
        let covered = fns.get("covered")?.as_u64()?;

        // Short name: everything after the last `daemon/`.
        let short = filename
            .rfind("daemon/")
            .map_or(filename, |i| &filename[i..]);

        total_count += count;
        total_covered += covered;
        per_file.push((short.to_string(), count, covered));
    }

    if total_count == 0 {
        return None;
    }

    let percent = total_covered as f64 / total_count as f64 * 100.0;

    Some(HandlerCoverage {
        count: total_count,
        covered: total_covered,
        percent,
        per_file,
    })
}

/// Source text of this file, embedded at compile time so the `test_unit` drift
/// guard below can inspect the live implementation rather than a stale copy.
#[cfg(test)]
const GATES_SOURCE: &str = include_str!("gates.rs");

/// Extracts the body of `pub fn test_unit` from `gates.rs` source text.
///
/// Returns the substring from the `pub fn test_unit(` signature up to (but not
/// including) the next top-level `pub fn` declaration. Used only by the
/// `test_unit_invokes_expected_crate_set` tripwire test below.
#[cfg(test)]
fn extract_test_unit_body(source: &str) -> Option<&str> {
    let start = source.find("pub fn test_unit(")?;
    let after_start = &source[start..];
    // Find the next `pub fn` after the opening one, marking the end of this fn.
    let next_fn_offset = after_start[1..].find("\npub fn ")? + 1;
    Some(&after_start[..next_fn_offset])
}

/// Extracts the body of `pub fn pre_commit` from `gates.rs` source text.
///
/// Returns the substring from the `pub fn pre_commit(` signature up to (but not
/// including) the next top-level `pub fn` declaration.
#[cfg(test)]
fn extract_pre_commit_body(source: &str) -> Option<&str> {
    let start = source.find("pub fn pre_commit(")?;
    let after_start = &source[start..];
    let next_fn_offset = after_start[1..].find("\npub fn ")? + 1;
    Some(&after_start[..next_fn_offset])
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::{
        GATES_SOURCE, cfg_predicate_has_test, extract_pre_commit_body, extract_test_unit_body,
        musl_check_required, nextest_output_is_zero_tests, parse_conformance_result,
        parse_handler_fn_coverage, phase_2_skipped,
    };
    use std::path::PathBuf;

    /// Serialize env-mutating tests (Rust 2024: `set_var`/`remove_var` are unsafe).
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn rustqual_parameter_policy_remains_strict() {
        let workspace_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask manifest must be beneath workspace root");
        let max_parameters = |path: &std::path::Path| {
            let source = std::fs::read_to_string(path)
                .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
            let config: toml::Value = toml::from_str(&source)
                .unwrap_or_else(|error| panic!("parse {}: {error}", path.display()));
            config["srp"]["max_parameters"]
                .as_integer()
                .unwrap_or_else(|| panic!("missing srp.max_parameters in {}", path.display()))
        };

        assert_eq!(
            max_parameters(&workspace_root.join("rustqual.toml")),
            5,
            "workspace analysis must retain the strict global parameter threshold"
        );
        assert_eq!(
            max_parameters(&workspace_root.join("crates/minibox/rustqual.toml")),
            5,
            "the minibox crate must retain the strict parameter threshold"
        );
    }

    #[test]
    fn phase_2_skipped_true_values() {
        let _g = ENV_LOCK.lock().expect("env lock");
        for val in ["1", "true"] {
            // SAFETY: serialized via ENV_LOCK; no other thread reads this var.
            unsafe { std::env::set_var("SKIP_PHASE_2", val) };
            assert!(phase_2_skipped(), "expected true for {val:?}");
        }
        // SAFETY: same guard
        unsafe { std::env::remove_var("SKIP_PHASE_2") };
    }

    #[test]
    fn phase_2_skipped_false_values() {
        let _g = ENV_LOCK.lock().expect("env lock");
        for val in ["0", "false", "yes", ""] {
            // SAFETY: serialized via ENV_LOCK
            unsafe { std::env::set_var("SKIP_PHASE_2", val) };
            assert!(!phase_2_skipped(), "expected false for {val:?}");
        }
        // SAFETY: same guard
        unsafe { std::env::remove_var("SKIP_PHASE_2") };
    }

    #[test]
    fn phase_2_skipped_unset_is_false() {
        let _g = ENV_LOCK.lock().expect("env lock");
        // SAFETY: serialized via ENV_LOCK
        unsafe { std::env::remove_var("SKIP_PHASE_2") };
        assert!(!phase_2_skipped());
    }

    /// Regression: `restamp_staged_docs` used to feed staged *deletions* to
    /// `git add -u`, which aborts the whole commit with "pathspec did not match
    /// any files". That made any commit removing a file under `docs/`
    /// impossible to land through the pre-commit gate.
    #[test]
    fn staged_doc_paths_excludes_staged_deletions() {
        use xshell::Shell;

        let dir = tempfile::tempdir().expect("temp dir");
        let root = dir.path();
        let sh = Shell::new().expect("shell");
        // A surrounding git hook exports GIT_DIR / GIT_INDEX_FILE / GIT_WORK_TREE
        // for the real repository; pin them to the fixture so the code under test
        // sees the fixture instead.
        sh.set_var("GIT_DIR", root.join(".git"));
        sh.set_var("GIT_WORK_TREE", root);
        sh.set_var("GIT_INDEX_FILE", root.join(".git/index"));

        let git = |args: &str| {
            let out = crate::utils::git_command()
                .args(args.split_whitespace())
                .current_dir(root)
                .output()
                .expect("git runs");
            assert!(
                out.status.success(),
                "git {args} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };

        git("init -q");
        git("config user.email test@example.com");
        git("config user.name test");

        std::fs::create_dir_all(root.join("docs/core")).expect("docs/core");
        std::fs::write(root.join("docs/core/KEPT.md"), "kept\n").expect("write kept");
        std::fs::write(root.join("docs/core/GONE.md"), "gone\n").expect("write gone");
        std::fs::write(root.join("README.md"), "not a doc\n").expect("write readme");
        git("add -A");
        git("commit -q -m seed");

        // Stage an edit to one doc and the deletion of the other.
        std::fs::write(root.join("docs/core/KEPT.md"), "kept\nedited\n").expect("edit kept");
        git("add docs/core/KEPT.md");
        git("rm -q docs/core/GONE.md");

        let staged = super::staged_doc_paths(&sh, root).expect("collect staged docs");

        assert_eq!(
            staged,
            vec![PathBuf::from("docs/core/KEPT.md")],
            "the deleted doc must be filtered out or `git add -u` fails the commit"
        );
    }

    #[test]
    fn musl_check_required_true_values() {
        let _g = ENV_LOCK.lock().expect("env lock");
        for val in ["1", "true"] {
            // SAFETY: serialized via ENV_LOCK; no other thread reads this var.
            unsafe { std::env::set_var("MINIBOX_REQUIRE_MUSL_CHECK", val) };
            assert!(musl_check_required(), "expected true for {val:?}");
        }
        // SAFETY: same guard
        unsafe { std::env::remove_var("MINIBOX_REQUIRE_MUSL_CHECK") };
    }

    #[test]
    fn musl_check_required_false_values() {
        let _g = ENV_LOCK.lock().expect("env lock");
        for val in ["0", "false", "yes", ""] {
            // SAFETY: serialized via ENV_LOCK
            unsafe { std::env::set_var("MINIBOX_REQUIRE_MUSL_CHECK", val) };
            assert!(!musl_check_required(), "expected false for {val:?}");
        }
        // SAFETY: same guard
        unsafe { std::env::remove_var("MINIBOX_REQUIRE_MUSL_CHECK") };
    }

    #[test]
    fn musl_check_required_unset_is_false() {
        let _g = ENV_LOCK.lock().expect("env lock");
        // SAFETY: serialized via ENV_LOCK
        unsafe { std::env::remove_var("MINIBOX_REQUIRE_MUSL_CHECK") };
        assert!(!musl_check_required());
    }

    #[test]
    fn cfg_predicate_has_test_matches_plain_cfg_test() {
        assert!(cfg_predicate_has_test("#[cfg(test)]"));
    }

    #[test]
    fn cfg_predicate_has_test_matches_compound_predicate() {
        assert!(cfg_predicate_has_test(
            r#"#[cfg(all(test, feature = "registry"))]"#
        ));
        assert!(cfg_predicate_has_test("#[cfg(any(test, doctest))]"));
    }

    #[test]
    fn cfg_predicate_has_test_ignores_test_like_feature_names() {
        assert!(!cfg_predicate_has_test(r#"#[cfg(feature = "test_thing")]"#));
        assert!(!cfg_predicate_has_test(r#"#[cfg(feature = "testing")]"#));
        assert!(!cfg_predicate_has_test(r#"#[cfg(target_os = "linux")]"#));
    }

    /// Tripwire: `test_unit` (the implementation of `cargo xtask test unit`,
    /// the canonical workspace library test command
    /// command per README.md/CLAUDE.md) must keep invoking `cargo nextest run
    /// --workspace --lib`, and the only crate ever excluded from that run must
    /// be the explicit, expected set below.
    ///
    /// `test_unit` deliberately does *not* enumerate crates with `-p` flags —
    /// it runs `--workspace` so newly added workspace members are picked up
    /// automatically. That means the only way a crate's tests can silently
    /// stop running is via a `--exclude` flag (or a switch away from
    /// `--workspace` entirely). This test parses the live `test_unit` source
    /// and asserts:
    ///   1. every macOS/non-macOS branch still runs `cargo nextest run
    ///      --workspace --lib`
    ///   2. the set of `--exclude <crate>` flags used exactly matches
    ///      `EXPECTED_EXCLUDED_CRATES`
    ///
    /// If this test fails: either `test_unit`'s invoked set changed
    /// intentionally (update `EXPECTED_EXCLUDED_CRATES` to match, with a
    /// comment explaining why) or a crate/binary was accidentally dropped
    /// from the unit test run (fix `test_unit` instead of the expected list).
    #[test]
    fn test_unit_invokes_expected_crate_set() {
        // macbox is macOS-only (VM adapter crate); it is excluded from the
        // non-macOS nextest invocation because it does not compile there.
        const EXPECTED_EXCLUDED_CRATES: &[&str] = &["macbox"];

        let body = extract_test_unit_body(GATES_SOURCE)
            .expect("could not locate `pub fn test_unit` in gates.rs source");

        // Both branches (macOS and non-macOS) must run the full workspace's
        // lib tests — this is what makes `--workspace` (not an explicit `-p`
        // list) the crate-drift-resistant invocation shape.
        let workspace_lib_invocations = body.matches("--workspace").count();
        assert!(
            workspace_lib_invocations >= 2,
            "test_unit must invoke `cargo nextest run --workspace --lib` on both \
             the macOS and non-macOS branches; found {workspace_lib_invocations} \
             `--workspace` occurrence(s) in:\n{body}"
        );
        assert!(
            body.contains("--lib"),
            "test_unit must run `--lib` tests; not found in:\n{body}"
        );

        // Collect every `--exclude <name>` token that appears in the body.
        let mut excluded: Vec<&str> = Vec::new();
        let mut rest = body;
        while let Some(idx) = rest.find("--exclude ") {
            let after = &rest[idx + "--exclude ".len()..];
            let name = after
                .split(|c: char| c.is_whitespace() || c == '"')
                .find(|s| !s.is_empty())
                .unwrap_or("");
            if !name.is_empty() {
                excluded.push(name);
            }
            rest = &after[name.len()..];
        }
        excluded.sort_unstable();
        excluded.dedup();

        let mut expected: Vec<&str> = EXPECTED_EXCLUDED_CRATES.to_vec();
        expected.sort_unstable();

        assert_eq!(
            excluded, expected,
            "test_unit's --exclude set drifted from the expected tripwire list — \
             a crate was silently added to or removed from the unit test run. \
             found excludes: {excluded:?}, expected: {expected:?}"
        );
    }

    /// Multi-file handler module: aggregates counts across submodules.
    #[test]
    fn aggregates_across_handler_submodules() {
        let sample = r#"{"data":[{"files":[
            {"filename":"/src/daemon/handler/mod.rs","summary":{"functions":{"count":80,"covered":50,"percent":62.5}}},
            {"filename":"/src/daemon/handler/run.rs","summary":{"functions":{"count":20,"covered":14,"percent":70.0}}},
            {"filename":"/src/daemon/handler/exec.rs","summary":{"functions":{"count":100,"covered":60,"percent":60.0}}},
            {"filename":"/src/daemon/state.rs","summary":{"functions":{"count":50,"covered":50,"percent":100.0}}}
        ]}]}"#;
        let result =
            parse_handler_fn_coverage(sample).expect("should aggregate handler/ submodules");
        // 80+20+100 = 200 total, 50+14+60 = 124 covered → 62.0%
        assert_eq!(result.count, 200);
        assert_eq!(result.covered, 124);
        assert!(
            (result.percent - 62.0).abs() < 0.01,
            "expected 62.0%, got {:.2}%",
            result.percent
        );
        assert_eq!(result.per_file.len(), 3, "state.rs should be excluded");
    }

    /// Single handler/mod.rs file (legacy-compatible path).
    #[test]
    fn single_handler_mod_file() {
        let sample = r#"{"data":[{"files":[
            {"filename":"/path/to/daemon/handler/mod.rs","summary":{"branches":{"count":0,"covered":0,"notcovered":0,"percent":0.0},"functions":{"count":205,"covered":84,"percent":40.97},"lines":{"count":3748,"covered":1532,"percent":40.88}}}
        ]}]}"#;
        let result = parse_handler_fn_coverage(sample).expect("should parse single handler/mod.rs");
        assert!(
            (result.percent - 40.97).abs() < 0.02,
            "expected ~40.97%, got {:.2}%",
            result.percent
        );
    }

    /// The parser preserves an exact 61% value below the enforcement threshold.
    #[test]
    fn recognises_61_percent() {
        let sample = r#"{"data":[{"files":[
            {"filename":"/path/to/daemon/handler/mod.rs","summary":{"functions":{"count":100,"covered":61,"percent":61.0}}}
        ]}]}"#;
        let result = parse_handler_fn_coverage(sample).expect("should find 61.0%");
        assert!(
            (result.percent - 61.0).abs() < 0.001,
            "expected 61.0%, got {:.2}%",
            result.percent
        );
    }

    /// JSON without any handler/ files returns None.
    #[test]
    fn ignores_unrelated_files() {
        let sample = r#"{"data":[{"files":[
            {"filename":"/path/to/mocks.rs","summary":{"functions":{"count":71,"covered":66,"percent":92.96}}}
        ]}]}"#;
        assert!(parse_handler_fn_coverage(sample).is_none());
    }

    /// Empty or invalid input returns None.
    #[test]
    fn returns_none_on_empty_input() {
        assert!(parse_handler_fn_coverage("").is_none());
        assert!(parse_handler_fn_coverage("not json").is_none());
    }

    /// Zero-test guard: `nextest_output_is_zero_tests` detects all known
    /// nextest "no tests ran" output patterns and rejects normal-run output.
    #[test]
    fn nextest_zero_tests_detected_from_output() {
        // Patterns that indicate zero tests ran.
        assert!(
            nextest_output_is_zero_tests("0 tests run in 0.02s"),
            "should detect '0 tests run'"
        );
        assert!(
            nextest_output_is_zero_tests("no tests ran"),
            "should detect 'no tests ran'"
        );
        assert!(
            nextest_output_is_zero_tests("no tests to run"),
            "should detect 'no tests to run'"
        );
        // Multi-line output — the zero marker is on one of the lines.
        assert!(
            nextest_output_is_zero_tests("building tests...\n0 tests run in 0.01s\n"),
            "should detect zero marker in multi-line output"
        );
        // Normal-run output must NOT be flagged as zero-tests.
        assert!(
            !nextest_output_is_zero_tests("1 tests run in 0.50s"),
            "should not flag a run with ≥1 tests"
        );
        assert!(
            !nextest_output_is_zero_tests("42 tests run, 0 failed"),
            "should not flag a run with ≥1 tests even when 0 failed"
        );
        assert!(
            !nextest_output_is_zero_tests(""),
            "empty output should not be flagged"
        );
    }

    /// Tripwire: `check_minibox_testsuite_has_tests` must use `--no-tests=fail`
    /// with `-p minibox-testsuite` to close the per-package zero-test gap that
    /// the workspace `--workspace --lib` run cannot catch on its own.
    ///
    /// If this test fails: either the guard was accidentally removed (restore
    /// `check_minibox_testsuite_has_tests` and its call from `test_unit`) or
    /// a refactor renamed/moved it (update the searched text to match).
    #[test]
    fn minibox_testsuite_zero_test_guard_present() {
        assert!(
            GATES_SOURCE.contains("--no-tests=fail"),
            "gates.rs must contain `--no-tests=fail` to guard against silent \
             zero-test runs for `-p minibox-testsuite`"
        );
        assert!(
            GATES_SOURCE.contains("--no-tests=fail -p minibox-testsuite")
                || (GATES_SOURCE.contains("--no-tests=fail")
                    && GATES_SOURCE.contains("-p minibox-testsuite")),
            "the --no-tests=fail flag and -p minibox-testsuite must appear \
             together in the zero-test guard invocation"
        );
        // The guard function must be called from test_unit so the gate
        // actually runs in the standard unit-test flow.
        let body = extract_test_unit_body(GATES_SOURCE)
            .expect("could not locate `pub fn test_unit` in gates.rs source");
        assert!(
            body.contains("check_minibox_testsuite_has_tests"),
            "`test_unit` must call `check_minibox_testsuite_has_tests` — \
             without it, a zero-test minibox-testsuite is silently ignored"
        );
    }

    /// `pre_commit` must compile on every commit, not only when Rust is staged.
    ///
    /// The gate once wrapped clippy and the architecture check in
    /// `if rust_staged`, so a docs- or config-only commit printed
    /// "pre-commit checks passed" without compiling a single line. Formatting
    /// and re-staging legitimately stay staged-scoped; these two must not.
    ///
    /// If this test fails: a compile step was re-gated behind
    /// `staged_rust_files()`, so the hook can report success while verifying
    /// nothing.
    #[test]
    fn pre_commit_compiles_unconditionally() {
        let body = extract_pre_commit_body(GATES_SOURCE)
            .expect("could not locate `pub fn pre_commit` in gates.rs source");

        // Anchor on the end of the staged-scoped block. `restage_staged_rust` is
        // its last statement, and the block closes at a 4-space `}`. Anything
        // past that brace is unconditional; anything before it is still gated.
        const RESTAGE: &str = "restage_staged_rust(sh, &staged_before)?;";
        let restage_end = body
            .find(RESTAGE)
            .map(|i| i + RESTAGE.len())
            .expect("pre-commit must still re-stage formatted Rust");
        let block_end = body[restage_end..]
            .find("\n    }")
            .map(|i| restage_end + i)
            .expect("the `if rust_staged` block must close after re-staging");

        let clippy = body
            .find("cargo clippy")
            .expect("pre-commit must run clippy");
        let architecture = body
            .find("crate::architecture::run")
            .expect("pre-commit must run the architecture guard");

        assert!(
            clippy > block_end,
            "cargo clippy must appear after the `if rust_staged` block closes in \
             `pre_commit` — inside it, a docs- or config-only commit reports \
             success without compiling anything"
        );
        assert!(
            architecture > block_end,
            "the architecture guard must appear after the `if rust_staged` block \
             closes in `pre_commit` — see the clippy assertion above"
        );
    }

    #[test]
    fn conformance_report_output_returns_typed_result() {
        use minibox_testsuite::harness::{
            ConformanceArtifacts, ConformanceResult, ConformanceSummary, TestCategory, TestResult,
            TestRunResult,
        };

        let root = tempfile::tempdir().expect("temporary workspace");
        let report_path = root.path().join("conformance.json");
        let result = ConformanceResult {
            report_version: "1.0".to_string(),
            generated_at: "2026-08-27T12:00:00Z".to_string(),
            summary: ConformanceSummary {
                total: 1,
                passed: 0,
                failed: 1,
                skipped: 0,
                duration_ms: 42,
                success: false,
            },
            outcomes: vec![TestRunResult {
                id: "registry::pull".to_string(),
                name: "pull".to_string(),
                adapter: "registry".to_string(),
                category: TestCategory::Integration,
                result: TestResult::Fail {
                    reason: "registry unavailable".to_string(),
                },
                duration_ms: 42,
                failures: vec!["registry unavailable".to_string()],
            }],
            artifacts: ConformanceArtifacts {
                json: report_path.clone(),
                junit: root.path().join("conformance.xml"),
                markdown: root.path().join("conformance.md"),
            },
        };
        std::fs::write(
            &report_path,
            serde_json::to_vec(&result).expect("serialize fixture"),
        )
        .expect("write fixture");

        let parsed = parse_conformance_result(
            root.path(),
            "conformance:json=conformance.json\nconformance:summary 0/1 passed\n",
        )
        .expect("parse typed result");

        assert_eq!(parsed.summary.duration_ms, 42);
        assert_eq!(parsed.outcomes, result.outcomes);
        assert_eq!(parsed.artifacts, result.artifacts);
    }

    /// The published handler-coverage threshold remains enforceable.
    #[test]
    fn coverage_threshold_is_80_percent() {
        const THRESHOLD: f64 = 80.0;
        let sample = r#"{"data":[{"files":[
            {"filename":"/path/to/daemon/handler/mod.rs","summary":{"functions":{"count":100,"covered":80,"percent":80.0}}}
        ]}]}"#;
        let result = parse_handler_fn_coverage(sample).expect("should parse 80.0%");
        assert!(
            result.percent >= THRESHOLD,
            "80.0% must satisfy the {THRESHOLD}% threshold; got {:.2}%",
            result.percent
        );
    }
}

/// Returns true if any staged files live under an agent config directory.
fn staged_agent_files(sh: &Shell) -> Result<bool> {
    let staged = cmd!(sh, "git diff --cached --name-only")
        .output()
        .context("git diff --cached failed")?;
    let staged = String::from_utf8_lossy(&staged.stdout);
    Ok(staged
        .lines()
        .any(|l| AGENT_DIRS.iter().any(|d| l.starts_with(d))))
}

/// Lint staged agent config files:
///   - `.json`  → parse with `serde_json` and report errors
///   - `.md`    → check required frontmatter keys (name, description)
///   - `.yaml`/`.yml` inside agent dirs → check with actionlint if in `.github/`, else YAML parse
pub fn agentlint_staged(sh: &Shell) -> Result<()> {
    let staged = cmd!(sh, "git diff --cached --name-only")
        .output()
        .context("git diff --cached failed")?;
    let staged = String::from_utf8_lossy(&staged.stdout);

    let agent_files: Vec<String> = staged
        .lines()
        .filter(|l| AGENT_DIRS.iter().any(|d| l.starts_with(d)))
        .map(std::string::ToString::to_string)
        .collect();

    agentlint_check(&agent_files)
}

/// Lint all agent config files on disk (not just staged).
// qual:allow(iosp) reason: "repo-wide lint orchestration: walks filesystem and delegates to linters"
pub fn agentlint_all() -> Result<()> {
    let mut files = Vec::new();
    for dir in AGENT_DIRS {
        let dir_path = Path::new(dir);
        if dir_path.is_dir() {
            collect_files_recursive(dir_path, &mut files);
        }
    }
    agentlint_check(&files)
}

// qual:allow(iosp) reason: "filesystem traversal helper"
fn collect_files_recursive(dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files_recursive(&path, out);
        } else {
            out.push(path.to_string_lossy().to_string());
        }
    }
}

/// Load the set of top-level `cargo xtask <command>` names this workspace
/// recognizes, from `xtask/schema/cli.schema.json`'s `$defs.commands` keys.
///
/// Returns `None` (never an error) if the schema is missing or unparsable —
/// this check is best-effort agent-doc hygiene, not a hard dependency on the
/// schema file always being present at a particular relative path.
fn known_xtask_commands() -> Option<std::collections::BTreeSet<String>> {
    // The real `xtask` binary runs with cwd = workspace root, so the schema
    // lives at `xtask/schema/cli.schema.json` relative to cwd. `cargo test`
    // instead sets cwd to this crate's own manifest directory (`xtask/`), so
    // fall back to a path relative to `CARGO_MANIFEST_DIR` (baked in at
    // compile time) for that case.
    let candidates = [
        PathBuf::from("xtask/schema/cli.schema.json"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema/cli.schema.json"),
    ];
    let content = candidates
        .iter()
        .find_map(|path| fs::read_to_string(path).ok())?;
    let schema: serde_json::Value = serde_json::from_str(&content).ok()?;
    let commands = schema.get("$defs")?.get("commands")?.as_object()?;
    Some(commands.keys().cloned().collect())
}

/// Find every `cargo xtask <word>` reference in `content` whose `<word>` is
/// not in `known`.
///
/// Deliberately requires the literal `cargo xtask ` prefix, not a bare
/// `xtask ` — prose like "the xtask crate" or "xtask's gates" is common in
/// agent docs and is not a command invocation. Requiring `cargo xtask`
/// trades a few missed references (e.g. a doc that only says `xtask verify`)
/// for not flagging ordinary prose as stale.
fn stale_xtask_command_references(
    content: &str,
    known: &std::collections::BTreeSet<String>,
) -> Vec<String> {
    const PREFIX: &str = "cargo xtask ";
    let mut stale = Vec::new();
    let mut rest = content;
    while let Some(idx) = rest.find(PREFIX) {
        rest = &rest[idx + PREFIX.len()..];
        let token = rest
            .split(|c: char| c.is_whitespace() || c == '`' || c == ',' || c == ')')
            .next()
            .unwrap_or("")
            .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-');
        if !token.is_empty() && !known.contains(token) {
            stale.push(token.to_string());
        }
    }
    stale
}

fn agentlint_check(agent_files: &[String]) -> Result<()> {
    let mut errors: Vec<String> = Vec::new();
    let mut linted: usize = 0;

    for file in agent_files {
        let path = Path::new(file);
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

        // Skip binary/non-lintable files.
        if matches!(ext, "zip" | "png" | "jpg" | "gif") || filename == ".DS_Store" {
            continue;
        }

        let Ok(content) = fs::read_to_string(path) else {
            // File deleted, binary, or unreadable — skip.
            continue;
        };

        match ext {
            "json" => {
                linted += 1;
                if let Err(e) = serde_json::from_str::<serde_json::Value>(&content) {
                    errors.push(format!("{file}: JSON parse error: {e}"));
                }
            }
            "md" => {
                linted += 1;
                // Skills and agent docs should declare name and description.
                if content.starts_with("---") {
                    let missing: Vec<&str> = ["name:", "description:"]
                        .iter()
                        .copied()
                        .filter(|key| !content.contains(key))
                        .collect();
                    if !missing.is_empty() {
                        errors.push(format!(
                            "{file}: skill frontmatter missing required keys: {}",
                            missing.join(", ")
                        ));
                    }
                }
                // Semantic check: every `cargo xtask <command>` reference must
                // name a command this workspace's xtask actually understands,
                // so a renamed/removed subcommand fails agent guidance validation
                // instead of silently rotting (see xtask/schema/cli.schema.json).
                if let Some(known) = known_xtask_commands() {
                    for stale in stale_xtask_command_references(&content, &known) {
                        errors.push(format!(
                            "{file}: references unknown xtask command `cargo xtask {stale}` \
                             (not in xtask/schema/cli.schema.json)"
                        ));
                    }
                } else {
                    eprintln!(
                        "agentlint: xtask command schema unreadable/unparsable, skipping \
                         semantic check"
                    );
                }
            }
            "yaml" | "yml" => {
                linted += 1;
                if content.trim().is_empty() {
                    errors.push(format!("{file}: empty YAML file"));
                }
            }
            "sh" | "nu" | "" => {
                linted += 1;
                // Scripts and extensionless hooks must have a shebang.
                lint_script(file, &content, &mut errors);
            }
            "rs" => {
                linted += 1;
                // Rust helper files: check they parse (basic syntax).
                // Full compilation is left to cargo; just ensure no empty files.
                if content.trim().is_empty() {
                    errors.push(format!("{file}: empty Rust file"));
                }
            }
            "txt" => {
                linted += 1;
                if content.trim().is_empty() {
                    errors.push(format!("{file}: empty text file"));
                }
            }
            _ => {
                // Unrecognized extension — still count as scanned but not linted.
            }
        }
    }

    if errors.is_empty() {
        eprintln!(
            "agentlint: scanned {} file(s), linted {}, 0 error(s)",
            agent_files.len(),
            linted,
        );
    } else {
        for e in &errors {
            eprintln!("agentlint: {e}");
        }
        anyhow::bail!(
            "agentlint: scanned {} file(s), linted {}, {} error(s)",
            agent_files.len(),
            linted,
            errors.len()
        );
    }

    Ok(())
}

/// Lint a script file (`.sh`, `.nu`, or extensionless hook).
fn lint_script(file: &str, content: &str, errors: &mut Vec<String>) {
    if content.trim().is_empty() {
        errors.push(format!("{file}: empty script"));
        return;
    }
    // Must start with a shebang.
    if !content.starts_with("#!") {
        errors.push(format!("{file}: missing shebang (expected #!/...)"));
        return;
    }
    let first_line = content.lines().next().unwrap_or("");
    // Shebang must reference a known interpreter.
    let valid_interpreters = [
        "bash", "sh", "zsh", "nu", "python", "python3", "ruby", "perl", "node",
    ];
    if !valid_interpreters.iter().any(|i| first_line.contains(i)) {
        errors.push(format!(
            "{file}: shebang does not reference a known interpreter: {first_line}"
        ));
    }
    // Check executable permission (unix only).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = fs::metadata(file) {
            let mode = meta.permissions().mode();
            if mode & 0o111 == 0 {
                errors.push(format!("{file}: script is not executable (mode {mode:o})"));
            }
        }
    }
}

#[cfg(test)]
mod agentlint_semantic_tests {
    use super::*;

    fn known() -> std::collections::BTreeSet<String> {
        ["verify", "test", "demo", "fuzz"]
            .iter()
            .map(std::string::ToString::to_string)
            .collect()
    }

    #[test]
    fn recognized_command_is_not_flagged() {
        let stale = stale_xtask_command_references(
            "Run `cargo xtask verify` before every commit.",
            &known(),
        );
        assert!(
            stale.is_empty(),
            "expected no stale references, got {stale:?}"
        );
    }

    #[test]
    fn renamed_command_is_flagged() {
        // Mirrors a real regression this workspace hit: docs referenced the
        // deprecated `cargo xtask test-unit` alias after it was renamed to
        // `cargo xtask test unit`.
        let stale =
            stale_xtask_command_references("See `cargo xtask test-unit` for details.", &known());
        assert_eq!(stale, vec!["test-unit".to_string()]);
    }

    #[test]
    fn bare_xtask_prose_is_not_flagged() {
        // "the xtask crate" is ordinary prose, not a command invocation —
        // only the `cargo xtask <word>` form should ever be checked.
        let stale = stale_xtask_command_references(
            "The xtask crate owns every workspace quality gate.",
            &known(),
        );
        assert!(
            stale.is_empty(),
            "expected no stale references, got {stale:?}"
        );
    }

    #[test]
    fn multiple_references_are_all_checked() {
        let stale = stale_xtask_command_references(
            "Run `cargo xtask verify` then `cargo xtask sync-adapters`.",
            &known(),
        );
        assert_eq!(stale, vec!["sync-adapters".to_string()]);
    }

    #[test]
    fn trailing_punctuation_is_stripped_before_comparison() {
        let stale = stale_xtask_command_references("Finish with cargo xtask verify.", &known());
        assert!(
            stale.is_empty(),
            "trailing period must not break the match: {stale:?}"
        );
    }

    #[test]
    fn known_xtask_commands_includes_verify_and_test() {
        let known = known_xtask_commands().expect("schema should parse from the workspace root");
        assert!(known.contains("verify"));
        assert!(known.contains("test"));
        assert!(known.contains("agentlint"));
    }
}

/// Returns `Some("--fail-fast")` when `MINIBOX_FAIL_FAST=true`, otherwise `None`.
/// `Option<&str>` is `Copy`, so call sites can splat it into several `cmd!` invocations.
fn fail_fast_flag() -> Option<&'static str> {
    if std::env::var("MINIBOX_FAIL_FAST").as_deref() == Ok("true") {
        Some("--fail-fast")
    } else {
        None
    }
}

/// Returns true if any `.rs` or `.toml` files (excluding `Cargo.lock`) differ between
/// HEAD and the upstream tracking branch. Falls back to `true` when upstream is absent
/// (new branch) so tests always run in that case.
#[allow(clippy::case_sensitive_file_extension_comparisons)]
fn pushed_rust_files(sh: &Shell) -> Result<bool> {
    let range = "@{u}..HEAD";
    let out = cmd!(sh, "git diff --name-only {range}").output();
    match out {
        Err(_) => Ok(true), // no upstream — run tests
        Ok(out) => {
            let diff = String::from_utf8_lossy(&out.stdout);
            Ok(diff
                .lines()
                .any(|l| (l.ends_with(".rs") || l.ends_with(".toml")) && l != "Cargo.lock"))
        }
    }
}

/// Returns true if any `.github/workflows/` files are staged.
fn staged_workflow_files(sh: &Shell) -> Result<bool> {
    let staged = cmd!(sh, "git diff --cached --name-only")
        .output()
        .context("git diff --cached failed")?;
    let staged = String::from_utf8_lossy(&staged.stdout);
    Ok(staged
        .lines()
        .any(|l| l.starts_with(".github/workflows/") || l == ".github/actionlint.yaml"))
}

/// Staged markdown paths under `docs/`, relative to `root`.
///
/// Used to scope the `Last updated:` stamp pass to the docs a commit actually
/// touches, instead of restamping the entire docs tree on every commit.
///
/// Staged deletions are excluded. A deleted doc has no stamp to advance, and
/// handing its path to the `git add -u` in [`restamp_staged_docs`] would abort
/// the whole commit with "pathspec did not match any files".
#[allow(clippy::case_sensitive_file_extension_comparisons)]
fn staged_doc_paths(sh: &Shell, root: &Path) -> Result<Vec<PathBuf>> {
    let staged = cmd!(sh, "git -C {root} diff --cached --name-only")
        .output()
        .context("git diff --cached failed")?;
    let staged = String::from_utf8_lossy(&staged.stdout);
    Ok(staged
        .lines()
        .filter(|l| l.starts_with("docs/") && l.ends_with(".md"))
        .map(PathBuf::from)
        .filter(|p| root.join(p).exists())
        .collect())
}

/// Returns true when the staged diff for `path` changes something other than a
/// `Last updated:` stamp line.
///
/// A doc whose only staged change is the stamp itself is not meaningfully
/// updated, so its stamp must not be advanced — otherwise committing an
/// unrelated file walks every doc's date forward.
fn staged_change_beyond_stamp(sh: &Shell, path: &Path) -> Result<bool> {
    let path_str = path.to_string_lossy().into_owned();
    let diff = cmd!(sh, "git diff --cached -U0 -- {path}")
        .output()
        .with_context(|| format!("git diff --cached failed for {path_str}"))?;
    let diff = String::from_utf8_lossy(&diff.stdout);

    for line in diff.lines() {
        // Skip diff metadata and hunk headers; only +/- content lines matter.
        let Some(body) = line.strip_prefix('+').or_else(|| line.strip_prefix('-')) else {
            continue;
        };
        // A leading "++"/"--" would be a file header, not content.
        if body.starts_with('+') || body.starts_with('-') {
            continue;
        }
        if !crate::feature_matrix_date::is_stamp_line(body) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Returns true if any `.rs` or `.toml` files (excluding `Cargo.lock`) are staged.
#[allow(clippy::case_sensitive_file_extension_comparisons)]
fn staged_rust_files(sh: &Shell) -> Result<bool> {
    Ok(!staged_rust_paths(sh)?.is_empty())
}

/// Exact list of staged `.rs` / `.toml` paths (excluding `Cargo.lock`).
///
/// Used to re-stage files after `cargo fmt` without sweeping in unrelated
/// working-tree changes. See [`restage_staged_rust`] for why the glob form of
/// this is wrong.
/// Staged `.rs` / `.toml` paths (excluding `Cargo.lock`). Matching the
/// extension case-sensitively is intentional: the re-stage pathspec must not
/// pick up `.RS` or other case variants a filesystem may report.
#[allow(clippy::case_sensitive_file_extension_comparisons)]
fn staged_rust_paths(sh: &Shell) -> Result<Vec<String>> {
    // `--diff-filter=d` drops deletions: `git add -u -- <deleted path>` fails with a
    // pathspec error once the file is gone, which made any commit that deletes a
    // `.rs` file fail the pre-commit gate.
    let staged = cmd!(sh, "git diff --cached --name-only --diff-filter=d")
        .output()
        .context("git diff --cached failed")?;
    let staged = String::from_utf8_lossy(&staged.stdout);
    Ok(staged
        .lines()
        .filter(|l| (l.ends_with(".rs") || l.ends_with(".toml")) && *l != "Cargo.lock")
        .map(str::to_string)
        .collect())
}

/// Re-stage exactly the `.rs` files that were already staged, so formatting
/// changes to them land in the commit being made.
///
/// **Do not replace this with `git add -u -- *.rs`.** That pathspec is matched
/// against every tracked file, so it stages *all* dirty `.rs` files in the
/// working tree — not just the ones rustfmt touched. When another agent (or a
/// parallel worktree) has uncommitted `.rs` edits, that silently sweeps their
/// in-progress work into the commit, which is how a commit came to include an
/// unfinished refactor that did not compile.
///
/// Files that rustfmt reformatted but that were *not* staged are deliberately
/// left dirty and reported, rather than being added silently.
#[allow(clippy::case_sensitive_file_extension_comparisons)]
fn restage_staged_rust(sh: &Shell, staged_before: &[String]) -> Result<Vec<String>> {
    if staged_before.is_empty() {
        return Ok(Vec::new());
    }

    // Snapshot which tracked .rs files are dirty after fmt, to spot files
    // rustfmt touched that were not part of the commit.
    let after = cmd!(sh, "git diff --name-only")
        .output()
        .context("git diff failed")?;
    let after = String::from_utf8_lossy(&after.stdout);
    let unstaged_rust: Vec<&str> = after
        .lines()
        .filter(|l| l.ends_with(".rs") && !staged_before.iter().any(|s| s == l))
        .collect();

    let paths: Vec<&str> = staged_before
        .iter()
        .filter(|p| p.ends_with(".rs"))
        .map(String::as_str)
        .collect();
    if !paths.is_empty() {
        cmd!(sh, "git add -u -- {paths...}")
            .run()
            .context("re-staging formatted files failed")?;
    }

    if !unstaged_rust.is_empty() {
        eprintln!(
            "note: cargo fmt also reformatted {} unstaged .rs file(s) left out of this commit: {}",
            unstaged_rust.len(),
            unstaged_rust.join(", ")
        );
    }

    Ok(unstaged_rust.iter().map(|s| (*s).to_string()).collect())
}

/// Auto-bump workspace version based on staged Rust changes.
///
/// - New `.rs` or `.toml` files → minor bump (rate-limited to once per day)
/// - Modified `.rs` or `.toml` files → patch bump
///
/// After bumping, re-stages `Cargo.toml` so the version change is included
/// in the commit.
#[allow(clippy::case_sensitive_file_extension_comparisons)]
fn auto_bump(sh: &Shell) -> Result<()> {
    if workspace_version_already_staged(sh)? {
        eprintln!("[minibox] workspace version already staged — skipping auto bump");
        return Ok(());
    }
    let new_files = cmd!(sh, "git diff --cached --name-only --diff-filter=A")
        .output()
        .context("git diff --cached --diff-filter=A failed")?;
    let new_files = String::from_utf8_lossy(&new_files.stdout);
    let has_new_rust = new_files
        .lines()
        .any(|l| l.ends_with(".rs") || l.ends_with(".toml"));

    let level = if has_new_rust { "minor" } else { "patch" };
    let root = sh.current_dir();
    let _version = bump::bump(&root, level)?;

    cmd!(sh, "git add Cargo.toml")
        .run()
        .context("git add Cargo.toml after bump failed")?;

    Ok(())
}

fn workspace_version_already_staged(sh: &Shell) -> Result<bool> {
    let head = match cmd!(sh, "git show HEAD:Cargo.toml").output() {
        Ok(output) => output,
        Err(_) => return Ok(false),
    };
    let index = match cmd!(sh, "git show :Cargo.toml").output() {
        Ok(output) => output,
        Err(_) => return Ok(false),
    };

    let head = String::from_utf8_lossy(&head.stdout);
    let index = String::from_utf8_lossy(&index.stdout);
    Ok(parse_workspace_version(&head) != parse_workspace_version(&index))
}

fn parse_workspace_version(content: &str) -> Option<&str> {
    let mut in_workspace_package = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "[workspace.package]" {
            in_workspace_package = true;
            continue;
        }
        if in_workspace_package {
            if trimmed.starts_with('[') {
                break;
            }
            if let Some(v) = trimmed.strip_prefix("version = \"")
                && let Some(v) = v.strip_suffix('"')
            {
                return Some(v);
            }
        }
    }
    None
}

/// Check that every wired adapter has at least one integration test file
/// that actually contains tests.
///
/// Mirrors the `adapter-integration-tests` job in `stability-gates.yml`.
/// Covers all five wired adapters (stability checklist Gate 3): smolvm's
/// integration tests live in `crates/minibox/tests`, krun's in
/// `crates/macbox/tests`. A matching filename alone is not enough — the file
/// must contain a `#[test]`/`#[tokio::test]` attribute or a conformance-suite
/// invocation, so an empty placeholder file cannot satisfy the gate.
pub fn check_adapter_coverage(sh: &Shell) -> Result<()> {
    // Adapter name -> directories that may hold its integration tests.
    let adapters: &[(&str, &[&str])] = &[
        ("native", &["crates/minibox/tests"]),
        ("gke", &["crates/minibox/tests"]),
        ("colima", &["crates/minibox/tests"]),
        ("smolvm", &["crates/minibox/tests", "crates/smolbox/tests"]),
        ("krun", &["crates/macbox/tests"]),
    ];
    let root = sh.current_dir();
    let mut missing = Vec::new();

    for (adapter, dirs) in adapters {
        let mut matched = Vec::new();
        for dir in *dirs {
            let test_dir = root.join(dir);
            for entry in fs::read_dir(&test_dir)
                .with_context(|| format!("cannot read {}", test_dir.display()))?
                .filter_map(std::result::Result::ok)
            {
                let name = entry.file_name().to_string_lossy().into_owned();
                let is_rust_file = std::path::Path::new(&name)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"));
                if !name.contains(adapter) || !is_rust_file {
                    continue;
                }
                let content = fs::read_to_string(entry.path())
                    .with_context(|| format!("cannot read {}", entry.path().display()))?;
                if content.contains("#[test]")
                    || content.contains("#[tokio::test]")
                    || content.contains("conformance")
                {
                    matched.push(name);
                }
            }
        }
        if matched.is_empty() {
            eprintln!("ERROR: no integration test file with tests for adapter '{adapter}'");
            missing.push(*adapter);
        } else {
            eprintln!(
                "OK: adapter '{adapter}' has integration test file(s): {}",
                matched.join(", ")
            );
        }
    }

    if !missing.is_empty() {
        anyhow::bail!(
            "missing integration tests for adapter(s): {}",
            missing.join(", ")
        );
    }
    eprintln!("adapter coverage check passed");
    Ok(())
}

/// Run GKE profile-specific unit tests (any test with "gke" in the name).
pub fn test_gke_profile(sh: &Shell) -> Result<()> {
    eprintln!("--- test-gke-profile: running GKE profile tests ---");
    cmd!(sh, "cargo nextest run -p minibox -E test(~gke)")
        .run()
        .context("GKE profile tests failed")?;
    eprintln!("test-gke-profile passed");
    Ok(())
}

/// Run GKE adapter integration tests.
pub fn test_gke_adapter(sh: &Shell) -> Result<()> {
    eprintln!("--- test-gke-adapter: running GKE adapter integration tests ---");
    let result = cmd!(sh, "cargo nextest run --test gke_adapter_isolation_tests").run();

    match result {
        Ok(()) => {
            eprintln!("test-gke-adapter passed");
            Ok(())
        }
        Err(e) => {
            let msg = format!("{e}");
            if msg.contains("no tests ran") {
                eprintln!("no GKE adapter tests found");
                Ok(())
            } else {
                Err(e).context("GKE adapter integration tests failed")
            }
        }
    }
}

/// Returns `true` if a nextest output string indicates that zero tests ran.
///
/// Nextest 0.9.130 emits one of the following when `--no-tests=fail` is *not*
/// supplied and no tests match the filter:
///
/// - `"no tests ran"` (older nextest summary line)
/// - `"0 tests run"` (nextest ≥0.9.x summary line)
/// - `"no tests to run"` (alternative phrasing)
///
/// This function is extracted as a pure predicate so the detection logic can
/// be unit-tested with fixture strings independently of the live nextest
/// process.  The primary guard (`check_minibox_testsuite_has_tests`) relies on
/// `--no-tests=fail` rather than output parsing, but this function documents
/// and verifies the fallback signal for diagnostic purposes.
#[cfg(test)]
pub fn nextest_output_is_zero_tests(output: &str) -> bool {
    output.lines().any(|l| {
        l.contains("0 tests run") || l.contains("no tests ran") || l.contains("no tests to run")
    })
}

/// Returns true if a `#[cfg(...)]` attribute line's predicate contains a bare
/// `test` token — e.g. `#[cfg(test)]` or `#[cfg(all(test, feature = "x"))]` —
/// but not `#[cfg(feature = "test_thing")]` (a string literal, not the `test`
/// predicate) or `#[cfg(feature = "testing")]` (a different identifier).
/// String-literal contents are stripped before tokenizing so quoted feature
/// names never match.
fn cfg_predicate_has_test(line: &str) -> bool {
    let mut tokens: Vec<String> = Vec::new();
    let mut token = String::new();
    let mut in_string = false;
    for c in line.chars() {
        if c == '"' {
            in_string = !in_string;
            if !token.is_empty() {
                tokens.push(std::mem::take(&mut token));
            }
            continue;
        }
        if in_string {
            continue;
        }
        if c.is_alphanumeric() || c == '_' {
            token.push(c);
        } else if !token.is_empty() {
            tokens.push(std::mem::take(&mut token));
        }
    }
    if !token.is_empty() {
        tokens.push(token);
    }
    tokens.iter().any(|t| t == "test")
}

/// Scan production Rust source for `.unwrap()` calls outside test infrastructure.
///
/// Mirrors the `no-unwrap-in-prod` job in `stability-gates.yml`. Advisory by default —
/// prints warnings but does not fail. Pass `strict = true` to fail on any hit.
pub fn check_no_unwrap(sh: &Shell, strict: bool) -> Result<()> {
    let root = sh.current_dir().join("crates");
    let skip_dirs = ["xtask", "testing", "tests", "examples", "benches"];
    let mut hits: Vec<String> = Vec::new();

    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.filter_map(std::result::Result::ok) {
            let ft = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => continue,
            };
            if ft.is_dir() {
                stack.push(entry.path());
                continue;
            }
            if !ft.is_file() || entry.path().extension().is_none_or(|ext| ext != "rs") {
                continue;
            }

            let path = entry.path();
            let rel = path.strip_prefix(sh.current_dir()).unwrap_or(&path);
            let rel_str = rel.to_string_lossy();

            // Skip test infrastructure directories.
            if skip_dirs.iter().any(|d| {
                rel_str.contains(&format!("/{d}/")) || rel_str.starts_with(&format!("{d}/"))
            }) {
                continue;
            }
            // Skip adapter mock files.
            if rel_str.contains("adapters/") {
                continue;
            }

            let content =
                fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;

            // Track top-level #[cfg(test)] modules by brace depth so we skip
            // .unwrap() inside ANY test module, not just the last one.
            // Nested #[cfg(test)] (e.g. proptest_tests inside tests) are
            // handled by only entering/exiting at the outermost level.
            //
            // Between `#[cfg(test)]` and `mod tests {` there may be other
            // attributes (e.g. a multi-line `#[allow(...)]`) — track their
            // `[`/`]` bracket depth so those lines don't cancel saw_cfg_test.
            let mut in_test_module = false;
            let mut test_brace_depth: i32 = 0;
            let mut saw_cfg_test = false;
            let mut in_attr_block = false;
            let mut attr_bracket_depth: i32 = 0;

            for (i, line) in content.lines().enumerate() {
                let trimmed = line.trim();

                if !in_test_module
                    && trimmed.starts_with("#[cfg(")
                    && cfg_predicate_has_test(trimmed)
                {
                    saw_cfg_test = true;
                    continue;
                }

                if saw_cfg_test {
                    if trimmed.is_empty() {
                        continue;
                    }
                    if in_attr_block {
                        attr_bracket_depth += trimmed.matches('[').count() as i32;
                        attr_bracket_depth -= trimmed.matches(']').count() as i32;
                        if attr_bracket_depth <= 0 {
                            in_attr_block = false;
                        }
                        continue;
                    }
                    if trimmed.starts_with("mod ") || trimmed.starts_with("pub mod ") {
                        in_test_module = true;
                        test_brace_depth = 0;
                        saw_cfg_test = false;
                    } else if trimmed.starts_with('#') {
                        // Another attribute (possibly multi-line) before `mod`.
                        attr_bracket_depth = trimmed.matches('[').count() as i32
                            - trimmed.matches(']').count() as i32;
                        if attr_bracket_depth > 0 {
                            in_attr_block = true;
                        }
                        continue;
                    } else {
                        // Not `mod`, not an attribute — give up.
                        saw_cfg_test = false;
                    }
                }

                if in_test_module {
                    test_brace_depth += trimmed.chars().filter(|&c| c == '{').count() as i32;
                    test_brace_depth -= trimmed.chars().filter(|&c| c == '}').count() as i32;
                    if test_brace_depth <= 0 {
                        in_test_module = false;
                    }
                    continue;
                }

                if line.contains(".unwrap()")
                    && !line.contains("// allow:unwrap")
                    && !trimmed.starts_with("///")
                {
                    hits.push(format!("{}:{}: {}", rel.display(), i + 1, line.trim()));
                }
            }
        }
    }

    if hits.is_empty() {
        eprintln!("OK: no .unwrap() calls in production code");
    } else {
        eprintln!(
            "WARNING: {} .unwrap() call(s) found outside test infrastructure:",
            hits.len()
        );
        for h in &hits {
            eprintln!("  {h}");
        }
        if strict {
            anyhow::bail!("{} .unwrap() calls in production code", hits.len());
        }
    }
    Ok(())
}

/// Find the most recently modified test binary matching a name prefix (no `.d` extension)
pub fn find_test_binary(deps_dir: &str, prefix: &str) -> Option<std::path::PathBuf> {
    let dir = Path::new(deps_dir);
    let mut candidates: Vec<_> = fs::read_dir(dir)
        .ok()?
        .filter_map(std::result::Result::ok)
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            let is_file = e.file_type().is_ok_and(|t| t.is_file());
            name.starts_with(prefix) && !name.ends_with(".d") && is_file
        })
        .collect();
    candidates.sort_by_key(|e| e.metadata().ok()?.modified().ok());
    candidates.last().map(std::fs::DirEntry::path)
}
