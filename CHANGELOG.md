# Changelog

All notable changes to minibox are documented here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
Versions follow [Semantic Versioning](https://semver.org/).

## Unreleased

### Features

- **minibox-cli:** Add shared image cache mount for --dind (t8)
- **minibox-cli:** Add nested-container e2e test and dind docs (t9, t10)
- **dind:** Add MINIBOX_ALLOW_DIND policy gate (Tier 1 fix 1)
- **minibox-cli:** Add dind entrypoint health monitoring (Tier 1 fix 2)
- **minibox:** Persist temporary directory paths to ContainerState (Tier 1 fix 3)
- **minibox-core:** Add per-image locking to prevent concurrent image pulls (Tier 1 fix 5)
- **mbx:** Enhance dind entrypoint with pre-flight validation and progress logging ([#8](/89jobrien/minibox/issues/8))
- **dind:** Add --dind-debug flag for verbose startup diagnostics ([#9](/89jobrien/minibox/issues/9))
- **dind:** Validate binary compatibility before container launch ([#6](/89jobrien/minibox/issues/6))
- **dind:** Add version negotiation for nested daemon compatibility ([#10](/89jobrien/minibox/issues/10))
- **macbox:** Sign the vz daemon and report entitlement state
- **minibox:** Port DinD staging into daemon-side dind module
- **minibox:** Daemon provisions dind resources in prepare_run
- **vz:** Wire VZEFIBootLoader adapter and ESP builder (T2/T3)
- **vz:** Add EFI boot asset preflight, boot-mode validation, and code=1 remediation (T4/T5)
- **protocol:** Add isolation capability handshake, fix response exhaustiveness
- **vz:** Wire isolation handshake into daemon handlers; VZ EFI-boot net+module diagnostics
- **xtask:** Add line-oriented frontmatter parsing primitives ([#569](/89jobrien/minibox/issues/569)) ([#569](/89jobrien/minibox/issues/569))
- **dockerfile:** Recognize HEALTHCHECK instruction ([#598](/89jobrien/minibox/issues/598)) ([#598](/89jobrien/minibox/issues/598))
- **ci-runner:** Add ephemeral minibox container-based GitHub Actions runner supervisor workflow
- **xtask:** Record capability evidence from backend conformance tests
- **xtask:** Register colima/smolvm as capability producer targets
- **domain:** Add isolation admission policy resolution
- **domain:** Add aggregate IsolationRuntime port
- **xtask:** Add enforce_staleness and wire it into verify (t578)
- **xtask:** Real git-derived docs staleness engine (t578, t582)
- **xtask:** Finish derived-staleness Commit-1 scope (t578)
- **xtask:** Add removal-audit check subcommand (t601)
- **decision:** Add typed-question decision model crate
- **daemon:** Report isolation capabilities and deny unqualified isolation requests

### Bug Fixes

- **mcp:** Rename deprecated rmcp ServerInfo to ServerConfig
- **minibox:** Enhance socket peer UID validation and audit logging (Tier 1 fix 4)
- **test:** Remove invalid temp_dir_path field from ExecutionManifest test initializers
- Add PermissionsExt import and fix doc comment backticks for clippy
- **tier3-dind:** Add dind: false field to all remaining RunParams initializers
- **dind:** Restore --dind provisioning in the CLI
- **ci:** Install nextest for CLI conformance and gate macOS-only import
- **minibox:** Remove dind staging dir on container removal
- **daemon:** Map allow_dind into enforced ContainerPolicy
- **dind:** Precreate bind-mount targets in parent before clone to avoid EACCES ([#526](/89jobrien/minibox/issues/526))
- **cgroups:** Enable the full subtree_control ancestor chain
- **commit:** Preserve source mtime when materializing layer copies
- **container:** Move overlay upper/work dirs onto a tmpfs scratch mount
- **miniboxd:** Scope anyhow::Context import to linux-gated vsock listener code
- **container:** Pre-create pivot_root's .put_old dir in the parent
- **ci-runner:** Fix shell formatting in supervisor.sh
- **xtask:** Drop fatfs chrono timestamps to keep ESP builds deterministic
- **xtask:** Mark vz adapter experimental and add gate coverage for xtask bin tests
- **xtask:** Write VZ EFI boot image via GPT + atomic rename
- **commit:** Exclude declared VOLUME data by default (#452, #522) ([#452](/89jobrien/minibox/issues/452), [#522](/89jobrien/minibox/issues/522))
- **miniboxd:** Add missing dind field to RunParams test literal (t523)
- **xtask:** Widen docs_lint walk to docs/ and accept list lines (t571)
- **image:** Remove incomplete build handler test module (t116)
- **test:** Add build-protocol to expected surfaces in drift check
- **deps:** Remove unused which dependency from minibox-cli
- **githooks:** Skip rust-gate-pre-commit.nu when the script is absent
- Resolve clippy map_unwrap_or and redundant_clone lints
- **builder:** Default build PATH when Dockerfile omits it ([#594](/89jobrien/minibox/issues/594))
- **builder:** Support full Docker ignore glob syntax ([#589](/89jobrien/minibox/issues/589))
- **mbx:** Order upgrade versions with semver ([#588](/89jobrien/minibox/issues/588)) ([#588](/89jobrien/minibox/issues/588))
- **decision:** Satisfy clippy promotion gates
- **decision:** Derive equality for questions
- **deps:** Sync Cargo.lock with macbox VZ/ESP-builder fatfs dependency
- **changelog:** Align git-cliff groups with conventional types
- **ci:** Pin reusable workflow callers by SHA
- **ci:** Pin remaining action refs in merge workflow by SHA
- **minibox:** Replace unreachable execve tail with Infallible match
- **minibox:** Drop redundant clone in execve error arm
- **miniboxd:** Split long first doc paragraph on VsockServerListener
- **ci:** Unblock docs-staleness and stale-name gates
- **ci:** Gate self-hosted e2e jobs behind ENABLE_SELFHOSTED_E2E var
- **ci:** Update protocol drift lockfile and verify gate docs
- **macbox:** Wire Colima container committer ([#520](/89jobrien/minibox/issues/520)) ([#520](/89jobrien/minibox/issues/520))
- **run:** Clean up containers when post-spawn setup fails ([#525](/89jobrien/minibox/issues/525)) ([#525](/89jobrien/minibox/issues/525))
- **runtime:** Derive UID range pool from the current namespace ([#526](/89jobrien/minibox/issues/526)) ([#526](/89jobrien/minibox/issues/526))
- **fs:** Make atomic writes crash-durable ([#590](/89jobrien/minibox/issues/590)) ([#590](/89jobrien/minibox/issues/590))
- **fs:** Drop tempfile from atomic_file so isolated features build ([#590](/89jobrien/minibox/issues/590)) ([#590](/89jobrien/minibox/issues/590))
- **fs:** Address review findings on atomic writes ([#590](/89jobrien/minibox/issues/590)) ([#590](/89jobrien/minibox/issues/590))
- **xtask:** Probe zigbuild with --help so the path is live ([#524](/89jobrien/minibox/issues/524)) ([#631](/89jobrien/minibox/issues/631)) ([#524](/89jobrien/minibox/issues/524), [#631](/89jobrien/minibox/issues/631), [#520](/89jobrien/minibox/issues/520), [#525](/89jobrien/minibox/issues/525), [#526](/89jobrien/minibox/issues/526), [#524](/89jobrien/minibox/issues/524))
- **xtask:** Isolate git subprocesses from hook GIT_* env
- **xtask:** Isolate git subprocesses from hook GIT_* env
- **ci:** Correct STATE_MODEL atomic write protocol after #590 ([#590](/89jobrien/minibox/issues/590))
- **fs:** Address #630 review findings on atomic writes ([#630](/89jobrien/minibox/issues/630))
- **ci:** Refresh docs flagged stale after #630 review changes ([#630](/89jobrien/minibox/issues/630))
- **ci:** Refresh docs flagged stale after image e2e suites
- **ci:** Refresh GOTCHAS after macbox README sync

### Documentation

- **release:** Add self-healing release recovery playbook and agent
- **memory-bank:** Record DinD restore and CI fix in progress
- **minibox:** Record dind provisioning ownership move
- Sync reference docs with code
- **xtask:** Document check removal-audit in XTASK_CLI (t601)
- **snapshot:** Add lineage design and implementation plan for the VZ checkpoint backend
- **vz:** Finish T6 design maturity — record as-built state and honesty pass
- Update memory bank — vz design T6 done (8c0f53cd); CI-fix blocked on gh auth
- Clean up CLAUDE.md, fix progress drift, drop orphaned toolbox report
- Record gate unblock and hook-chain known issue in progress
- Regenerate architecture and inventory references
- Reconcile capability, security and test references ([#584](/89jobrien/minibox/issues/584)) ([#584](/89jobrien/minibox/issues/584))
- Reconcile gotchas, mutation audit, prerelease log and roadmap ([#585](/89jobrien/minibox/issues/585)) ([#585](/89jobrien/minibox/issues/585))
- Describe derived staleness in the docs skill ([#586](/89jobrien/minibox/issues/586)) ([#586](/89jobrien/minibox/issues/586))
- Record semver version-comparison rules ([#588](/89jobrien/minibox/issues/588)) ([#588](/89jobrien/minibox/issues/588))
- **decision:** Document public API for missing-docs lint
- **agents:** Condense verified repo instructions
- **agents:** Reconcile workspace inventory
- Update handoff
- **core:** Verify core docs against recent source changes
- Update handoff
- Update handoff ([#608](/89jobrien/minibox/issues/608), [#473](/89jobrien/minibox/issues/473), [#496](/89jobrien/minibox/issues/496), [#507](/89jobrien/minibox/issues/507))
- Restamp derived docs after daemon and Colima commits
- Re-verify core docs and complete minibox-core module table
- Note #590 durable state and xtask writes ([#590](/89jobrien/minibox/issues/590))
- **xtask:** Restamp XTASK_CLI after git env isolation
- Sync docs with code, add crate readmes, archive stale ideas

### Refactor

- **mbx:** Remove client-side dind provisioning

### Testing

- **dind:** Expand e2e test coverage with nested container, concurrent cache, and failure detection tests
- Add integration tests for nested container resource limits
- **dind:** Expand e2e test coverage with 6 lifecycle scenarios
- **miniboxd:** Fix smolvm_suite_wires_smolvm_adapters type assertion
- **macbox:** Add vz boot probe and record Phase 0 gate result
- **mbx:** Fix cli_dind.rs for daemon-owned dind provisioning
- **filesystem:** Skip idmapped bind-mount tests when unsupported (EPERM)
- **filesystem:** Match EPERM via full anyhow context chain
- **minibox:** Raise dind.rs coverage on error/lifecycle paths (t116)
- **xtask:** Add build-protocol surface to drift checker
- Add build protocol testing suite (drift surface + handler unit tests + conformance)
- **mbx:** Use cargo_bin_cmd! so CLI conformance tests run under nextest
- **builder:** Guard base image ref into VM runtimes
- **minibox:** Add image round-trip e2e suites and fix layer mtime on read-only files

### Chores

- Update Cargo.lock for which dependency
- Ignore mcpmem MCP server data files
- Update protocol drift lockfile for xtask-preflight surface
- **gitignore:** Ignore stray arc-hotspots.svg profiling artifact
- **e2e:** Remove stray Dockerfile.minibox-build fixture copies
- Update handoff, docs, and build protocol finalization design
- Update handoff and cargo lock after flow gates
- Resolve Cargo.lock merge conflict (take main version)
- Drop dead vz agent_init, refresh stale TODOs and gate docs
- **hooks:** Add secret-scanner allowlist for known-public strings
- Commit pending working-tree changes
- **changelog:** Stop dropping unconventional commits in git-cliff
- **protocol:** Update drift lock for wire-protocol and domain-runtime hash changes ([#602](/89jobrien/minibox/issues/602))
- **templates:** Add issue forms, PR template, and repo meta files
- **automation:** Add reusable workflow caller stubs
- **github:** Align issue templates with type labels
- Checkpoint session handoff state
- **protocol:** Refresh lock hash for xtask test_linux after develop merge

### Other

- Promote develop into staging
- Stage staging into release
- Finish release into main
- Sync main into develop
- Promote develop into staging
- Promote staging into release
- Finish release into main
- Sync main into develop
- Promote develop into staging
- Stage staging into release
- Finish release into main
- Sync main into develop

## 0.34.1 - 2026-11-15

### Bug Fixes

- **miniboxd:** Correct socket_path env override to MINIBOX_SOCKET_PATH
- **miniboxd:** Scope --restart SIGTERM to other instances only
- **mbx:** Match release asset naming in upgrade command
- **minibox:** Bridge COPY/ADD output into persistent smolvm build machines
- **deps:** Upgrade quinn-proto and rustls to resolve cargo audit vulnerabilities
- **ops:** Improve e2e-local daemon lifecycle management
- **minibox-signpost:** Suppress missing-const-for-fn clippy lint on cfg-gated functions
- **minibox-tui:** Resolve clippy warnings in test module
- **ops/ci-runner:** Resolve daemon lifecycle blocking in e2e test stage 2
- **xtask:** Remove orphaned context-snapshot workflow test
- **xtask:** Isolate throwaway git fixtures from global git config
- **tests:** Add #[serial] guard to prevent overlay fixture ordering bugs

### Documentation

- **site:** Fix stale 0.33.0 version and workflow count
- **site:** Correct stability page on Gate 3 CI evidence
- **site:** Replace Experimental label with Partial support, add OS-picker table
- **minibox-domain:** Fix 22 broken intra-doc links
- **agents:** Document commit-sweep recovery for concurrent writers
- **nushell:** Document with-env background process lifecycle\n\nExplain the Nushell gotcha where background daemons spawned with & inside\nwith-env blocks are automatically terminated on scope exit. Document the\nfix pattern: explicit cleanup before block exit.\n\nAdd section to DEVELOPMENT.md with example code and helper pattern.\nAdd inline comments to ops/ci-runner/e2e-local.nu explaining the\nkill-miniboxd calls that prevent SIGKILL orphaning of build/exec daemons.\n\nContext: Discovered during e2e test fixing (commits 9861087f, 2026-10-14\nto 2026-10-16). Pattern applies to any minibox daemon spawn.
- **memory-bank:** Record DinD t1-t6 progress and t6 gate blocker
- Sync reference set with source and consolidate mdBook
- **agents:** Add component-removal audit checklist ([#601](/89jobrien/minibox/issues/601))

### Features

- **miniboxd:** Add remaining daemon runtime fields to DaemonConfig
- **miniboxd:** Bridge new DaemonConfig fields into env before daemon startup
- **minibox-tui:** Note read-only scope in the status bar
- **run-minibox:** Add exec subcommand and document the exec flow
- **mcp:** Add call_for_duration client primitive for bounded event collection
- **mcp:** Add ContainerEventOutput schema mirror for minibox_events
- **mcp:** Add minibox_events tool implementation
- **mcp:** Add exec_request mapping for minibox_exec
- **mcp:** Add normalize_exec_output for minibox_exec
- **mcp:** Add exec tool function gated behind mutation policy
- **mcp:** Register minibox_exec and minibox_events tools
- **ops:** Local macOS e2e test for ci-runner image build + run ([#597](/89jobrien/minibox/issues/597))
- **minibox-cli:** Add --dind flag to run command
- **minibox-cli:** Thread --dind through RunOpts to execute
- **minibox-cli:** Thread --dind through RunOpts to execute
- **minibox-cli:** Auto-enable privileged mode when --dind is set
- **minibox-cli:** Auto-inject daemon socket mount when --dind is set
- **minibox-cli:** Add dind entrypoint wrapper for nested daemon startup
- **minibox-cli:** Write dind files to temp dir and mount them in container (t7)

### Miscellaneous

- Exclude pipeline promotion branches from CodeRabbit auto-review
- Scope CodeRabbit auto-review to staging only
- Disable dead self-hosted jobs blocking CI passed, annotate audit findings
- Resolve three mechanical audit findings
- **release:** Add native macOS build job for GitHub Releases
- Consolidate redundant clippy run and promotion mechanism
- Remove context-snapshot evidence workflow
- Fix duplicate coverage job, misplaced macOS fmt runner, pin drift
- Remove orphaned promote crux files, fix stale CI docs
- **githooks:** Enforce full Rust test gate in pre-commit
- **gitignore:** Ignore minibox build-artifact Dockerfiles in ops/ci-runner
- Update Cargo.lock

### Refactor

- **ops:** Simplify e2e-local.nu daemon lifecycle with scoped with-env blocks
- **mbx:** Remove incomplete monitor command

### Reverts

- **mbx:** Restore monitor command removed in error

### Testing

- Add #[serial] guards to isolation tests (t6 commit attempt)

## 0.34.0 - 2026-10-13

### Bug Fixes

- **runtime:** Refresh PID runtime directories on restart; fixes #450 ([#450](/89jobrien/minibox/issues/450))
- **commit:** Warn before excluding volume data, fixes #452 ([#452](/89jobrien/minibox/issues/452))
- **runtime:** Cover UID mapping in all-feature builds
- **ci:** Gate VZ dependencies to macOS
- **ci:** Gate VZ startup path to macOS
- **handler:** Centralize rustqual complexity policy fixes #474 ([#474](/89jobrien/minibox/issues/474))
- **docs:** Correct native ingestion glob fixes #478 #479 #480 ([#478](/89jobrien/minibox/issues/478), [#479](/89jobrien/minibox/issues/479), [#480](/89jobrien/minibox/issues/480))
- **xtask:** Include changelog module source
- **mcp:** Truncate oversized run output
- **docs:** Ingest markdown with native Nushell glob
- **handler:** Centralize rustqual complexity policy
- **xtask:** Consolidate path resolution in tested helpers
- **xtask:** Qualify context source metrics
- **xtask:** Parse nextest JSON inventory
- **xtask:** Reconcile adapter evidence
- **xtask:** Derive exact context ownership
- **docs:** Detect adapter manifest drift
- **minibox:** Narrow parameter lint exceptions [moa-review]
- **mcp:** Expose authorized calls and bound output safely [moa-review]
- **xtask:** Harden context evidence and release contracts [moa-review]
- **tooling:** Make minibox drivers deterministic and testable [moa-review]
- **docs:** Align project guidance with implemented behavior [moa-review]
- **xtask:** Align strict rustqual integration test [moa-review]
- **minibox-crux-plugin:** Align handler inputs with daemon protocol ([#518](/89jobrien/minibox/issues/518))
- **miniboxd:** Reject unknown MINIBOX_NETWORK_MODE values ([#516](/89jobrien/minibox/issues/516))
- **miniboxd:** Make the cni feature build and declare tailnet honestly
- **xtask:** Centralize path and binary resolution in tested helpers ([#481](/89jobrien/minibox/issues/481))
- **ci:** Close workspace gate escape; replace source-string security tests ([#512](/89jobrien/minibox/issues/512), [#512](/89jobrien/minibox/issues/512), [#193](/89jobrien/minibox/issues/193), [#190](/89jobrien/minibox/issues/190), [#495](/89jobrien/minibox/issues/495))
- **xtask:** Scope pre-commit re-stage to already-staged files
- **minibox-core:** Serialize env-var tests with serial_test instead of private mutexes
- **runtime:** Install uid_map/gid_map for #451 user namespaces ([#451](/89jobrien/minibox/issues/451), [#451](/89jobrien/minibox/issues/451), [#451](/89jobrien/minibox/issues/451))
- **runtime:** Confirm installed uid_map instead of trusting the write ([#451](/89jobrien/minibox/issues/451), [#451](/89jobrien/minibox/issues/451))
- **runtime:** Populate /dev by bind mount, not mknod ([#451](/89jobrien/minibox/issues/451), [#451](/89jobrien/minibox/issues/451))
- **logging:** Render anyhow errors with the full chain in 18 sites ([#451](/89jobrien/minibox/issues/451), [#527](/89jobrien/minibox/issues/527))
- **runtime:** Reset namespace credentials after the UID/GID maps are written ([#526](/89jobrien/minibox/issues/526))
- **runtime:** Add the child to its cgroup from the parent, not the child ([#451](/89jobrien/minibox/issues/451), [#526](/89jobrien/minibox/issues/526))
- **runtime:** Make the rootfs a mount point from the parent, not the child ([#451](/89jobrien/minibox/issues/451), [#526](/89jobrien/minibox/issues/526))
- **xtask:** Clear clippy -D warnings that the CI lint gate flags but xtask lint does not ([#528](/89jobrien/minibox/issues/528))
- **minibox:** Drop unused cap-std and cap-fs-ext dependencies ([#528](/89jobrien/minibox/issues/528))
- **taskit:** Acknowledge protocol surface drift in taskit-protocol.lock
- **ci:** Pin the crux install to the tested git revision
- **colima:** Close shell injection and rootfs escape in bind mount snippet
- **filesystem:** Re-validate bind mount target before unmount
- **colima:** Do not let an unusable $HOME widen the Lima path allowlist
- **release:** Make promote gates fail the run
- **release:** Build the minibox-cli package, not mbx
- **release:** Drop bash-only pipefail from promote scripts
- **release:** Run promote smoke tests with a writable run dir
- **release:** Dogfood smoke tests with minibox in minibox
- **site:** Give the nav the class the shared layer styles
- **release:** Allow bind mounts and privileged mode for DinD
- **miniboxd:** Gate the BridgeNetwork import on the cni feature
- **release:** Move DinD smoke tests out of the CI promotion path
- **xtask:** Only restamp docs a commit actually changes
- **colima:** Mount proc, sysfs, cgroup2, and tmpfs in the container
- **colima:** Give the container a real /dev device set
- **colima:** Create missing bind targets and fail loudly
- **domain:** Correct colima bind mount and privileged support
- **colima:** Put the overlay upper layer on a VM-local path
- **native:** Place privileged containers in the delegated init leaf
- **miniboxd:** Drop tests for the removed native network provider
- **xtask:** Fail fast when a Linux-only test suite is run off Linux
- **cgroups:** Validate MINIBOX_CGROUP_ROOT before deriving container paths
- **xtask:** Run clippy and architecture checks on every pre-commit
- **repo:** Track the todo-sync lockfile so the gate survives a clean clone ([#559](/89jobrien/minibox/issues/559), [#560](/89jobrien/minibox/issues/560), [#561](/89jobrien/minibox/issues/561))
- **clippy:** Prefer assert_eq!/assert_ne! over is_empty() assertions
- **xtask:** Read effective UID field, not real UID, in doctor privilege check
- **xtask:** Report agentlint xtask-schema skip reason
- **ci:** Regenerate protocol-drift lock and gate OwnedFd import for Windows
- **ci:** Update protocol-drift lock, install llvm-tools for coverage gate
- **xtask:** Surface the real cargo-llvm-cov nextest failure in coverage-check
- **tests:** Stop overlay mount tests from running before capability gate
- **tests:** Fix third instance of overlay rstest-fixture-ordering bug
- **xtask:** Tail-truncate context-snapshot diagnostics instead of head-truncating

### Documentation

- **xtask:** Document context snapshot v3
- **handoff:** Refresh session closeout state
- **review:** Refresh integration provenance [moa-review]
- **review:** Finalize dependent provenance [moa-review]
- **project:** Synchronize documentation with current interfaces
- **isolation:** Refresh design provenance and handoff
- Refresh generated update dates
- **handoff:** Record image build session closeout
- **handoff:** Record OCI build cleanup blocker
- Refresh generated update dates
- Restamp doc dates refreshed by the pre-commit hook
- Refresh generated update dates
- **designs:** Add isolation and native-v1 design proposals ([#511](/89jobrien/minibox/issues/511), [#514](/89jobrien/minibox/issues/514), [#515](/89jobrien/minibox/issues/515), [#516](/89jobrien/minibox/issues/516), [#518](/89jobrien/minibox/issues/518))
- **site:** Move the reference site into the shared system
- Re-verify the DinD analysis against a live VM run
- Correct the DinD analysis on test_linux.crux and smoke.crux
- Record the live DinD findings and test harness
- **notes:** Record read-only stash triage for review
- **notes:** Track the stash triage script so the ledger is reproducible
- **governed:** Add approved design and implementation plan for signed execution
- **agents:** Consolidate all guidance into AGENTS.md
- **memory-bank:** Clean up stale docs and consolidate memory-bank files
- **agents:** Add scope discipline, verify-before-claiming, and pipeline rules
- **handoff:** Update memory-bank and handoff state after release cascade

### Features

- **search:** Add local image discovery ([#250](/89jobrien/minibox/issues/250))
- **conformance:** Return typed execution results ([#216](/89jobrien/minibox/issues/216))
- **runtime:** Isolate containers with exclusive UID ranges; fixes #451 ([#451](/89jobrien/minibox/issues/451))
- **filesystem:** Use ID-mapped shared volumes; fixes #448 ([#448](/89jobrien/minibox/issues/448))
- **capabilities:** Expose typed backend matrix; fixes #231 ([#231](/89jobrien/minibox/issues/231))
- **mcp:** Enforce typed policy and bounded output fixes #475 #476 #477 ([#475](/89jobrien/minibox/issues/475), [#476](/89jobrien/minibox/issues/476), [#477](/89jobrien/minibox/issues/477))
- **xtask:** Add context map snapshot schema
- **xtask:** Derive deterministic crate assignments
- **xtask:** Map context enhancement files
- **xtask:** Derive context task slices
- **xtask:** Expose context map output contract
- **mcp:** Require typed mutation authorization
- **xtask:** Add context evidence primitives
- **xtask:** Model workspace context facts
- **xtask:** Define context snapshot v3 model
- **xtask:** Parse context v3 options
- **xtask:** Load typed context manifest
- **xtask:** Validate context manifest invariants
- **xtask:** Declare context adapter evidence
- **xtask:** Collect exact Cargo workspace metadata
- **xtask:** Fingerprint repository identity
- **xtask:** Inventory declared Rust tests
- **xtask:** Validate named test profiles
- **xtask:** Key context profile evidence
- **xtask:** Derive context collector graph
- **xtask:** Validate context snapshot v3
- **xtask:** Persist context evidence safely
- **xtask:** Orchestrate evidence ledger snapshots
- **xtask:** Enforce context validation modes
- **docs:** Generate adapter capability matrix
- **mbx:** Add Dockerfile image build command
- **xtask:** Discover fuzz targets, normalize corpus paths, add smoke mode ([#511](/89jobrien/minibox/issues/511))
- **minibox-cni:** Package installable plugins and define rollout path ([#514](/89jobrien/minibox/issues/514))
- **mbx:** Add image list, build, and push commands ([#515](/89jobrien/minibox/issues/515))
- **macbox:** Share Colima and VZ event and metrics infrastructure ([#513](/89jobrien/minibox/issues/513))
- **checkpoint:** Resolve production NoopVmCheckpoint wiring ([#517](/89jobrien/minibox/issues/517))
- **search:** Add local image discovery ([#250](/89jobrien/minibox/issues/250))
- **conformance:** Return typed execution results ([#216](/89jobrien/minibox/issues/216))
- **filesystem:** Use ID-mapped shared volumes; fixes #448 ([#448](/89jobrien/minibox/issues/448))
- **runtime:** Isolate containers with exclusive UID ranges; fixes #451 ([#451](/89jobrien/minibox/issues/451))
- **capabilities:** Expose typed backend matrix; fixes #231 ([#231](/89jobrien/minibox/issues/231))
- **volume:** Reject traversal paths in Dockerfile VOLUME instructions ([#452](/89jobrien/minibox/issues/452), [#231](/89jobrien/minibox/issues/231))
- **mcp:** Add --version flag to mcp MCP server
- **minibox-domain:** Add a policy evaluator port and a four-way decision
- **miniboxd:** Add a project-level minibox.toml config layer
- **xtask:** Add a capability-matrix drift gate
- **domain:** Add versioned isolation profile contract
- **domain:** Validate ContainerId with nutype and raise MSRV to 1.98
- **doctor:** Validate selected-adapter and privilege prerequisites
- **docs:** Derive production prerequisites from adapter capability checks
- **docs:** Derive production prerequisites from adapter capability checks
- **agentlint:** Flag stale `cargo xtask <command>` references in agent docs
- **krun:** Add exec-into-running-container support

### Miscellaneous

- **protocol:** Accept Wave 1 contract changes
- **repo:** Refresh documentation and tooling
- **context:** Collect cross-platform snapshot evidence
- .claude/skills/run-minibox/SKILL.md | 171 ++
- **mcp:** Merge MoA review fixes
- **xtask:** Merge MoA review fixes
- **tooling:** Merge MoA review fixes
- **docs:** Merge MoA review fixes
- Checkpoint workspace and Rust documentation
- **docs:** Refresh doc date stamps from pre-commit hook
- **docs:** Refresh doc date stamps ([#451](/89jobrien/minibox/issues/451))
- **xtask:** Acknowledge protocol contract changes from the #451 port ([#451](/89jobrien/minibox/issues/451))
- **xtask:** Refresh protocol-drift lock after the reconciliation merge
- **scripts:** Add a QEMU harness for the Linux-only minibox unit tests
- Fix workflow gaps found in a GHA audit ([#563](/89jobrien/minibox/issues/563))
- Pin every action to a SHA and give each required check one owner
- **repo:** Ignore taskit-todo-sync.lock
- **health:** Re-baseline metrics with the repaired collector
- **kgx:** Refresh context graph wiki from full reingest
- Track stable toolchain and finish MSRV alignment to 1.98
- Drop native-macos/native-windows cloud runners from context snapshot
- Update Cargo.lock for 0.34.0 bump and refresh handoff snapshot

### Other

- In-flight cap-std dep, async native network provider, protocol drift checks ([#516](/89jobrien/minibox/issues/516))
- Reapply "feat(runtime): isolate containers with exclusive UID ranges; fixes #451" ([#451](/89jobrien/minibox/issues/451))
- **runtime:** Log the child process's actual credentials after map install ([#526](/89jobrien/minibox/issues/526), [#526](/89jobrien/minibox/issues/526))
- Promote develop into staging
- Stage staging into release
- Finish release into main
- Sync main into develop

### Refactor

- **xtask:** Isolate context collection IO
- **quality:** Isolate runtime orchestration boundaries
- **core:** Move doctor and adapter registry into minibox-core ([#512](/89jobrien/minibox/issues/512))
- **site:** Replace 11 hand-drawn arch SVGs with Mermaid sources
- **xtask:** Drop redundant sort in production prerequisites render ([#3](/89jobrien/minibox/issues/3))

### Reverts

- Revert "feat(runtime): isolate containers with exclusive UID ranges; fixes #451" ([#451](/89jobrien/minibox/issues/451))

### Testing

- **xtask:** Verify saved context map output
- **mcp:** Cover stdio policy enforcement
- **xtask:** Pin context v3 accuracy contract
- **minibox:** Prototype rstest in the native isolation suite
- **native:** Fix three isolation tests that assert at the wrong layer ([#521](/89jobrien/minibox/issues/521))
- **xtask:** Pin capability-evidence gap as explicit, tested behavior

## 0.33.0 - 2026-08-26

### Bug Fixes

- **taskit:** Remove stale minibox-domain protocol surface
- **ci:** Remove failing taskit install from CI pipeline
- **mcp:** Structured tool errors, real policy gates, tracing
- **adapters:** Do not follow symlinks when tarring layers
- **xtask:** Harden musl_check against silent skip and link errors
- **xtask:** Use cargo zigbuild for the musl cross-check on macOS
- **smolvm:** Write docker-load script to file instead of inline sh -c arg
- **smolvm:** Boot requested image natively, drop docker dependency
- **mcp,smolvm:** Stop mixing VM boot noise into container stdout
- **xtask:** Scope pre-commit re-stage to *.rs, not the whole tree
- Extract cgroup resource-limit bounds validation into cross-platform module
- **testsuite:** Adapt tokio channels to ProgressSink trait
- **publish:** Add crux-plugin version requirement for crates.io
- **publish:** Remove unpublished crux-plugin dependency
- **publish:** Prepare mbx manifest for crates.io
- **lockfile:** Sync Cargo.lock for mbx publish
- **release:** Publish minibox-tui before mbx
- **release:** Publish CLI as minibox-cli
- **publish:** Allow crates.io release of minibox-tui
- **release:** Target minibox-cli trusted publisher
- **ci:** Allow TUI license and document VZ config
- **ci:** Align doc-sync required check name

### Documentation

- Update handoff
- Add docs/FEATURE_MATRIX.md and unignore it to fix CI staleness check
- Cross-link crate/support tier docs, record freeze lift (chain-e-7) ([#127](/89jobrien/minibox/issues/127))
- Backfill frontmatter on docs/core, close stabilization freeze ([#127](/89jobrien/minibox/issues/127), [#116](/89jobrien/minibox/issues/116))
- Fix self-referential staleness loop in tier docs frontmatter
- Resolve USAGE/TESTING/DEVELOPMENT doc-home collisions
- Make docs/core canonical for USAGE/TESTING/DEVELOPMENT
- Bump STABILITY_CHECKLIST source_sha after CONTRIBUTING.md link fix
- Record test-quality sweep findings
- Finalize test-quality review findings
- **rust:** Enforce API documentation coverage
- **minibox:** Cover Linux-only adapter APIs
- **release:** Codify crates.io policy and publishability gate

### Features

- **mbx:** Add typed RequestError variants for upgrade and run (me5)
- **scripts:** Agent-run logging for diagnose and standup
- **skills:** Add docs skill with provenance audit
- **daemon:** Track container runtime_id and fix image label prefix

### Miscellaneous

- Ignore dupehound scan scratch output
- **taskit:** Exclude xtask from version-consistency check
- **flow:** Rename branch pipeline roles to align with taskit convention
- **xtask:** Update protocol-drift.lock for landed protocol/error changes
- Refresh handoff state, prepush checkpoint, feature matrix date
- **ctx:** Session handoff record
- Untrack accidental docs/dist mdbook build output
- Refresh prepush checkpoint
- Refresh v0.33.0 prepush checkpoint
- Add trusted publishing workflow for mbx

### Other

- Promote develop into staging
- Stage staging into release
- Finish release into main
- Sync main into develop
- Fix PR CI failures in audit/deny by upgrading rmcp and updating MCP API usage
- Route Just recipes through crux pipelines
- Promote develop into staging
- Stage staging into release
- Finish release into main
- Sync main into develop
- Make mbx tui integration feature-gated
- Merge domain boundaries for v0.33.0
- Sync final publish fixes into v0.33.0

### Refactor

- Extract pure minibox domain layer

### Testing

- Pin #80 regression contracts, enforce #133 stability gates ([#80](/89jobrien/minibox/issues/80), [#133](/89jobrien/minibox/issues/133), [#80](/89jobrien/minibox/issues/80), [#133](/89jobrien/minibox/issues/133))
- Test(minibox)+docs: Tier 3 lifecycle failure tests ([#74](/89jobrien/minibox/issues/74)), lift freeze ([#127](/89jobrien/minibox/issues/127)) ([#74](/89jobrien/minibox/issues/74), [#127](/89jobrien/minibox/issues/127), [#74](/89jobrien/minibox/issues/74), [#127](/89jobrien/minibox/issues/127), [#117](/89jobrien/minibox/issues/117))
- Test(xtask)+feat: add zero-test guard for minibox-testsuite nextest runs (t16)

## 0.32.0 - 2026-08-15

### Bug Fixes

- **minibox-core:** Resolve P2 nitpick todos
- **minibox:** Resolve quick-win TODO items across core and handler crates ([#430](/89jobrien/minibox/issues/430), [#436](/89jobrien/minibox/issues/436), [#429](/89jobrien/minibox/issues/429), [#431](/89jobrien/minibox/issues/431), [#326](/89jobrien/minibox/issues/326), [#328](/89jobrien/minibox/issues/328), [#366](/89jobrien/minibox/issues/366))
- **ci:** Resolve compile errors on Linux target
- **xtask:** Skip integration_tests in unprivileged persistent VM ([#445](/89jobrien/minibox/issues/445)) ([#445](/89jobrien/minibox/issues/445))
- **ci:** Derive PartialEq on CgroupV2Limiter and LinuxNamespaceRuntime
- Complete protocol-drift CI trigger paths and clean up hook
- **handler:** Propagate net.attach error instead of swallowing it ([#10](/89jobrien/minibox/issues/10))
- **ci:** Install cargo-nextest for CLI conformance, skip krun when smolvm absent
- **fuzz:** Suppress unused variable warning in cgroup parent target
- **core:** Use AcqRel ordering for aggregate image size counter ([#426](/89jobrien/minibox/issues/426))
- **cli:** Replace process::exit with error returns in pipeline commands ([#427](/89jobrien/minibox/issues/427))
- **nix:** Remove darwinMinVersionHook causing DEVELOPER_DIR conflict
- **handler:** Add spawn-failure cleanup to streaming run path ([#425](/89jobrien/minibox/issues/425))
- Inline NoopImageGc in handler tests to avoid test-utils feature dep
- **xtask:** Update protocol-drift.lock for ProgressSink DIP refactor
- **xtask:** Prefix bare branch refs with origin/ in detect-changes
- **xtask:** Auto-format in pre-commit instead of fmt --check
- **ci:** Use smolvm adapter for CLI e2e tests, update protocol-drift.lock
- Wrap mpsc::Sender in Arc for DynProgressSink in exec test
- **ci:** Add security-events permission for SARIF upload, upgrade to codeql-action v4
- **crux:** Promote pipeline creates PRs instead of direct merges
- **crux:** Promote pushes next/staging directly, PR only for main
- **xtask:** Correct preflight path and add test-utils to coverage gate
- **miniboxd:** Add minibox-macros to dev-dependencies for config test macros
- **xtask:** Use skip(1) in docs lint arg parse so --sarif works via lint-docs alias
- **rustqual:** Remove unknown ignore_functions field; add untracked docs
- **clippy:** Add workspace-level allows for pedantic/nursery style lints; fix unused_async in macbox/miniboxd
- **clippy:** Deref &&str before to_string() calls
- **clippy:** Unreadable hex literal and conflicting Default impl
- **clippy:** Resolve 64 Linux-only clippy warnings across workspace
- Resolve MoA review HIGH findings (wave 1: F1-F3, F5, F7) [moa-review]
- Resolve MoA review HIGH findings (wave 2: F4, F8, D2) + v0.31.0 [moa-review]
- **ci:** Resolve stability-gates failures on develop
- **ci:** Resolve next branch CI failures
- **ci:** Fix rustqual SARIF truncation and protocol e2e pipe deadlock
- **ci:** Add HTTP connect/request timeouts and harden pull e2e test
- **ci:** Suppress unknown_lints for clippy::duration_suboptimal_units
- **ci:** Fix remaining duration_suboptimal_units allow missing unknown_lints
- **ci:** Remove ubuntu from protocol e2e matrix (requires root for native adapter)
- **ci:** Resolve next branch CI failures
- **xtask:** Suppress pedantic clippy lints in dev-tool crate
- **clippy:** Add allow attrs to suppress test-only lint violations under --all-targets
- **minibox:** Enable test-utils as default feature for compile-tests compatibility
- **tests:** Add time unit to smolvm --timeout arg (needs '60sec' not '60')
- **minibox:** Use NetworkMode::as_str() and propagate net.attach error ([#436](/89jobrien/minibox/issues/436), [#429](/89jobrien/minibox/issues/429))
- **deps:** Bump anyhow to 1.0.104
- **xtask:** Repair protocol-drift domain surface and no-unwrap test detection
- **deps:** Bump crossbeam-epoch/quinn-proto, ignore staged xtask deps
- Mbx pause/resume terminal response handling; ps polling parser
- **showcase:** Lifecycle scenario expected rm after stop on an ephemeral run
- **smolvm:** Run blocking VM exec calls via spawn_blocking
- **smolvm:** Load local images into VM cache ([#457](/89jobrien/minibox/issues/457))
- **ci:** Avoid no-unwrap comment false positive
- **minibox-cni:** Tolerate BrokenPipe when writing plugin stdin
- **minibox:** Fix colima adapter privilege drop, docker/nerdctl mismatch, container dir ownership
- **minibox:** Self-heal missing guest docker and fix load/run tag mismatch on smolvm ([#465](/89jobrien/minibox/issues/465), [#457](/89jobrien/minibox/issues/457), [#465](/89jobrien/minibox/issues/465), [#457](/89jobrien/minibox/issues/457))
- **minibox:** Clean up overlay/cgroup resources on container spawn failure ([#219](/89jobrien/minibox/issues/219))
- **docs,xtask:** Correct stale crate count doc, fix no-unwrap cfg(test) blind spot
- **security:** Close path-traversal vectors in CNI plugin exec and Colima archive import
- **taskit:** Update stale minibox-core-domain protocol surface path
- Strict MINIBOX_TEST_BIN_DIR lookup and prune unused deps
- **xtask:** Skip gitignored files when re-staging after prettier
- Apply sentinel suggestion-level fixes
- **ci,minibox-bench:** Fix stale FEATURE_MATRIX path check and bench registry fixture

### Documentation

- Update handoff
- Add READMEs for minibox-crux-plugin and smolbox, fix stale crate name in minibox-testsuite
- Update handoff — session 7 (Python removal, doc audit, colima build)
- Fix CLAUDE.md crate count, remove phantom bench refs, update coverage note ([#254](/89jobrien/minibox/issues/254))
- Fix 12 broken doc links, stale crate counts, and docs.yaml inventory
- Fix stale CI workflow table in TEST_INFRASTRUCTURE
- Mark 11 landed plans/specs as done ([#354](/89jobrien/minibox/issues/354), [#355](/89jobrien/minibox/issues/355), [#356](/89jobrien/minibox/issues/356))
- Mention crux pipeline equivalents in DEVELOPMENT.md
- Fix platform matrix accuracy, add code citations, auto timestamp, clarify stability gates
- **test-infra:** Correct CI workflow count (11), xtask test count (90), add new xtask commands
- Add canonical workflow table to DEVELOPMENT.md; chore: mark adapter registration duplication sites ([#161](/89jobrien/minibox/issues/161)) ([#161](/89jobrien/minibox/issues/161))
- Fix stale xtask commands, miniboxd dispatch, macbox/smolbox split, xtask file count
- Clarify platform support matrix; downgrade over-broad claims
- Clarify platform support matrix; downgrade over-broad claims (chain-a-4)
- Add code citations for implementation-status claims in docs/core/
- Add code citations for implementation-status claims (chain-e-2)
- Publish user-facing platform/backend capability matrix (chain-a-5)
- Publish user-facing platform/backend capability matrix (chain-a-5)
- Simplify DEVELOPMENT.md; document canonical cargo xtask workflow (chain-f-1)
- **minibox:** Update TEST_INFRASTRUCTURE with current test counts (tq-verify)
- **minibox:** Update TEST_INFRASTRUCTURE with current test counts (tq-verify)
- **minibox-core:** Define parallel layer pull failure model (chain-g-4)
- **minibox-core:** Define parallel layer pull failure model (chain-g-4)
- Bump last-updated dates to 2026-06-28
- Update handoff with 2026-07-01 session log
- Session plans, bench design doc, and missing reconcile test file
- **rules:** Replace anyhow mandate with miette in rust-patterns.md
- **rules:** Document qual:allow convention and clippy-in-tests pattern
- Fix crate count, doc links, and stale version refs
- Fix domain.rs attribution, path prefixes, and test file counts
- **memory:** Record final verification
- Update handoff
- **skills:** Add changed-file secret scan
- Refresh minibox project docs
- Document opt-in CNI networking prerequisites
- Add CNI networking OTEL design plan
- Fix crate count, deprecated xtask aliases, stale handler.rs ref
- **memory-bank:** Refresh active context, tech context, system patterns
- Add MINIBOX_ADAPTER/testing-import doc note, archive migration pointer ([#223](/89jobrien/minibox/issues/223))
- Refresh last-updated timestamps to 2026-08-14
- **readme:** Position minibox as agent-controllable, fix stale version/crate count
- Add vz adapter to feature matrix, close out design doc validation plan
- **vz:** Correct regression-fixed claim — VZLinuxBootLoader still broken
- **vz:** Rule out missing-platform-config as alternative explanation

### Features

- **xtask:** Setup-test-vm and test-in-vm improvements
- **minibox:** Add lifecycle failure tests for GH #219 ([#219](/89jobrien/minibox/issues/219))
- **minibox:** Add happy-path tests for manifest inspection handlers
- **minibox:** Persist paused container state across daemon restart ([#263](/89jobrien/minibox/issues/263)) ([#263](/89jobrien/minibox/issues/263), [#219](/89jobrien/minibox/issues/219), [#263](/89jobrien/minibox/issues/263))
- **miniboxd:** Add env overrides for PolicyConfig fields ([#432](/89jobrien/minibox/issues/432))
- **xtask:** Add docs-audit command for hybrid doc staleness detection
- **xtask:** Check daemon policy before selecting minibox backend ([#442](/89jobrien/minibox/issues/442))
- **xtask:** Add test-gke-profile and test-gke-adapter commands ([#258](/89jobrien/minibox/issues/258))
- **miniboxd:** Wire smolbox as primary adapter, smolvm default on all platforms ([#307](/89jobrien/minibox/issues/307), [#308](/89jobrien/minibox/issues/308), [#307](/89jobrien/minibox/issues/307))
- **minibox:** Add min_priority gate to ContainerPolicy and validate_policy ([#277](/89jobrien/minibox/issues/277))
- Feature-gate minibox::testing behind 'test-utils' feature ([#246](/89jobrien/minibox/issues/246))
- **xtask:** Add SARIF 2.1.0 output to check-protocol-drift
- **xtask:** Generic SARIF converter, clippy-sarif, lint-docs --sarif
- **crux:** Add smolvm smoke tests between promotion tiers
- **xtask:** Add promote subcommand for developânextâstagingâmain cascade
- **xtask:** Add promote subcommand — cascade-merge develop→next→staging→main
- **xtask:** Extend docs update-date to cover all Last-updated stamps (chain-e-3)
- **xtask:** Extend docs update-date to all Last-updated stamps (chain-e-3)
- **minibox-core:** Add StepRunnerCapability declarations to registry (t9)
- **minibox-core:** Add StepRunnerCapability declarations to registry (t9)
- **minibox-core:** Propagate step aliases through workflow execution context (t7)
- **minibox-core:** Propagate step aliases through workflow execution context (t7)
- **xtask:** Add check-protocol-sites subcommand (chain-h-2)
- **xtask:** Add check-protocol-sites subcommand (chain-h-2)
- **minibox-core:** Evaluate if-guard expressions on WorkflowStep (t8)
- **minibox-core:** Evaluate if-guard expressions on WorkflowStep (t8)
- **miniboxd:** Centralize adapter validation with VALID_ADAPTERS constant (chain-f-2)
- **miniboxd:** Centralize adapter validation with VALID_ADAPTERS (chain-f-2)
- **minibox-core:** Determine_final_phase aggregates worst-case step status (t10)
- **minibox-core:** Determine_final_phase aggregates worst-case step status (t10)
- **miniboxd:** Add --adapter CLI flag for adapter selection (chain-f-3)
- **miniboxd:** Add --adapter CLI flag for adapter selection (chain-f-3)
- **xtask:** Add lint-paths subcommand (t11)
- **xtask:** Add lint-paths subcommand (t11)
- **mbx:** Add diagnose subcommand (chain-f-4)
- **mbx:** Enhance diagnose subcommand with log fetching (chain-f-4)
- **xtask:** Add demo subcommand (chain-h-4)
- **errors:** Add miette diagnostics for rich CLI error rendering
- **testsuite:** Replace ConformanceTest boilerplate with conformance_test! macro
- **minibox-bench:** Dedicated bench crate with hot-path coverage (wave A)
- **minibox-bench:** Linux hot-path benches (wave B)
- **bench:** Regression tooling, Justfile, nightly CI (wave C)
- **minibox-core:** Add Send + Sync to FilesystemProvider; remove stale TODO
- Add e2e showcase suite, narrated demo, and xtask CLI schema
- **mcp:** Add stdio control surface
- **minibox-cni:** Scaffold crate
- **minibox-cni:** Add CniError type
- **minibox-cni:** Add CNI result and error-payload types
- **minibox-cni:** Add NetworkConfigList/.conflist parsing
- **minibox-cni:** Add exec_plugin happy-path + not-found handling
- **minibox-cni:** Add NetworkConfigList::add chain orchestration
- **minibox-cni:** Add NetworkConfigList::del best-effort teardown
- **minibox-cni:** Implement NetworkProvider via CniNetworkProvider
- **minibox:** Add opt-in cni feature flag
- **miniboxd:** Construct CniNetworkProvider for bridge mode behind cni feature
- **minibox:** Instrument handle_run with OTEL span
- **minibox:** Instrument LinuxNamespaceRuntime::spawn_process with OTEL span
- **mbx:** Add CNI plugin preflight check to mbx doctor
- **minibox-core:** Add ManifestTooLarge and LayerTooLarge RegistryError variants
- **xtask:** Fold preflight.nu checks into cargo xtask doctor
- **minibox:** Enforce mount immutability ratchet via seccomp filter fixes #449 ([#449](/89jobrien/minibox/issues/449))
- **xtask:** Pre-bake test deps into cached VM image (Phase C) fixes #446 ([#446](/89jobrien/minibox/issues/446))
- **xtask:** Switch minibox test-in-vm to --network none when deps are cached fixes #441 ([#441](/89jobrien/minibox/issues/441))
- **xtask:** Support cross-rs as alternative cross-compiler for test-in-vm fixes #443 ([#443](/89jobrien/minibox/issues/443))
- **xtask:** Wire sandbox_tests, system_tests, cli_e2e_tests into test-in-vm fixes #444 ([#444](/89jobrien/minibox/issues/444))
- **deps:** Feature-gate reqwest behind registry feature fixes #447 ([#447](/89jobrien/minibox/issues/447))
- **minibox-tui:** Add read-only TUI dashboard, mbx tui subcommand
- Add Nushell completion generation
- Colima commit adapter, image lease conformance suite, musl prepush gate
- **xtask:** Add SKIP_PHASE_2 env var for local conformance skip fixes #227 ([#227](/89jobrien/minibox/issues/227))
- **minibox:** Pull smolvm images via host-side registry instead of in-VM docker
- **macbox:** Restore vz cargo feature and dependencies
- **macbox:** Restore vz adapter module tree and daemon wiring ([#305](/89jobrien/minibox/issues/305))
- **miniboxd:** Restore vz_main platform dispatch ([#305](/89jobrien/minibox/issues/305))
- **miniboxd:** Wire AdapterSuite::Vz into adapter registry

### Miscellaneous

- Add branch protection rulesets and merge_group triggers
- Move slow tests (coverage, archive, shuttle, turmoil) to nightly
- Update protocol-drift hashes after TQ_NO_SUT test renames
- Run protocol and CLI e2e tests on macOS + Ubuntu (GHA-hosted)
- Track bump and promote state files in git
- **mbx:** Remove stale colima adapter from doctor diagnostics ([#274](/89jobrien/minibox/issues/274))
- Uncomment target triples in deny.toml ([#255](/89jobrien/minibox/issues/255))
- Upload protocol-drift SARIF to GitHub Code Scanning
- **crux:** Add merge.crux pipeline mirroring CI merge gates
- Add rustqual SARIF upload to lint job
- **crux:** Switch merge pipeline to shell::exec for live output
- **crux:** Add pre-commit, prepush, verify, and full-gate pipelines
- **crux:** Add promote pipeline for stability cascade
- Add promote workflow using crux pipeline
- **xtask:** Add missing checkpoint, dotenv, and xconfig modules
- Xtask refactor, handler/state updates, rustqual sweep
- Add inline TODO markers for FilesystemProvider Send+Sync and macbox socket boilerplate
- Raise handler complexity threshold; remove test_ prefix in domain.rs tests
- Expand .gitignore for target, .ctx, editor, Claude local, AI caches
- Cargo update (48 packages, Rust 1.85 compat)
- **xtask:** Pin sha2 to 0.10 to eliminate duplicate with workspace
- Add wave-status.json for tq-verify task tracking
- Update wave-status chain-g-4 done
- **merge:** PR-based auto-promote cascade for stability pipeline
- **pr:** Add CI passed summary job to PR workflow
- Remove reviewdog workflow
- Add taskit.toml with flow config for develop→next→staging→main pipeline
- Add taskit-protocol.lock (initial snapshot of 10 protocol surfaces)
- Gitignore .taskit-state.json (taskit runtime state file)
- Remove .taskit-state.json from tracking (now in .gitignore)
- Also gitignore .taskit-cache/
- **merge:** PR-based auto-promote cascade for stability pipeline
- **pr:** Add CI passed summary job to PR workflow
- Remove duplicate propagation entries, resolved TODOs, and stale comment blocks ([#307](/89jobrien/minibox/issues/307), [#161](/89jobrien/minibox/issues/161), [#161](/89jobrien/minibox/issues/161))
- **xtask:** Add miette+thiserror deps for musl cross-check diagnostic
- Add debtmap config, refactor design/plan docs, and handoff updates
- Bump docs timestamps and sync handoff state
- Bump docs timestamps to 2026-07-22
- **scripts:** Add self-review archiver
- Sync handoff state
- Add rustic backup secret workflow
- Add minibox-cni to nextest recipe
- Revert unintended inclusion of scripts/standup.nu in prior commit
- **handoff:** Regenerate HANDOFF.minibox.minibox.yaml formatting
- **handoff:** Regenerate handoff records and memory-bank notes
- **docs:** Stamp last-updated dates (2026-08-08)
- **handoff:** Regenerate HANDOFF.minibox.minibox.yaml after clean commit
- **handoff:** Regenerate HANDOFF.minibox.minibox.yaml formatting
- **handoff:** Regenerate HANDOFF.minibox.minibox.yaml (hj formatting churn)
- **handoff:** Regenerate HANDOFF.minibox.minibox.yaml formatting
- **handoff:** Regenerate session-end handoff records
- **handoff:** Regenerate session-end handoff records
- **handoff:** Regenerate session-end handoff records
- **ci:** SHA-pin third-party actions in release.yml fixes #200 ([#200](/89jobrien/minibox/issues/200))
- Run cargo audit/deny on PRs to main fixes #179 ([#179](/89jobrien/minibox/issues/179))
- Enforce e2e serialization in runner config fixes #230 ([#230](/89jobrien/minibox/issues/230))
- **handoff:** Regenerate session-end handoff records
- **lint:** Document and enforce preferred Rust idiom policy fixes #228 ([#228](/89jobrien/minibox/issues/228))
- **handoff:** Regenerate session-end handoff records
- Add cargo doc check on PRs fixes #211 ([#211](/89jobrien/minibox/issues/211))
- **handoff:** Refresh doc timestamps and handoff log to 2026-08-15
- Update prepush checkpoint
- **taskit:** Refresh protocol-drift lockfile hashes
- Update prepush checkpoint
- Gitignore .ctx/HANDOFF.*.minibox.state.yaml
- **merge:** PR-based auto-promote cascade for stability pipeline
- **pr:** Add CI passed summary job to PR workflow

### Other

- Refactor comments for clarity in state.rs
- Add nix flake for reproducible dev shell and builds
- Update OpenAI model version in agentbox-council.nu
- Update agentbox-meta-agent.nu
- Raise rustqual score from 81.8% to 90.1%
- **chain-d-4b:** Handle_list conformance tests
- **chain-d-4cde:** Policy/ContainerId/logs conformance tests
- **chain-g5:** Xtask demo subcommand
- Promote develop into next
- Stage next into staging
- Promote develop into next
- Stage next into staging
- Finish staging into main
- Sync main into develop
- Define rootfs metadata contract on ContainerRecord
- Promote develop into next
- Stage next into staging
- Finish staging into main
- Add GitHub Actions workflow for rust-clippy analysis
- Initial plan
- Investigate turmoil CI failure
- Fix nightly turmoil job missing cargo-nextest install
- Sync main into develop
- Promote develop into next
- Stage next into staging
- Finish staging into main
- Sync main into develop
- Promote develop into next
- Stage next into staging
- Finish staging into main
- Sync main into develop
- Update

### Refactor

- **minibox:** Extract cross-platform fs_util for macOS-testable code
- **minibox:** Rustqual fixes for fs_util and nesting
- **minibox:** Rustqual improvements for minibox-macros and minibox lib
- **minibox:** Rustqual improvements for macbox and miniboxd
- **minibox-core:** Rustqual improvements for image module
- Rustqual TQ sweep — test renames, config exclusions, macro extraction
- **fuzz:** Consolidate into single top-level fuzz/ workspace
- **core:** Move parse_volume/parse_mount to BindMount impl in minibox-core
- **minibox-core:** Remove pub from cfg(test)-gated functions in domain.rs ([#430](/89jobrien/minibox/issues/430))
- **smolbox:** Simplify version parsing in preflight ([#433](/89jobrien/minibox/issues/433))
- Improve rustqual complexity score (58.8% -> 64.7%)
- **handler:** Replace policy clone+mutate with PolicyOverride ([#431](/89jobrien/minibox/issues/431))
- **core:** Replace tokio channel params in domain ports with ProgressSink trait fixes #278 ([#278](/89jobrien/minibox/issues/278))
- Replace type_complexity allow with dedicated factory type alias ([#259](/89jobrien/minibox/issues/259))
- **deps:** Consolidate quickcheck tests into proptest, remove quickcheck dep
- **rustqual:** Eliminate SRP_PARAMS/FRAGMENT/BOILERPLATE/TQ findings workspace-wide
- **macbox:** Extract bind_socket() helper, eliminate 3x duplication
- **miniboxd:** Extract init_daemon_tracing from run_daemon
- **miniboxd:** Extract select_and_validate_adapter_suite from run_daemon
- **miniboxd:** Extract prepare_daemon_directories from run_daemon
- **miniboxd:** Extract build_metrics_recorder from run_daemon
- **miniboxd:** Extract resolve_container_policy from run_daemon
- **miniboxd:** Extract bind_and_secure_socket from run_daemon
- **miniboxd:** Extract install_shutdown_signal_handlers from run_daemon
- **mbx:** Extract handle_container_output from exec::execute
- **mbx:** Extract spawn_stdin_relay_task from exec::execute
- **mbx:** Extract send_initial_pty_size from exec::execute
- **mbx:** Extract spawn_sigwinch_forwarder_task from exec::execute
- **mbx:** Extract handle_exec_started from exec::execute
- **minibox-core:** Scaffold domain/ module, move error/ids/state
- **minibox-core:** Move filesystem.rs out of domain legacy
- **minibox-core:** Move runtime.rs out of domain legacy (AsAny/macro risk)
- **minibox-core:** Move image.rs out of domain legacy
- **minibox-core:** Move exec.rs out of domain legacy
- **minibox-core:** Move pty.rs out of domain legacy
- **minibox-core:** Move checkpoint.rs out of domain legacy
- **minibox-core:** Move capability.rs out of domain legacy
- **minibox-core:** Move metrics.rs out of domain legacy
- **minibox-core:** Move workflow.rs out of domain legacy, delete legacy.rs
- **mocks:** Extract fake! macro for mock state locking; add install-hooks recipe
- **minibox:** Remove unused install_mount_immutability_filter_best_effort ([#449](/89jobrien/minibox/issues/449))
- **minibox,macbox:** Remove orphaned domain.rs, dedup smolvm vm_exec, fix macbox clippy debt

### Styling

- **minibox:** Use Display instead of Debug formatting for paths in gke adapter

### Testing

- **minibox:** Fill nesting test gaps
- **minibox:** Add regression tests for handle_update restart ContainerRecord gap ([#178](/89jobrien/minibox/issues/178)) ([#178](/89jobrien/minibox/issues/178), [#116](/89jobrien/minibox/issues/116))
- **handler:** Add coverage for handle_list_pipelines and handle_show_pipeline ([#116](/89jobrien/minibox/issues/116)) ([#116](/89jobrien/minibox/issues/116))
- **smolbox:** Close test dimension gaps (T1/T4/T5/T6)
- **crux-plugin:** Add fuzz targets for build_request and Request parsing
- **fuzz:** Add targets for dockerfile, www-authenticate, cgroup path
- **fuzz:** Add targets for digest verification and daemon config parsing
- **fuzz:** Add targets for bind-mount, path validation, and network config
- **minibox:** Add error-path coverage for daemon handler lifecycle
- **minibox:** Add error-path coverage for daemon handler lifecycle (chain-b-3)
- **minibox:** Increase handler function coverage toward 80% threshold (chain-b-4a)
- **conformance:** Build/extend conformance test suite (chain-d-1)
- **minibox:** Raise handler error-path coverage +13 (chain-b-4b)
- **minibox:** Raise handler error-path coverage +13 (chain-b-4b)
- **minibox:** Add e2e image fixtures and build script (builder-e2e-images)
- **minibox:** Add e2e image fixtures and build script (builder-e2e-images)
- **minibox-testsuite:** Pause/resume handler conformance tests (chain-d-4a)
- **minibox-testsuite:** Pause/resume handler conformance tests (chain-d-4a)
- **minibox-core:** Expand parallel layer pull test coverage (chain-g-5)
- **minibox-core:** Expand parallel layer pull test coverage (chain-g-5)
- **minibox-testsuite:** Handle_list conformance tests (chain-d-4b)
- **minibox-testsuite:** Policy rejection conformance tests (chain-d-4c)
- **minibox-testsuite:** ContainerId validation edge cases (chain-d-4d)
- **minibox-testsuite:** Handle_logs conformance tests (chain-d-4e)
- **minibox-cni:** Cover exec_plugin structured CNI error path
- **minibox-cni:** Cover exec_plugin raw process-failure path
- **minibox-cni:** Cover add() mid-chain rollback
- **protocol:** Classify workflow steps as non-terminal
- **miniboxd:** Add missing unit tests for resolve_container_policy, AdapterSuite, and AdapterSelectionError
- **xtask:** Track split domain surfaces in protocol drift expectations
- **minibox-core:** Add proptest for ImageRef::parse totality fixes #177 ([#177](/89jobrien/minibox/issues/177))
- **minibox-crux-plugin:** Add invoke_run integration coverage ([#176](/89jobrien/minibox/issues/176))
- **minibox:** Add spawn failure lifecycle coverage fixes #219 ([#219](/89jobrien/minibox/issues/219))
- **xtask:** Guard test_unit's invoked binary set against silent drift ([#186](/89jobrien/minibox/issues/186))
- **minibox:** Restore explicit assertion in commit_empty_upperdir_returns_error fixes #185 ([#185](/89jobrien/minibox/issues/185))
- **xtask:** Add borrow checker fixture files and update docs
- **macbox:** Restore vz isolation test suite ([#305](/89jobrien/minibox/issues/305))
- **macbox:** Restore vz_adapter_smoke test ([#305](/89jobrien/minibox/issues/305))

## 0.31.0 - 2026-05-27

### Bug Fixes

- **tests:** Replace sleep-waits with polling, extract shared helper, fix lossy cast
- **security:** Add prefix guards on cleanup remove_dir_all paths (#council-3)
- **minibox:** Address blocking review findings for nesting

### Documentation

- Clarify platform support matrix, downgrade over-broad claims ([#159](/89jobrien/minibox/issues/159)) ([#159](/89jobrien/minibox/issues/159))
- Add code citations for implementation-status claims ([#132](/89jobrien/minibox/issues/132)) ([#132](/89jobrien/minibox/issues/132))

### Features

- **xtask:** Wire smolfiles into test-in-vm, add --smolfile flag
- **minibox:** Add nested container support (Tasks 1-5)
- **minibox:** Add overlay-on-overlay probe and wire into preflight
- **miniboxd:** Inject MINIBOX_NEST_DEPTH into container env
- **minibox:** Overlay tmpfs fallback and cgroup delegation for nesting

### Miscellaneous

- Add borrow-fixtures/quickcheck/turmoil/shuttle to conformance; add coverage-check/lint-docs/check-protocol-drift to merge; widen lint+test-unit branch scope
- Add verify xtask gate, replace test sleeps with polling, cleanup
- Remove redundant run-cgroup-tests scripts ([#171](/89jobrien/minibox/issues/171)) ([#171](/89jobrien/minibox/issues/171))

### Testing

- Add meaningful assertions to 8 no-op construction tests
- **smolvm:** Add smoke tests for SmolVmFixture + smolfiles
- **miniboxd:** Add nesting env var integration test

## 0.30.0 - 2026-05-26

### Bug Fixes

- **ci:** Replace cancel-on-failure with ci-ok sentinel job
- **ci:** Ignore pty_exec_echo_roundtrip in unprivileged CI
- **ci:** Harden release, reviewdog, and issue triage workflows
- **ci:** Add missing daily_orchestration.rs and fix version bump for workspace deps
- Update socket-auth regression expectations ([#313](/89jobrien/minibox/issues/313))
- Close clone closure and pipe fds on spawn paths ([#314](/89jobrien/minibox/issues/314))
- **ci:** Pre-trust workspace dir on self-hosted runner before checkout
- Apply sentinel suggestion-level fixes
- **ci:** Use absolute paths for cargo-geiger manifest-path
- **ci:** Make cargo-geiger non-blocking in nightly workflow
- **daemon:** Propagate spawn failures to caller in run_inner
- Resolve cherry-pick conflicts from P0 wave integration
- **ci:** Trim whitespace from AI classification output in issue triage
- **xtask:** Check generate-report exit status in conformance gate
- **minibox:** Bound daemon request frames before buffering ([#310](/89jobrien/minibox/issues/310))
- **minibox:** Populate layer_digests with content digests, not filesystem paths ([#331](/89jobrien/minibox/issues/331))
- **registry:** Enforce total image pull size limit and clean up warnings ([#319](/89jobrien/minibox/issues/319), [#322](/89jobrien/minibox/issues/322), [#323](/89jobrien/minibox/issues/323))
- **ghcr:** Verify layer digests before caching ([#309](/89jobrien/minibox/issues/309))
- **security:** Bound request frames and redact sensitive logs (#310, #311) ([#310](/89jobrien/minibox/issues/310), [#311](/89jobrien/minibox/issues/311), [#310](/89jobrien/minibox/issues/310), [#311](/89jobrien/minibox/issues/311), [#310](/89jobrien/minibox/issues/310), [#311](/89jobrien/minibox/issues/311))
- **minibox-core:** Add dedicated test for container_id digest exclusion ([#330](/89jobrien/minibox/issues/330))
- **xtask:** Wire missing borrow-fixtures subcommand and version-staged helpers
- **ci:** Cargo fmt on handler test files
- **ci:** Cargo fmt on remaining handler test files
- **ci:** Handle multiple #[cfg(test)] blocks in no-unwrap gate
- **minibox:** Unwrap -> expect in integration test files
- **miniboxd:** Unwrap -> expect in tests; context? in production listener
- Unwrap -> expect across minibox-core, minibox, miniboxd test code
- Unwrap -> expect in minibox-core and xtask test code; update TODO issue refs
- **core:** Replace unimplemented! panics in registry_router with proper errors ([#353](/89jobrien/minibox/issues/353)) ([#353](/89jobrien/minibox/issues/353))
- **minibox:** Handle WorkflowStepComplete/WorkflowComplete in is_terminal and exhaustive test match
- **minibox-core:** Remove duplicate ExprVar/StepRetry/WorkflowStep defs from cherry-pick merge
- **xtask:** Respect CARGO_TARGET_DIR when locating test binaries
- **xtask:** Resolve workspace root from CWD instead of CARGO_MANIFEST_DIR
- **core:** Carry layer digest through parallel pull task failures ([#151](/89jobrien/minibox/issues/151)) ([#151](/89jobrien/minibox/issues/151))
- **test:** Resolve compile errors in lifecycle error-path tests, add MockFilesystem::with_cleanup_failure
- **xtask:** Rewrite coverage_check to use llvm-cov JSON output, add parser tests ([#129](/89jobrien/minibox/issues/129)) ([#129](/89jobrien/minibox/issues/129))
- **conformance:** Wire all 9 conformance modules into mod.rs (51 tests total)
- **xtask:** Rename minibox-conformance refs to minibox-testsuite
- **ci:** Audit and fix workflow files
- **ci:** Update protocol-drift lock after contract changes
- **ci:** Update protocol-sites expected count to 4 (krun adapter suite)
- **ci:** Correct miniboxd path in stability-gates protocol-sites check
- **ci:** Resolve stale-names violations and add promote script
- **scripts:** Correct nu slice syntax in promote.nu
- **scripts:** Fix bench-agent.nu multi-line external command parse error
- **scripts:** Fix FILE_PWD path doubling in 9 nu script wrappers
- **core:** Eliminate P0 unwrap/expect in production code
- **deps:** Downgrade hyper to 1.8.1 for self-hosted runner compat
- **ci:** Add cargo fetch --locked on self-hosted jobs; fix actionlint dir invocation
- **ci:** Pass .github/workflows/*.yml glob to actionlint instead of directory
- **ci:** Fix actionlint directory invocation in pr.yml
- **ci:** Suppress known actionlint false positives in config
- **ci:** Actionlint shellcheck suppressions, ci-watch timing, detect-changes workspace coverage
- **ci:** Correct actionlint ignore pattern for models permission scope
- **ci:** Bump actionlint to 1.7.12 in merge and pr workflows
- **ci:** Repair e2e/integration/archive test failures
- **macbox:** Enable smolvm networking for image pulls
- **macbox:** Use linux/arm64 platform in KrunRegistry for OCI manifest resolution
- **minibox:** Import check_oom_killed and generate_container_id in handler tests
- **minibox:** Add missing handler module files to git
- **ci:** Replace --exclude with filter expression for nextest archive run
- **test:** Replace fork with Command, fix binary path, recursive cleanup ([#402](/89jobrien/minibox/issues/402))
- **mbx:** Cap CLI help width to 80 columns
- **mbx:** Extract embedded tag from image reference
- **minibox-core:** Use linux as default OCI platform OS
- **miniboxd:** Use DockerHubRegistry for smolvm adapter suite
- **test:** Smolvm helpers use positional args, add missing CommandExt import
- **ci:** Remove duplicate DockerHubRegistry import in miniboxd main
- **ci:** Exclude cli_e2e and smolvm_e2e from archive test run
- **ci:** Also exclude protocol_e2e_tests from archive run
- Update protocol drift hashes and fix unsigned comparison warning
- **miniboxd:** Cleanup test helpers — fixes #403 #404 #405 #406 #407 #408 #409 ([#403](/89jobrien/minibox/issues/403), [#404](/89jobrien/minibox/issues/404), [#405](/89jobrien/minibox/issues/405), [#406](/89jobrien/minibox/issues/406), [#407](/89jobrien/minibox/issues/407), [#408](/89jobrien/minibox/issues/408), [#409](/89jobrien/minibox/issues/409), [#404](/89jobrien/minibox/issues/404), [#403](/89jobrien/minibox/issues/403), [#405](/89jobrien/minibox/issues/405), [#406](/89jobrien/minibox/issues/406), [#407](/89jobrien/minibox/issues/407), [#408](/89jobrien/minibox/issues/408), [#409](/89jobrien/minibox/issues/409))
- **ci:** Skip gke_suite test when proot is missing, add Debug to CmdOutput
- **whatidid:** Warn on malformed events in harvest ([#416](/89jobrien/minibox/issues/416))
- **ci:** Update execute() test to use RunOpts struct
- **ci:** Broaden proot skip guard to match wrapped error message
- **test:** Increase retry count in race_subscribe_vs_broadcast
- **ci:** Pin hyper to 1.8.1 and remove unused smolbox deps
- **ci:** Convert InternalPath to PathBuf in ContainerConfig construction
- **ci:** Fix InternalPath/PathBuf mismatches in runtime test code
- **ci:** Add From<&str> for InternalPath, fix runtime test construction
- **test:** Update miniboxd integration tests for RunParams refactor
- **test:** Update close_range regression test for named constant
- **security:** Resolve P0 issues — env key validation, actual-bytes size counter, ValidatedPath TOCTOU ([#428](/89jobrien/minibox/issues/428), [#422](/89jobrien/minibox/issues/422), [#421](/89jobrien/minibox/issues/421), [#424](/89jobrien/minibox/issues/424), [#428](/89jobrien/minibox/issues/428), [#422](/89jobrien/minibox/issues/422), [#421](/89jobrien/minibox/issues/421))
- **xtask:** Skip cgroup_tests on unprivileged VM backends ([#445](/89jobrien/minibox/issues/445)) ([#445](/89jobrien/minibox/issues/445), [#355](/89jobrien/minibox/issues/355))
- **test:** Update close_range regression test for named constant

### Documentation

- Add CHANGELOG for public release history
- Add TESTING.md — full test strategy reference
- **xtask:** Fix stale commands and missing entries in README
- Fix stale content in CRATE_INVENTORY, TEST_INFRASTRUCTURE, CRATE_TIERS, DEVELOPMENT
- **crates:** Update mbx, miniboxd, macbox READMEs for accuracy
- Mark minibox-nightly-geiger, godmode-hook, prepush-skip as done
- Document execution manifest format and attestation roadmap ([#9](/89jobrien/minibox/issues/9), [#329](/89jobrien/minibox/issues/329))
- Align security invariants with current code fixes #317 ([#317](/89jobrien/minibox/issues/317), [#319](/89jobrien/minibox/issues/319))
- Add mutation audit checklist for security modules ([#341](/89jobrien/minibox/issues/341)) ([#341](/89jobrien/minibox/issues/341))
- Update handoff
- Update ROADMAP — reflect 2026-05-13 shipped items and P0 coverage progress
- Update all .md refs to .mbx.md after docs rename
- **ctx:** Add promotion engine plan, godmode tasks, and handoff updates
- **plans:** Add issue chain ordering plan for stabilization sprint
- Clarify daemon state persistence model ([#114](/89jobrien/minibox/issues/114)) ([#114](/89jobrien/minibox/issues/114))
- **specs:** Specify layer storage state machine for parallel pulls ([#149](/89jobrien/minibox/issues/149)) ([#149](/89jobrien/minibox/issues/149))
- **specs:** Specify layer storage state machine for parallel pulls ([#149](/89jobrien/minibox/issues/149)) ([#149](/89jobrien/minibox/issues/149))
- Remove VZ backend reference from macbox description in CRATE_TIERS.mbx.md
- Make FEATURE_MATRIX.mbx.md single source of truth for feature status ([#131](/89jobrien/minibox/issues/131)) ([#131](/89jobrien/minibox/issues/131))
- Fix feature-status contradictions in README.md and CLAUDE.md ([#120](/89jobrien/minibox/issues/120)) ([#120](/89jobrien/minibox/issues/120))
- **specs:** Formalize LimitedStream contract for layer size enforcement ([#150](/89jobrien/minibox/issues/150)) ([#150](/89jobrien/minibox/issues/150))
- Clarify platform support claims and add adapter/OS caveats ([#159](/89jobrien/minibox/issues/159)) ([#159](/89jobrien/minibox/issues/159))
- Add code citations to FEATURE_MATRIX.mbx.md status claims ([#132](/89jobrien/minibox/issues/132)) ([#132](/89jobrien/minibox/issues/132))
- Publish platform capability matrix — add cross-doc links ([#115](/89jobrien/minibox/issues/115)) ([#115](/89jobrien/minibox/issues/115))
- **specs:** Define end-to-end failure model for parallel layer pulls ([#148](/89jobrien/minibox/issues/148)) ([#148](/89jobrien/minibox/issues/148))
- Clarify mandatory vs advisory stability gates in STABILITY_CHECKLIST.mbx.md ([#136](/89jobrien/minibox/issues/136)) ([#136](/89jobrien/minibox/issues/136))
- **freeze:** Formally declare net-new surface freeze, add CONTRIBUTING.md ([#127](/89jobrien/minibox/issues/127)) ([#127](/89jobrien/minibox/issues/127))
- **dev:** Simplify developer tooling entrypoints with canonical workflow guide ([#162](/89jobrien/minibox/issues/162)) ([#162](/89jobrien/minibox/issues/162))
- **support-tiers:** Define Tier 1/2/3 support tiers for crates and adapters ([#117](/89jobrien/minibox/issues/117)) ([#117](/89jobrien/minibox/issues/117))
- **conformance:** Document minibox-conformance test suite structure and usage ([#71](/89jobrien/minibox/issues/71)) ([#71](/89jobrien/minibox/issues/71), [#71](/89jobrien/minibox/issues/71), [#67](/89jobrien/minibox/issues/67), [#62](/89jobrien/minibox/issues/62))
- **miniboxd:** Document adapter selection as internal to miniboxd; simplify start scripts ([#168](/89jobrien/minibox/issues/168)) ([#168](/89jobrien/minibox/issues/168))
- **code-style:** Rename section 5 heading to just Architecture
- Update branch pipeline references from stable to staging
- **plans:** Mark 5 landed plans as done
- **plans:** Add refactoring and A-series testing plans (#354 #355 #356 #368-#372) ([#354](/89jobrien/minibox/issues/354), [#355](/89jobrien/minibox/issues/355), [#356](/89jobrien/minibox/issues/356), [#368](/89jobrien/minibox/issues/368), [#372](/89jobrien/minibox/issues/372))
- Update handoff — refactoring plans + domain nix cleanup merged
- Add ci-watch to CLAUDE.md and full scripts inventory to DEVELOPMENT.md
- **claude:** Add session learnings to CLAUDE.md
- **claude:** Move local-only notes out of CLAUDE.md
- **claude:** Reference .claude.local.md at top of CLAUDE.md
- Fix conformance plan errors — fixes #377 ([#377](/89jobrien/minibox/issues/377))
- Correct adapter suite coverage matrix against code
- Document verifiable execution manifest format and attestation path ([#367](/89jobrien/minibox/issues/367))
- Update handoff — session 4, test-in-vm xtask + smolvm output_reader fix
- Populate memory-bank files and update AGENTS.md refs
- Update handoff — session 5, P0 security fixes, develop→next→staging promoted

### Features

- **xtask:** Rate-limit minor version bumps to once per calendar day
- **ci:** Add daily nightly/YYYYMMDD tagged releases
- **hooks:** Implement secret-scanner with obfsck redact and gitleaks
- **daemon:** Wire ContainerPolicy CLI/env config and add policy gate tests
- **xtask:** Add check-adapter-coverage and check-no-unwrap gates
- **xtask:** Add check-adapter-coverage and check-no-unwrap gates
- **minibox-core:** Add ExecutionPolicy for manifest-based admission control
- Externally verifiable execution (Tasks 1-5) ([#325](/89jobrien/minibox/issues/325), [#326](/89jobrien/minibox/issues/326), [#327](/89jobrien/minibox/issues/327), [#328](/89jobrien/minibox/issues/328))
- Wire execution manifest info into run handlers and state tracking
- **daemon:** Implement container restart in handle_update
- Wire gke_adapter_isolation_tests into just test-integration fixes #285 ([#285](/89jobrien/minibox/issues/285))
- Add just install-hooks recipe and document in onboarding fixes #293 ([#293](/89jobrien/minibox/issues/293))
- **xtask:** Add 5 new protocol-drift golden surfaces
- **xtask:** Re-wire cas overlay and test_linux adapters for smolvm ([#357](/89jobrien/minibox/issues/357))
- **minibox-core:** Add WorkflowStep, WorkflowDef, PhaseOutcome protocol types ([#358](/89jobrien/minibox/issues/358)) ([#358](/89jobrien/minibox/issues/358))
- **minibox-core:** Add StepRunner trait, StepRunnerRegistry, 4 builtin runners ([#359](/89jobrien/minibox/issues/359)) ([#359](/89jobrien/minibox/issues/359))
- **minibox-core:** Add WorkflowStep, WorkflowDef, PhaseOutcome protocol types ([#358](/89jobrien/minibox/issues/358)) ([#358](/89jobrien/minibox/issues/358))
- **minibox-core:** Add StepRunner trait, StepRunnerRegistry, 4 builtin runners ([#359](/89jobrien/minibox/issues/359)) ([#359](/89jobrien/minibox/issues/359))
- **minibox-core:** Add StepCompletion and determine_step_completion with retry/timeout logic ([#361](/89jobrien/minibox/issues/361)) ([#361](/89jobrien/minibox/issues/361))
- **xtask:** Add promote subcommand with dev->testing->staging->main tier pipeline ([#363](/89jobrien/minibox/issues/363)) ([#363](/89jobrien/minibox/issues/363))
- **minibox-core:** Add WorkflowState, resolve_step_vars, propagate_output ([#360](/89jobrien/minibox/issues/360)) ([#360](/89jobrien/minibox/issues/360))
- **minibox-core:** Add steps_before and resume_workflow for StartFromStep resumability ([#362](/89jobrien/minibox/issues/362)) ([#362](/89jobrien/minibox/issues/362))
- **daemon:** Improve state reconciliation on restart — mark live-pid containers Orphaned ([#160](/89jobrien/minibox/issues/160)) ([#160](/89jobrien/minibox/issues/160))
- **xtask:** Wire check-protocol-sites command and add to CI ([#170](/89jobrien/minibox/issues/170)) ([#170](/89jobrien/minibox/issues/170))
- **xtask:** Automate Last-updated stamp for FEATURE_MATRIX.mbx.md ([#135](/89jobrien/minibox/issues/135)) ([#135](/89jobrien/minibox/issues/135))
- **xtask:** Add collect-metrics command for project health snapshots ([#169](/89jobrien/minibox/issues/169)) ([#169](/89jobrien/minibox/issues/169))
- **xtask:** Add cargo xtask demo [--adapter <name>] command ([#172](/89jobrien/minibox/issues/172)) ([#172](/89jobrien/minibox/issues/172))
- **conformance:** Emit Markdown report to artifacts/conformance/ ([#77](/89jobrien/minibox/issues/77)) ([#77](/89jobrien/minibox/issues/77))
- **mbx:** Fold preflight checks — add mbx doctor, document canonical entry point ([#166](/89jobrien/minibox/issues/166)) ([#166](/89jobrien/minibox/issues/166))
- **xtask:** Add detect-changes command for CI change detection
- **xtask:** Add ci-watch subcommand
- **scripts:** Add ci-watch.nu wrapper for cargo xtask ci-watch
- **commands:** Add slash commands for all 17 scripts
- **commands:** Decouple commands from nu scripts
- **xtask:** Wire promote task into xtask dispatch
- **ci:** Auto-promote next → staging after ci-ok
- **ci:** Add optional MINIBOX_FAIL_FAST flag to nextest invocations
- **xtask:** Add agentlint to pre-commit gate
- **hooks:** Agentlint as Claude PostToolUse hook and pre-commit gate
- **fuzz:** Add libFuzzer targets for protocol codec
- **fuzz:** Add tier 2 layer extraction fuzz targets
- **fuzz:** Add tier 3 manifest and image-ref parsing fuzz targets
- **conformance:** Add 8 BackendCapability variants and ConformanceCapability structs ([#378](/89jobrien/minibox/issues/378), [#379](/89jobrien/minibox/issues/379))
- **minibox:** Add 5 mock adapters for conformance testing ([#380](/89jobrien/minibox/issues/380), [#381](/89jobrien/minibox/issues/381), [#382](/89jobrien/minibox/issues/382), [#383](/89jobrien/minibox/issues/383), [#384](/89jobrien/minibox/issues/384))
- **minibox-testsuite:** Add 11 conformance test modules for domain traits ([#385](/89jobrien/minibox/issues/385), [#386](/89jobrien/minibox/issues/386), [#387](/89jobrien/minibox/issues/387), [#388](/89jobrien/minibox/issues/388), [#389](/89jobrien/minibox/issues/389), [#390](/89jobrien/minibox/issues/390), [#391](/89jobrien/minibox/issues/391), [#392](/89jobrien/minibox/issues/392), [#393](/89jobrien/minibox/issues/393), [#394](/89jobrien/minibox/issues/394), [#395](/89jobrien/minibox/issues/395), [#396](/89jobrien/minibox/issues/396))
- **minibox-testsuite:** Add SpokeRegistry and CI conformance jobs ([#397](/89jobrien/minibox/issues/397), [#398](/89jobrien/minibox/issues/398), [#399](/89jobrien/minibox/issues/399), [#400](/89jobrien/minibox/issues/400), [#401](/89jobrien/minibox/issues/401))
- **agentbox:** Centralize config and add retry/backoff for LLM calls ([#413](/89jobrien/minibox/issues/413), [#410](/89jobrien/minibox/issues/410))
- **minibox-core:** Enforce aggregate image pull size limit ([#364](/89jobrien/minibox/issues/364))
- **agentbox:** Add LLM provider observability — latency, token counts ([#418](/89jobrien/minibox/issues/418))
- **xtask:** Aggregate all workflows in ci-watch
- **whatidid:** Add pricing drift detection for model_pricing.json fixes #417 ([#417](/89jobrien/minibox/issues/417))
- **whatidid:** Encrypt cached API responses on disk ([#419](/89jobrien/minibox/issues/419))
- **whatidid:** Add token cost monitoring and caps fixes #420 ([#420](/89jobrien/minibox/issues/420))
- **agentbox:** Add multi-provider synthesis strategy fixes #414 ([#414](/89jobrien/minibox/issues/414))
- **minibox-core:** Add min_priority gate, StepState From impl, and ExecutionContext env injection ([#283](/89jobrien/minibox/issues/283))
- **mbx:** Add pipeline run/list/show CLI commands ([#280](/89jobrien/minibox/issues/280)) ([#280](/89jobrien/minibox/issues/280))
- **minibox-testsuite:** Wire SpokeRegistry into run-conformance binary ([#375](/89jobrien/minibox/issues/375))
- **minibox:** Add manifest persistence test and fix pipeline variant exhaustiveness ([#326](/89jobrien/minibox/issues/326))
- **smolbox:** Introduce smolbox crate with smolvm/krun adapter re-exports
- **minibox:** Wire ExecutionPolicy into HandlerDependencies ([#327](/89jobrien/minibox/issues/327)) ([#327](/89jobrien/minibox/issues/327))
- **miniboxd:** Make smolvm default adapter on all platforms ([#307](/89jobrien/minibox/issues/307)) ([#307](/89jobrien/minibox/issues/307))
- **testing:** Add cargo-mutants security scan recipe and nightly job ([#346](/89jobrien/minibox/issues/346))
- **testing:** Add quickcheck property tests for 6 property families ([#347](/89jobrien/minibox/issues/347))
- **testing:** Add kani verification proofs for security functions ([#348](/89jobrien/minibox/issues/348))
- **minibox:** Add turmoil network simulation tests fixes #349 ([#349](/89jobrien/minibox/issues/349))
- **minibox:** Add shuttle concurrency tests for 4 race scenarios ([#350](/89jobrien/minibox/issues/350))
- **minibox-core:** Add ValidatedPath + InternalPath path newtypes
- **miniboxd:** Add DaemonConfig with TOML loading and env overrides
- **xtask:** Add cargo xtask agentlint --all for full-directory scanning
- **xtask:** Expand agentlint to cover all file types
- **cgroup:** Add --cgroup-parent flag for DinD cgroup delegation

### Miscellaneous

- Migrate macOS CI from self-hosted to GitHub runners
- **merge:** Add lint + unit test jobs on ubuntu-latest for all pushes
- Trigger workflow
- Retrigger merge workflow
- Retrigger merge workflow after stuck run
- **hooks:** Add project-level hook wrappers and track hooks dir
- Track .claude/ config in public repo
- Tighten gitignore Python/cache patterns fixes #318 ([#318](/89jobrien/minibox/issues/318))
- Make no-unwrap-in-prod gate blocking fixes #270 ([#270](/89jobrien/minibox/issues/270))
- Remove unused TempDir import and trim PreparedRun doc comment ([#322](/89jobrien/minibox/issues/322))
- Rename docs to .mbx.md, add CODE_STYLE, update test files and gitignore
- Upgrade actions/checkout from v4 to v5 across all workflows
- **integration:** Wave integration — minibox develop
- Audit and remove stale crate/binary references ([#156](/89jobrien/minibox/issues/156)) ([#156](/89jobrien/minibox/issues/156))
- Audit and remove stale crate/binary references ([#156](/89jobrien/minibox/issues/156)) ([#156](/89jobrien/minibox/issues/156))
- Fix stale path in rust-patterns.md, remove nonexistent bench binaries from USAGE.md
- **merge:** Absorb remaining chain-a cleanup from agent-a5966ba5
- **merge:** Make FEATURE_MATRIX.mbx.md single source of truth ([#131](/89jobrien/minibox/issues/131)) ([#131](/89jobrien/minibox/issues/131))
- **merge:** Fix feature-status contradictions in README.md and FEATURE_MATRIX.mbx.md ([#120](/89jobrien/minibox/issues/120)) ([#120](/89jobrien/minibox/issues/120))
- **merge:** Formalize LimitedStream contract spec ([#150](/89jobrien/minibox/issues/150)) ([#150](/89jobrien/minibox/issues/150))
- **merge:** Clarify platform support claims and add adapter/OS caveats ([#159](/89jobrien/minibox/issues/159)) ([#159](/89jobrien/minibox/issues/159))
- Remove redundant run-cgroup-tests scripts ([#171](/89jobrien/minibox/issues/171)) ([#171](/89jobrien/minibox/issues/171))
- **merge:** Remove redundant run-cgroup-tests script references ([#171](/89jobrien/minibox/issues/171)) ([#171](/89jobrien/minibox/issues/171))
- **merge:** Consolidate security regression suite with invariant labels ([#157](/89jobrien/minibox/issues/157)) ([#157](/89jobrien/minibox/issues/157))
- **merge:** Carry layer digest through parallel pull task failures ([#151](/89jobrien/minibox/issues/151)) ([#151](/89jobrien/minibox/issues/151))
- **merge:** Add code citations to FEATURE_MATRIX.mbx.md ([#132](/89jobrien/minibox/issues/132)) ([#132](/89jobrien/minibox/issues/132))
- **merge:** Publish platform capability matrix with cross-doc links ([#115](/89jobrien/minibox/issues/115)) ([#115](/89jobrien/minibox/issues/115))
- **merge:** Wire check-protocol-sites into CI and fix expected count ([#170](/89jobrien/minibox/issues/170)) ([#170](/89jobrien/minibox/issues/170))
- **merge:** Define parallel pull failure model spec ([#148](/89jobrien/minibox/issues/148)) ([#148](/89jobrien/minibox/issues/148))
- **merge:** Automate FEATURE_MATRIX Last-updated stamp via xtask ([#135](/89jobrien/minibox/issues/135)) ([#135](/89jobrien/minibox/issues/135))
- **merge:** Raise daemon handler error-path test coverage ([#158](/89jobrien/minibox/issues/158)) ([#158](/89jobrien/minibox/issues/158))
- **stability:** Enforce checklist gates 4-7 in GitHub Actions ([#133](/89jobrien/minibox/issues/133)) ([#133](/89jobrien/minibox/issues/133))
- **conformance:** Add cross-platform CI job for conformance suite ([#79](/89jobrien/minibox/issues/79)) ([#79](/89jobrien/minibox/issues/79))
- Remove unused gitflow config
- Restore gitflow config with develop = develop
- Add staging to all workflow branch lists (dual-trigger window)
- Add staging to remaining workflow branch lists
- Remove stable from all workflow branch triggers (Phase 4)
- Add detect-changes job to pr, conformance, and merge workflows
- **stability-gates:** Remove coverage-check job
- **merge:** Move build-test-archive to develop+next, drop from staging
- **merge:** Scope lint and unit tests to develop+next only
- **merge:** Gate build-test-archive on lint
- **xtask:** Link promote module into module tree
- **ci:** Commit actionlint config
- Add claude agents, skills, and cursor rules
- Remove fuzz seeds from repo and gitignore them
- **ci:** Slim macOS workflow to fmt-only, add ci-gate smolfile
- **handler:** Remove stale #[allow(dead_code)] from PreparedRun — fixes #365 ([#365](/89jobrien/minibox/issues/365))
- Track memory-bank, add agentbox LLM runners, smolfiles, mise config
- Remove duplicate whatidid 2 skill directory
- Update protocol-drift.lock after #364 registry changes ([#364](/89jobrien/minibox/issues/364))
- **conformance:** Add property, krun, and CLI conformance jobs ([#376](/89jobrien/minibox/issues/376))
- Update Justfile crate lists and fix test name
- Add TODO markers with GitHub issue refs from code review ([#428](/89jobrien/minibox/issues/428), [#436](/89jobrien/minibox/issues/436), [#428](/89jobrien/minibox/issues/428), [#429](/89jobrien/minibox/issues/429), [#430](/89jobrien/minibox/issues/430), [#431](/89jobrien/minibox/issues/431), [#432](/89jobrien/minibox/issues/432), [#433](/89jobrien/minibox/issues/433), [#434](/89jobrien/minibox/issues/434), [#435](/89jobrien/minibox/issues/435), [#436](/89jobrien/minibox/issues/436))
- Add test-in-vm, council xtask modules, skill references, and rustqual config
- Bump version to 0.30.0
- **promote:** Develop -> next
- **promote:** Develop -> next
- **promote:** Develop -> next
- **promote:** Develop -> next
- **promote:** Develop -> next
- **promote:** Develop -> next
- Update protocol-drift.lock after #364 registry changes ([#364](/89jobrien/minibox/issues/364))

### Other

- Update DEVELOPMENT.md with additional tools section
- Fix typo in README.md regarding software structure
- **vz:** Remove VZ adapter and all associated code ([#305](/89jobrien/minibox/issues/305))
- **vm:** Remove QEMU vm_image and vm_run xtask commands ([#306](/89jobrien/minibox/issues/306), [#306](/89jobrien/minibox/issues/306))
- Sync HANDOFF; add baseline and rustqual
- **minibox-core:** Merge feat/start-from-step
- Delete .smart-build directory
- Delete GODMODE.tasks.yaml
- Delete baseline.json
- Delete rustqual.toml
- Delete docs/notes directory
- Delete .ctx/HANDOFF.minibox.minibox.yaml
- Delete .ctx/HANDOFF.minibox.workspace.state.yaml

### Performance

- **xtask:** Skip cargo compilation in pre-commit when no Rust files staged
- **xtask:** Move release build + conformance from pre-commit to pre-push

### Refactor

- Move xtask crate to workspace root
- Move pre-commit bump logic into cargo xtask pre-commit
- **ci:** Use xtask gates in stability-gates.yml
- **ci:** Unify CI and local gates via xtask
- **minibox-macros:** Split macros into separate files ([#299](/89jobrien/minibox/issues/299))
- **xtask:** Split fix and validation gates ([#316](/89jobrien/minibox/issues/316))
- Wire StateRepository into DaemonState persistence fixes #315 ([#315](/89jobrien/minibox/issues/315))
- Split daemon_handler_tests by feature fixes #320 ([#320](/89jobrien/minibox/issues/320))
- Extract stream/transport traits for testable I/O ([#343](/89jobrien/minibox/issues/343)) ([#343](/89jobrien/minibox/issues/343))
- **minibox:** Remove nix waitpid from domain trait default ([#354](/89jobrien/minibox/issues/354)) ([#354](/89jobrien/minibox/issues/354))
- **testsuite:** Rename conformance crate
- **iosp:** Separate logic from I/O in two VIOLATION-flagged functions
- **mbx:** Deduplicate one-shot command execute bodies
- Address rustqual findings — named constants, dead code, RunOpts struct
- **whatidid:** Replace temp file IPC with in-memory pipes ([#415](/89jobrien/minibox/issues/415))
- **minibox:** Consolidate duplicate mock adapter suites ([#321](/89jobrien/minibox/issues/321))
- **minibox-core:** Replace nix with libc in preflight probe_root ([#354](/89jobrien/minibox/issues/354))
- **minibox:** Deduplicate test fixtures by re-exporting from minibox-core ([#355](/89jobrien/minibox/issues/355))
- **minibox:** Consolidate duplicate mock adapter suites ([#321](/89jobrien/minibox/issues/321))
- **minibox:** Migrate domain structs to InternalPath newtype
- Extract magic numbers to named constants across prod crates
- **minibox,minibox-core:** Replace .unwrap() with .expect() in mock and production code
- Remove dead code and cfg-gate test-only functions
- **minibox-core:** Extract long functions into focused helpers
- **minibox:** Extract long functions into focused helpers
- **minibox:** Extract LimaContext from 4x lima_exec duplicates, extract freeze_path_for from pause/resume
- **miniboxd:** Extract named constants for magic string defaults
- **minibox:** Extract RunParams struct from handle_run parameter list
- **security:** Move policy gate before resource creation, fix smolvm output/exit propagation

### Testing

- **handler:** Add error-path tests for >=80% handler coverage
- **crux-plugin:** Harden integration tests and fix code review findings ([#336](/89jobrien/minibox/issues/336), [#340](/89jobrien/minibox/issues/340))
- Add exhaustive small-domain tests for security functions ([#342](/89jobrien/minibox/issues/342)) ([#342](/89jobrien/minibox/issues/342))
- Add barrier-based race tests for daemon shared state ([#344](/89jobrien/minibox/issues/344)) ([#344](/89jobrien/minibox/issues/344))
- Add roundtrip property tests for serialized domain types ([#345](/89jobrien/minibox/issues/345)) ([#345](/89jobrien/minibox/issues/345))
- **xtask:** Add borrow fixture verification
- **security:** Add consolidated security regression suite with invariant labels ([#157](/89jobrien/minibox/issues/157)) ([#157](/89jobrien/minibox/issues/157))
- **daemon:** Raise handler error-path coverage ([#158](/89jobrien/minibox/issues/158)) ([#158](/89jobrien/minibox/issues/158))
- **minibox:** Add lifecycle error-path coverage for pause/resume/remove ([#116](/89jobrien/minibox/issues/116)) ([#116](/89jobrien/minibox/issues/116))
- **minibox-core:** Add LimitedStream edge-case tests from spec ([#152](/89jobrien/minibox/issues/152)) ([#152](/89jobrien/minibox/issues/152))
- **core:** Expand parallel layer pull test coverage per spec ([#152](/89jobrien/minibox/issues/152)) ([#152](/89jobrien/minibox/issues/152), [#150](/89jobrien/minibox/issues/150), [#148](/89jobrien/minibox/issues/148))
- **conformance:** Add policy rejection conformance tests ([#144](/89jobrien/minibox/issues/144)) ([#144](/89jobrien/minibox/issues/144))
- **conformance:** Add pause/resume handler conformance tests ([#142](/89jobrien/minibox/issues/142)) ([#142](/89jobrien/minibox/issues/142))
- **conformance:** Add handle_list conformance tests ([#143](/89jobrien/minibox/issues/143)) ([#143](/89jobrien/minibox/issues/143))
- **conformance:** Add ContainerId validation edge case conformance tests ([#145](/89jobrien/minibox/issues/145)) ([#145](/89jobrien/minibox/issues/145))
- **conformance:** Add handle_logs conformance tests ([#146](/89jobrien/minibox/issues/146)) ([#146](/89jobrien/minibox/issues/146))
- **daemon:** Raise handler.rs function coverage gate to 61% ([#129](/89jobrien/minibox/issues/129)) ([#129](/89jobrien/minibox/issues/129), [#129](/89jobrien/minibox/issues/129))
- **minibox:** Add benchmarks, prop tests, and coverage command
- **miniboxd:** Add CLI e2e test suite
- **core:** Exhaustive small-domain tests for path validation — fixes #369 ([#369](/89jobrien/minibox/issues/369))
- **core:** Roundtrip property tests for protocol and domain types -- fixes #372 ([#372](/89jobrien/minibox/issues/372))
- **whatidid:** Add unit tests for harvest and analyze helpers ([#412](/89jobrien/minibox/issues/412))
- **core:** Exhaustive table-driven is_authorized test fixes #369 ([#369](/89jobrien/minibox/issues/369))
- **agentbox:** Add unit tests for LLM runners fixes #411 ([#411](/89jobrien/minibox/issues/411))
- **security:** Mutation audit tests for security-critical guards fixes #368 ([#368](/89jobrien/minibox/issues/368))
- **core:** Proptest roundtrip tests for protocol and config types ([#372](/89jobrien/minibox/issues/372), [#372](/89jobrien/minibox/issues/372))
- **miniboxd:** Stream trait boundary tests with mock I/O fixes #370 ([#370](/89jobrien/minibox/issues/370))
- **minibox:** Barrier-based race tests for DaemonState concurrent access ([#371](/89jobrien/minibox/issues/371))
- **minibox-core:** Add slashcrux unit tests for priority gate, StepState conversion, env injection ([#283](/89jobrien/minibox/issues/283))
- **security:** Add mutation audit tests for security guards fixes #368 ([#368](/89jobrien/minibox/issues/368))
- **minibox:** Add stream trait boundary tests with mock transport fixes #370 ([#370](/89jobrien/minibox/issues/370))
- **miniboxd:** Add barrier-based race tests for DaemonState concurrent access ([#371](/89jobrien/minibox/issues/371))
- **core:** Add ImageRef parse/display roundtrip proptest fixes #372 ([#372](/89jobrien/minibox/issues/372))

## 0.24.0 - 2026-05-07

### Bug Fixes

- Eliminate fork() UB in pty exec; fix absolute cruxx-plugin path dep
- **exec:** Address review findings in exec adapter
- **crux-plugin:** Replace local path dep with pinned git rev
- **image:** Propagate layer digest in task failures; document LimitedStream contract fixes #151 #150 ([#151](/89jobrien/minibox/issues/151), [#150](/89jobrien/minibox/issues/150))
- **exec:** Clone exec_id before async move; remove unused import
- **xtask:** Re-stage fmt/clippy changes in pre-commit gate
- **crux-plugin:** Review fixes — path validation, unwrap, test coverage
- **server:** Add ImageList to is_terminal_response and exhaustiveness guard
- Replace panic!(IPv6 not supported) with bail! in bridge.rs fixes #290 ([#290](/89jobrien/minibox/issues/290))
- Replace map_or with is_ok_and in run_conformance.rs for clippy compliance
- Resolve push_auth_from_credentials scope error in push.rs fixes #298 ([#298](/89jobrien/minibox/issues/298))
- **exec:** Add regression guard for fork-in-Tokio POSIX UB fixes #292 ([#292](/89jobrien/minibox/issues/292))
- **krun:** Pass image_ref to smolvm --image instead of rootfs path fixes #296 ([#296](/89jobrien/minibox/issues/296))
- Harden exec validation and socket auth
- **e2e:** Bind metrics server to :0 in protocol_e2e_tests fixture

### Documentation

- **xtask:** Sync README with current command inventory
- Update handoff (session 39)
- Update handoff (session 41)
- Reconcile architecture docs with 9-crate workspace fixes #155 #156 ([#155](/89jobrien/minibox/issues/155), [#156](/89jobrien/minibox/issues/156))
- Clarify platform support matrix and tier labels fixes #159 ([#159](/89jobrien/minibox/issues/159))
- Document canonical developer workflow fixes #163 ([#163](/89jobrien/minibox/issues/163))
- **readme:** Update version, test count, new commands, adapter UX
- Clarify STABILITY_CHECKLIST mandatory gates vs advisory items fixes #136 ([#136](/89jobrien/minibox/issues/136))
- Clarify mandatory gates vs advisory in STABILITY_CHECKLIST.md fixes #281 ([#281](/89jobrien/minibox/issues/281))
- **claude:** Update push/commit adapter wiring notes after #288 ([#288](/89jobrien/minibox/issues/288))
- Full doc sweep — reflect GKE pusher wiring, smolvm/krun ordering, 10-crate count
- Audit and correct ARCHITECTURE, ROADMAP, TEST_INFRASTRUCTURE, DOCS_AUDIT ([#4](/89jobrien/minibox/issues/4))
- Rewrite README for public repo

### Features

- **adapter:** Smolvm default with krun fallback; document crux integration state
- **update:** Implement Wave 3 restart in handle_update
- Scaffold minibox-crux-plugin binary (Task 1 of crux portability plan)
- **pipeline:** Implement handle_pipeline + wire RunPipeline dispatch
- **trace:** Implement FileTraceStore and wire into DaemonState + handle_pipeline
- **mbx:** Add diagnose subcommand fixes #167 ([#167](/89jobrien/minibox/issues/167))
- **xtask:** Extend doctor with preflight.nu checks; add check-protocol-sites subcommand fixes #166 #170 ([#166](/89jobrien/minibox/issues/166), [#170](/89jobrien/minibox/issues/170), [#170](/89jobrien/minibox/issues/170))
- **xtask:** Extend doctor with preflight.nu checks; add check-protocol-sites subcommand fixes #166 #170 ([#166](/89jobrien/minibox/issues/166), [#170](/89jobrien/minibox/issues/170), [#170](/89jobrien/minibox/issues/170))
- **miniboxd:** Centralize adapter registry and improve selection UX fixes #161 #168 ([#161](/89jobrien/minibox/issues/161), [#168](/89jobrien/minibox/issues/168))
- **conformance:** Add minibox-conformance harness crate
- **crux-plugin:** Wire mounts field in container::run handler
- **crux-plugin:** Add pause/resume handlers
- **crux-plugin:** Add image::ls and image::rm handlers
- **restart:** Add RunCreationParams to ContainerRecord, populate in handle_run
- **push:** Wire RegistryCredentials::Token as Bearer auth in OciPushAdapter fixes #291 ([#291](/89jobrien/minibox/issues/291))
- **gke:** Wire OCI image pusher into GKE adapter suite fixes #288 ([#288](/89jobrien/minibox/issues/288))
- **miniboxd:** Wire ghcr.io, event broker, and metrics into krun/smolvm; native preflight warning fixes #300 #301 #302 #303 #304 ([#300](/89jobrien/minibox/issues/300), [#301](/89jobrien/minibox/issues/301), [#302](/89jobrien/minibox/issues/302), [#303](/89jobrien/minibox/issues/303), [#304](/89jobrien/minibox/issues/304))
- **scripts:** Add smolvm hello-world agent demo

### Miscellaneous

- Default adapter to smolvm, update handoff docs
- Bump handoff date, add concurrency cancel to merge.yml
- Add wave-integration skill and expose .claude/skills/ in gitignore
- Commit crux-plugin scaffold + fmt cleanup from session 40
- Add reviewdog for PR inline lint comments
- Remove tracked artifacts and add gitignore/xtask cleanliness gate fixes #154 ([#154](/89jobrien/minibox/issues/154))
- Commit in-progress doc and exec.rs formatting changes
- Apply cargo fmt reordering
- Remove redundant run-cgroup-tests scripts fixes #171 ([#171](/89jobrien/minibox/issues/171))
- Bump workspace version to 0.24.0
- Prune superpowers docs and add build config
- Add permissions block to merge.yml fixes #287 ([#287](/89jobrien/minibox/issues/287))
- Remove unused _label stub field in registry_router tests fixes #282 ([#282](/89jobrien/minibox/issues/282))
- Audit and clean allow(dead_code) in xtask/src/vm_image.rs fixes #276 ([#276](/89jobrien/minibox/issues/276))
- **justfile:** Fix stale crate names in lint/build/nextest/coverage/ci/trace recipes fixes #271 ([#271](/89jobrien/minibox/issues/271))
- **miniboxd:** Gate linux-only daemon re-exports behind cfg(unix) fixes #289 ([#289](/89jobrien/minibox/issues/289))
- Replace hardcoded Gitea URL with secret

### Other

- Add GitHub Actions workflow for issue summarization
- Delete .github/workflows/bench-regression.yml
- Remove badges from README.md
- Remove CI badge from README
- Revise README for macOS support and experimental section

### Refactor

- **ci:** Split ci.yml into pr.yml and merge.yml
- **xtask:** Auto-discover conformance tests and clean up gates
- **macbox:** Extract socket bind/chmod/signal boilerplate into helper fixes #294 ([#294](/89jobrien/minibox/issues/294))

### Styling

- Apply rustfmt to diagnose.rs
- Rustfmt gates.rs cmd! chain formatting

### Testing

- Add conformance tests for macbox, mbx, minibox-macros, winbox
- Wave-b marker
- **minibox-crux-plugin:** Add integration test suite (10 tests)
- **security:** Add regression suite for tar/path/socket/init invariants fixes #157 ([#157](/89jobrien/minibox/issues/157))
- **daemon:** Raise handler error-path coverage fixes #158 ([#158](/89jobrien/minibox/issues/158))
- **daemon:** Raise handler error-path coverage fixes #158 ([#158](/89jobrien/minibox/issues/158))
- Tier e2e tests, expand test-unit to full workspace suite
- **crux-plugin:** Integration tests for pause/resume/image-ls/image-rm
- **conformance:** Handle_list conformance tests fixes #143 ([#143](/89jobrien/minibox/issues/143))

## 0.23.0 - 2026-04-30

### Bug Fixes

- **ci:** Add xtask cargo alias for self-hosted runner
- **sandbox:** Harden mbx sandbox per code review
- **bridge:** Add missing Debug derive on IpAllocator
- **ci:** Cargo fmt + machete ignore for tracing-subscriber
- **test_run:** Rewrite macro for edition 2024 hygiene — use TestRunDefaults + struct-update
- **mbx:** Resolve -t short flag conflict between tag and tty
- **miniboxd:** Update integration tests for ISP HandlerDependencies layout
- Update Linux-only tests for RootfsSetup trait + probe rename
- Correct HostCapabilities field names in native adapter isolation tests
- Inject fake executor into ColimaLimiter in adapter suite tests
- Add missing MockLimiter and MockNetwork imports in adapter suite tests
- **gke:** Pipe stdout in ProotRuntime for ephemeral output capture
- **handler:** Route platform override through registry router, not hardcoded DockerHub
- **minibox-core:** Validate and normalize TargetPlatform::parse input
- **gke:** Merge stderr into stdout pipe and reap child process in ProotRuntime
- **handler:** Reconcile run --platform merge with Box<dyn ImageRegistry> routing
- Apply sentinel suggestion-level fixes

### Documentation

- Mark crate-consolidation plan as done
- Add status frontmatter to 2026-04-26 plans
- Update handoff (session 32)
- Update handoff (session 33)
- Update handoff (session 34)
- Consolidate docs, archive stale plans, fix references
- Update handoff (session 35)
- Update handoff (session 36)
- Update handoff (session 37)
- **CLAUDE:** Add update/upgrade CLI docs, refresh test count and coverage notes
- Update handoff (session 38)
- **xtask:** Sync README with current command inventory

### Features

- **cli:** Add mbx sandbox for AI code execution
- **xtask:** Add bench subcommand, polish sandbox tracing
- **xtask:** Add lint-docs gate for frontmatter validation
- **snapshot:** Add snapshot save/restore/list protocol + CLI + rm --all
- Docker compat flags, wait_for_exit trait, minibox-memory crate, GKE Dockerfile
- **minibox-core:** Add TargetPlatform for multi-platform image pulls
- **minibox:** Use find_platform in GHCR adapter
- **miniboxd:** Thread platform from request to registry client
- **mbx:** Add --platform flag for multi-platform pulls
- **handler:** Wire run --platform to use platform-aware registry resolution
- **protocol:** Add Update request and UpdateProgress response
- **mbx:** Add upgrade subcommand for self-update
- **mbx:** Add update subcommand for image refresh
- **handler:** Implement handle_update for image refresh
- **ci:** Add cross-platform protocol e2e tests and integration CI job
- Add Container typestate and benchmark dashboard

### Miscellaneous

- Add macOS self-hosted runner, remove coverage-check, add Dockerfile test stage
- Fix all-features objc2 error, add CARGO_INCREMENTAL=0, split test-archive job
- Restore build-test-archive, test-archive, and test-all-features jobs
- Bump workspace version to 0.22.0
- Bump workspace version to 0.23.0
- Default adapter to smolvm, update handoff docs

### Other

- Comment out phased deployment workflow
- Comment out test jobs in CI workflow
- Delete .github/workflows/bench-regression.yml

### Refactor

- **miniboxd:** Unify cross-platform daemon entry point
- Update test suites and adapters for unified daemon architecture
- Move minibox-memory to minibox-plugins workspace
- **ci:** Split ci.yml into pr.yml and merge.yml
- **xtask:** Auto-discover conformance tests and clean up gates

### Styling

- Fix rustfmt in protocol_e2e_tests.rs

### Testing

- **handler:** Add platform-aware pull handler tests
- Add conformance tests for macbox, mbx, minibox-macros, winbox

## 0.22.0 - 2026-04-26

### Bug Fixes

- **minibox:** Gate KillProcessChecker behind cfg(unix) for macOS compat
- **minibox:** Resolve test compile errors and stale imports post-consolidation
- **minibox:** Resolve all clippy warnings across test and core crates
- **krun:** Wire stdout fd through spawn_process for ephemeral streaming
- Use published slashcrux v0.1 from crates.io instead of path dependency
- **mbx:** Restore terminal raw mode on exec error paths, fix dead code and bench literal
- **xtask:** Add missing Command import, remove unused Write import, update rustls-webpki (RUSTSEC-2026-0098)

### Documentation

- Update README, CRATE_TIERS, ROADMAP for post-consolidation layout
- Add implementation plans for dogfood items 1-3
- Rewrite consolidation plan to template format, apply post-merge fmt fixes
- Clarify platform support matrix, downgrade over-broad claims ([#159](/89jobrien/minibox/issues/159)) ([#159](/89jobrien/minibox/issues/159))
- Document canonical developer workflow ([#162](/89jobrien/minibox/issues/162)) ([#162](/89jobrien/minibox/issues/162))
- Tighten README for developer trust ([#163](/89jobrien/minibox/issues/163)) ([#163](/89jobrien/minibox/issues/163), [#159](/89jobrien/minibox/issues/159))
- Reconcile CLAUDE.md and README with 8-crate architecture ([#155](/89jobrien/minibox/issues/155)) ([#155](/89jobrien/minibox/issues/155))
- Update handoff — session 31 (consolidation Phases 3-5, dogfood plans, council todos)
- Update handoff — session 32 (crate consolidation Phase 6 + adapter registry validation)
- Update development docs, crate tiers, prerelease changelog, and dagu integration
- Resolve P0/P1 triage — feature matrix, state model, stability checklist, test count fixes ([#120](/89jobrien/minibox/issues/120), [#114](/89jobrien/minibox/issues/114), [#115](/89jobrien/minibox/issues/115), [#117](/89jobrien/minibox/issues/117), [#127](/89jobrien/minibox/issues/127), [#155](/89jobrien/minibox/issues/155), [#156](/89jobrien/minibox/issues/156), [#159](/89jobrien/minibox/issues/159))
- Clarify exec is native adapter only in README

### Features

- **miniboxd:** Extract DEFAULT_ADAPTER_SUITE const, update smolvm docs (#153 Phase 5) ([#153](/89jobrien/minibox/issues/153))
- **minibox:** State reconciliation on daemon restart ([#160](/89jobrien/minibox/issues/160)) ([#160](/89jobrien/minibox/issues/160))
- **miniboxd:** Centralize adapter registration and validate selection UX ([#161](/89jobrien/minibox/issues/161)) ([#161](/89jobrien/minibox/issues/161))
- **minibox:** Integrate slashcrux types, krun default adapter, and adapter registry hardening
- **xtask:** Wire check-protocol-sites and run-cgroup-tests subcommands (#170, #171) ([#170](/89jobrien/minibox/issues/170), [#171](/89jobrien/minibox/issues/171))

### Miscellaneous

- Untrack build/test/generated artifacts ([#154](/89jobrien/minibox/issues/154)) ([#154](/89jobrien/minibox/issues/154))
- Audit and remove stale crate/binary references ([#156](/89jobrien/minibox/issues/156)) ([#156](/89jobrien/minibox/issues/156))
- Fix bench slashcrux fields, trim STATE_MODEL heading, add smolvm demo script

### Refactor

- Absorb minibox-testers into minibox test-utils feature (#153 Phase 4) ([#153](/89jobrien/minibox/issues/153))

### Styling

- **minibox:** Reformat closure indentation in security_regression test

### Testing

- **minibox:** Add security regression suite for container-init invariants ([#157](/89jobrien/minibox/issues/157)) ([#157](/89jobrien/minibox/issues/157))
- **minibox:** Raise handler error-path coverage ([#158](/89jobrien/minibox/issues/158)) ([#158](/89jobrien/minibox/issues/158))
- Add conformance test suite files
- Add 13 handler error-path tests (#158, #129, #116) ([#158](/89jobrien/minibox/issues/158), [#129](/89jobrien/minibox/issues/129), [#116](/89jobrien/minibox/issues/116))

## 0.21.0 - 2026-04-26

### Bug Fixes

- **daemonbox:** Update stale minibox:: refs to linuxbox::/minibox_core::
- **linuxbox:** Add missing pty field to ContainerConfig construction sites
- Align miniboxd adapter suites with ISP HandlerDependencies, remove dead run_pipe_exec
- Gate macbox peer creds behind cfg(target_os) for cross-platform compile
- PeerCreds.pid is i32, not u32 — fix type mismatch on Linux CI
- Rewrite protocol-drift + stability-gates workflows, remove dup cfg attr
- Stability gates — remove unnecessary cast, exclude test infra from unwrap scan
- Make no-unwrap gate advisory, add cfg(test) heuristic filter
- Remove unused nginx_ref function in conformance_registry test
- Split --lib/--doc test runs, fix self-hosted PATH for cargo xtask
- Exclude macbox from --all-features on Linux, fallback unit test runner
- Use cargo nextest consistently for unit + all-features test jobs
- Bridge IP allocator test (/30 -> /29), install nextest on self-hosted runner
- **xtask:** Replace stale -p minibox with -p linuxbox, add missing crates to clippy gate
- **linuxbox:** Replace panic on IPv6 with anyhow::bail in IpAllocator
- **daemonbox:** Use minibox_core::ImageRef; add logs/list/policy conformance tests
- **xtask:** Validate real capability in preflight check ([#95](/89jobrien/minibox/issues/95)) ([#95](/89jobrien/minibox/issues/95))

### Documentation

- Close minibox-78 (already done), prune 3 duplicate VZ items
- Add specs for winbox WSL2 proxy and minibox-agent re-land
- **winbox:** Add AF_HYPERV/vsock Phase 2 upgrade path to spec
- **krun:** Update krun adapter conformance spec
- Add crate consolidation plan (13 -> 8 crates, #153) ([#153](/89jobrien/minibox/issues/153))
- Add Phase 5 (configurable default adapter + smolvm cross-platform) to consolidation plan ([#153](/89jobrien/minibox/issues/153)) ([#153](/89jobrien/minibox/issues/153))
- Update handoff — session 29 (crate consolidation plan, publish readiness)
- Fix CLAUDE.md contradictions, remove minibox-llm refs ([#120](/89jobrien/minibox/issues/120)) ([#120](/89jobrien/minibox/issues/120))
- Update handoff — session 30 (consolidation Phases 0-2)

### Features

- **minibox-llm:** New crate — multi-turn infer() API, Ollama provider, fallback chain ([#138](/89jobrien/minibox/issues/138)) ([#138](/89jobrien/minibox/issues/138))

### Miscellaneous

- Bump 0.20.0 → 0.21.0, add CI all-features job, wire crates.io publish in release
- Rename stale minibox:: refs to linuxbox:: across tests, examples, docs
- Use prebuilt cargo-nextest on self-hosted runner
- Clean up stale handoff files, update xtask and docs
- Bump handoff dates to 2026-04-26
- Drop minibox-llm, add publish = false guards (#153 Phase 0) ([#153](/89jobrien/minibox/issues/153))

### Other

- Update

### Refactor

- Absorb minibox-oci + minibox-client into minibox-core (#153 Phase 1+2) ([#153](/89jobrien/minibox/issues/153))
- Consolidate daemonbox + linuxbox into unified minibox crate (#153 Phase 3) ([#153](/89jobrien/minibox/issues/153))

### Styling

- Cargo fmt miniboxd/main.rs (CI fmt version diff)
- Cargo fmt --all (align with CI rustfmt version)

### Testing

- Add conformance tests for all crate boundaries ([#148](/89jobrien/minibox/issues/148)) ([#148](/89jobrien/minibox/issues/148))
- **minibox-core:** Add ContainerId validation edge-case tests ([#145](/89jobrien/minibox/issues/145)) ([#145](/89jobrien/minibox/issues/145))
- **linuxbox:** Add bridge networking unit tests ([#134](/89jobrien/minibox/issues/134)) ([#134](/89jobrien/minibox/issues/134))

## 0.20.0 - 2026-04-24

### Bug Fixes

- Validate PID 0 and detect block device dynamically for io.max
- Correct macro imports and path resolution for minibox-macros
- Skip root directory tar entries (. and ./) to avoid false path escape error
- Safe digest slicing, descriptive timer names, scoped span guard
- Make mount namespace private before pivot_root
- Collect FDs before closing to avoid mid-iteration close in close_extra_fds
- Correctly rewrite absolute symlinks as relative to their own directory
- **daemonbox:** Await pipe drain before ContainerStopped; simplify run_inner_capture
- **cli:** Propagate base64 decode error; exit 1 on unexpected response
- **daemonbox:** Await pipe drain before ContainerStopped; simplify run_inner_capture
- **cli:** Propagate base64 decode error; exit 1 on unexpected response
- **gke:** Allow dead_code on macOS-unreachable GKE adapter items
- **container:** Set capture_output and pre_exec_hooks in ContainerConfig; handle SpawnResult
- **daemonbox:** Scope FromRawFd import inside linux closure
- **ci:** Resolve cargo-deny failures
- **ci-agent:** Stderr warning + DiagnosisUnavailable test coverage
- **ci-agent:** Correct inverted state logic in commit status
- **security:** Harden ci:set-secret JSON body + Gemini API key handling
- **bench:** Restore latest.json sync after JSONL append
- **deps:** Remove unused serde from minibox-cli; suppress winbox stub deps in machete
- **bench:** Store nanosecond samples in durations_nanos, not durations_micros
- **bench:** Capture JSON path from bench stdout, eliminating O(n) dir scan
- **bench:** Make bench-vps --commit/--push opt-in, default off
- **security:** Replace sshpass -p with -f tmpfile to prevent credential leak in ps
- Resolve pre-existing clippy warnings and macOS test path now surfaced by expanded lint scope
- **security:** Pass sudo password via stdin, not command line; add executed plan docs
- **minibox-llm:** Return SchemaParseError on empty structured output, add per-provider skip warns
- **standup:** Fix file-count bug and add time-block format
- **standup:** Switch timeline to chronological 1-hour calendar blocks
- **tooling:** Address council-flagged regressions in standup/commit-msg/ci scripts
- **xtask:** Make ai-review non-fatal in prepush gate
- **minibox-secrets:** Address council P1/P2/P3 findings
- **colima:** Detect VM block device for io.max instead of hardcoding 8:0
- **colima:** Warn on missing block device, gate streaming on capture_output
- **colima:** Ignore EBUSY on cgroup subtree_control; use argv for layer extraction
- Improve Dockerfile reproducibility and documentation
- **test:** Resolve hanging test_run_server_rejects_non_root
- **linuxbox:** Add sha2 to dev-deps for image_digest_properties test
- Add ghcr_registry field to all HandlerDependencies initializers
- Update remaining call sites for pull_image &ImageRef signature
- **handler:** Case-insensitive ghcr.io routing in select_registry
- **ghcr:** Harden GHCR adapter — cache keys, streaming, auth, allowlist, dir perms
- **ci:** Resolve Linux compile errors and cargo-machete failures
- **linuxbox:** Declare local error module so crate::error resolves correctly
- **linuxbox:** Fix remaining minibox_core::error imports in container modules
- **e2e:** Fix import paths broken by linuxbox error module refactor
- Remove unused import in miniboxd
- Set BROWSER=firefox when launching samply profile viewer
- Timestamp flamegraph output files to prevent overwrites
- Restore minibox run e2e streaming and re-enable CI job
- Add actions: read permission to phased-deployment workflow
- **server:** Mark all response variants as terminal except ContainerOutput
- **mbxctl:** Resolve 10 open issues — stream wiring, security, cleanup ([#28](/89jobrien/minibox/issues/28), [#29](/89jobrien/minibox/issues/29), [#33](/89jobrien/minibox/issues/33), [#32](/89jobrien/minibox/issues/32), [#38](/89jobrien/minibox/issues/38), [#37](/89jobrien/minibox/issues/37), [#39](/89jobrien/minibox/issues/39), [#34](/89jobrien/minibox/issues/34), [#25](/89jobrien/minibox/issues/25), [#26](/89jobrien/minibox/issues/26), [#27](/89jobrien/minibox/issues/27), [#30](/89jobrien/minibox/issues/30))
- **mise:** Add || true to grep build pipelines to prevent pipefail on cache hits
- MacOS trace recipe, streaming client socket path, and musl cross-compile
- **server:** Make ContainerCreated non-terminal in is_terminal_response
- **security:** Close path traversal gaps in apply_one_bind_mount
- **security:** Replace full capability grant with curated privileged whitelist
- **trace:** Run miniboxd under sudo in trace-lima.sh
- Add missing env field to DaemonRequest::Run test initializers
- **lint:** Remove identity_op in capability bitmask constant
- **trace:** Target correct arch for Colima VM on Apple Silicon
- **ci:** Filter phased-deployment CI check by commit SHA
- Streaming debug tracing and flamegraph path resolution
- **macbox/vz:** Restore VzProxy module lost in vz skeleton rewrite
- **macbox/vz:** Treat ContainerCreated as terminal for non-ephemeral runs in VzProxy
- **bench:** Wait for container pid before returning from fixture
- **stop:** Signal process group to bypass PID-1-ignores-SIGTERM
- **stop:** Reduce SIGTERM grace period from 10s to 2s
- **scripts:** Fix Nu 0.106+ deprecations and runtime errors in dashboard/collect-metrics
- **bench:** Strip zero-iteration suites from committed baselines ([#49](/89jobrien/minibox/issues/49))
- **bench:** Redact raw hostnames in bench_sync before committing ([#50](/89jobrien/minibox/issues/50))
- **daemonbox:** Gate metrics_server_test behind metrics feature
- **daemonbox:** Add missing metrics field to inline HandlerDependencies in tests
- **bench:** Stream minibox-bench stdout instead of buffering entire output ([#14](/89jobrien/minibox/issues/14))
- **bench,ci:** #2 fallback JSON scan, #5 schema durations_nanos, #6 local hostname redact, #11 git silent failure, #3 nightly geiger actionable ([#2](/89jobrien/minibox/issues/2), [#5](/89jobrien/minibox/issues/5), [#6](/89jobrien/minibox/issues/6), [#11](/89jobrien/minibox/issues/11), [#3](/89jobrien/minibox/issues/3), [#5](/89jobrien/minibox/issues/5), [#11](/89jobrien/minibox/issues/11), [#2](/89jobrien/minibox/issues/2), [#6](/89jobrien/minibox/issues/6), [#3](/89jobrien/minibox/issues/3), [#2](/89jobrien/minibox/issues/2), [#3](/89jobrien/minibox/issues/3), [#5](/89jobrien/minibox/issues/5), [#6](/89jobrien/minibox/issues/6), [#11](/89jobrien/minibox/issues/11))
- **ci:** Remove || true from geiger step in ci.yml ([#4](/89jobrien/minibox/issues/4))
- **vz:** Update smoke test to use two-phase GCD boot API; fix name field in adapter
- **vz-isolation:** Boot VM once via OnceLock; add eprintln progress output
- **vz-isolation:** Fix nested runtime panic in shared_vm()
- **vz-isolation:** Run tests serially with --nocapture --show-output
- **vsock:** Dispatch connectToPort:completionHandler: on GCD main queue
- **vz-isolation:** Custom harness with dispatch_main() + codesign entitlement
- **server:** Add ImageLoaded to is_terminal_response and test fixture
- **daemonbox:** Structured tracing + clarify NoopImageLoader placement
- **mbx:** Re-export require_capability macro for cross-compile targets
- **integration_tests:** Update handle_run call sites for new signature + add image_loader/ghcr_registry
- **colima:** Drop to SUDO_USER before invoking limactl when running as root
- **xtask:** Add -- separator before run-tests.sh entrypoint
- **colima:** Strip library/ prefix in has_image for nerdctl compatibility
- **macbox:** Use colima ssh instead of limactl shell for executor/spawner
- **scripts:** Use ps directly instead of complete for miniboxd detection
- **xtask:** Load image via colima ssh nerdctl instead of minibox load
- **colima,xtask:** Use docker load/inspect for Docker runtime, nerdctl as fallback
- **colima:** Use docker images --filter for has_image check
- **scripts:** Use script-relative path in run-cgroup-tests.sh
- **tests:** Add overlay_upper and source_image_ref to ContainerRecord test fixtures
- **dashbox:** Extend tab key binding to include tab 8 (Metrics)
- **test:** Route cgroup tests through run-cgroup-tests.sh for proper delegation
- **cgroups:** Rename path() to cgroup_path() per spec
- **state:** Update_container_state takes ContainerState enum, handles Paused transitions
- **state:** Normalize Paused to title case, reset paused containers on restart
- **dashbox:** Address six sentinel code quality issues
- **daemonbox:** Add missing image_gc and image_store fields to test HandlerDependencies
- **bench:** Increase background container ready timeout 5s → 30s for Colima latency
- **dashbox:** Sentinel code quality fixes
- **daemonbox:** Log warn on dropped channel sends in handle_run
- **daemonbox:** Replace silent channel-send discards with logged send_error
- **dashbox:** Resolve sentinel minibox-8 blockers and suggestions
- **dashbox:** Action feedback, stderr in failure msg, serde tests (minibox-12)
- **dashbox:** Remove dead is_empty method and unused mut from palette handle_key
- **exec:** Closes #57 #58 #59 — stdin relay fd exhaustion, registry leak, SIGWINCH reliability ([#57](/89jobrien/minibox/issues/57), [#58](/89jobrien/minibox/issues/58), [#59](/89jobrien/minibox/issues/59), [#57](/89jobrien/minibox/issues/57), [#58](/89jobrien/minibox/issues/58), [#59](/89jobrien/minibox/issues/59))
- Add tty field to DaemonRequest::Run bench fixtures
- Replace adapt! with as_any! for BridgeNetwork and remove unused AsAny imports
- Remove duplicate IpAddr import and unused adapt import in bridge.rs
- Wire missing HandlerDependencies fields in miniboxd adapter construction
- Resolve clippy warnings in bridge.rs and builder.rs (Linux CI)
- **ci:** Run unit tests on all branches, not just next/stable
- **clippy:** Allow too_many_arguments on build_native_handler_dependencies
- **ci:** Add mise shims to PATH before rust-cache on self-hosted runner
- **mbx:** Fix async fn coercion in cgroups test, remove duplicate import in exec.rs
- **ci:** Remove rust-cache from self-hosted jobs — runner uses shared CARGO_TARGET_DIR
- **ci:** Add cargo build --locked gate and restrict e2e to next/stable
- Reduce obfsck hook false positives
- Make preflight xtask check workspace-aware
- **ci:** Add cargo build --locked gate to verify Cargo.lock consistency ([#55](/89jobrien/minibox/issues/55)) ([#55](/89jobrien/minibox/issues/55))
- **xtask:** Use cargo zigbuild for aarch64-musl cross-compilation
- **xtask:** Mount /proc before reading cmdline in VM init
- **domain:** Add Paused variant to canonical ContainerState enum ([#104](/89jobrien/minibox/issues/104), [#104](/89jobrien/minibox/issues/104))
- **daemonbox:** Unify ContainerState — re-export minibox_core type, remove local duplicate ([#104](/89jobrien/minibox/issues/104)) ([#104](/89jobrien/minibox/issues/104))
- **exec:** Replace libc::fork with nsenter+Command for pipe exec — eliminates POSIX UB in multi-threaded runtime ([#60](/89jobrien/minibox/issues/60)) ([#60](/89jobrien/minibox/issues/60))
- **ci:** Repair workflow validation and env-sensitive tests
- **ci:** Pin rust toolchain and update daemonbox tests
- **ci:** Declare pinned rust components and isolate llm env test
- **macbox:** Update HandlerDependencies to use decomposed sub-structs
- **daemonbox:** Add missing imports in container_lifecycle_failure_tests
- **tailbox:** Tighten SAFETY comment; gate tailscale dep to unix targets
- **tailbox:** Warn on secrets provider error; defensive remove_var in test
- **tailbox:** Cache gateway IP; add BadFormatBehavior comment
- **tailbox:** Context chain, wire daemon key, protect auth key from serialization
- **xtask:** Set process CWD before Shell::new() to survive stale worktrees
- **preflight:** Make preflight.nu script executable ([#2](/89jobrien/minibox/issues/2)) ([#2](/89jobrien/minibox/issues/2))
- Address review findings from #128 forge agent commit ([#128](/89jobrien/minibox/issues/128), [#122](/89jobrien/minibox/issues/122))
- Apply sentinel suggestion-level fixes
- Macbox HandlerDependencies field paths + update handoff (session 12)
- Apply sentinel suggestion-level fixes for macbox crate
- **macbox:** Address sentinel blocking issues
- **dockerbox:** Validate bind mount paths to prevent path traversal
- **bench:** Import RootfsSetup trait for setup_rootfs method resolution
- **dockerbox:** Apply sentinel fixes to api_conformance tests
- **docs:** Resolve P0 docs contradictions and remove committed artifact ([#61](/89jobrien/minibox/issues/61), [#120](/89jobrien/minibox/issues/120), [#121](/89jobrien/minibox/issues/121), [#122](/89jobrien/minibox/issues/122))
- **zoektbox:** Detect() returns Result, add ignored SHA placeholder test
- **zoektbox:** Status() uses Tailscale IP, stop() comment, path display
- **zoektbox:** Provision via go install instead of non-existent GitHub releases
- **searchbox:** LocalConfig::Default uses correct port 6071; add validation tests
- Restore scripts/ai-review.py accidentally deleted in crate rename commit
- **minibox-core:** Standardize daemon socket naming, add startup path logging
- **llm:** Fix ainvoke macro lifetime and remove unused DynContainerCommitter import
- **linuxbox:** Update stale minibox:: imports to linuxbox:: in integration tests
- **linuxbox:** Fix stale minibox:: refs in examples
- **daemonbox:** Fix stale minibox:: refs in tests and server.rs
- Apply sentinel suggestion + blocking fixes
- Revert B1 — MINIBOX_SOCKET_PATH trumps default, empty string is valid passthrough
- **agentbox:** Dagu Dockerfile base image, executor Env/limits fields, integration docs (#31 #35 #36) ([#31](/89jobrien/minibox/issues/31), [#35](/89jobrien/minibox/issues/35), [#36](/89jobrien/minibox/issues/36))
- **agentbox:** Dagu Dockerfile base image, executor Env/limits fields, integration docs (#31 #35 #36) ([#31](/89jobrien/minibox/issues/31), [#35](/89jobrien/minibox/issues/35), [#36](/89jobrien/minibox/issues/36))

### Documentation

- Add changelog design spec; allow docs/superpowers in gitignore
- Update changelog design spec with reviewer fixes
- Add CHANGELOG implementation plan
- Add CHANGELOG with v0.0.10 (CI, clippy, rustls)
- Add CHANGELOG v0.0.9 (test pyramid)
- Add CHANGELOG v0.0.8 (benchmark tooling)
- Add CHANGELOG v0.0.7 (cgroup v2 fixes)
- Add CHANGELOG v0.0.6 (ops/systemd)
- Add CHANGELOG v0.0.4 (GKE adapter, DomainError)
- Add CHANGELOG v0.0.3 (hexagonal arch, adapters)
- Add CHANGELOG v0.0.2 and v0.0.1 (security hardening, initial runtime)
- Update documentation files
- Add comprehensive codebase analysis report
- Update CLAUDE.md with cgroup gotchas, adapter wiring, and bench command
- Rewrite README for navigability
- Add macbox + daemonbox design spec
- Fix spec — add macbox→daemonbox edge, clarify cfg/platform notes
- Fix spec — lib.rs shim, ImageStore in macboxd startup, waitpid non-goal
- Add macbox + daemonbox implementation plan
- Update plan with rust-conventions — fmt/clippy/nextest in each task
- Add container init gotchas and CLI-returns-immediately note to CLAUDE.md
- Add regression tests + tracing level gating design spec
- Fix regression tests spec — correct crate list, downcast calling convention, store_manifest scope, auth/manifest spans
- Add regression tests + tracing plan; fix vacuous root-entry assertions
- Update CLAUDE.md — test count, macOS quality gates, macro/doctest gotchas
- Update CLAUDE.md — minibox-cli test status, macOS gates, env-var unsafe gotcha
- Add parallel layer pulls design spec
- Update parallel layer pulls spec after review
- Add parallel layer pulls implementation plan
- Add minibox-orch hexagonal architecture spec and implementation handoff
- Update CLAUDE.md for streaming, daemonbox, GhcrRegistry; add local-store-ghcr plan
- Revise cross-platform daemon spec; add implementation plan and diagrams
- Fix CLAUDE.md skills namespace; add xtask subcommands
- Add status frontmatter to all plan files
- Add status frontmatter to all plan files
- Add WSL2 executor injection seam spec
- Revise WSL2 executor injection spec (fix method names, nesting, async test annotation)
- Add Gitea-primary CI pipeline design spec
- Add Gitea-primary CI pipeline implementation plan
- **claude:** Document Gitea CI setup and gotchas
- Add ci-agent hardening design spec
- Address spec review issues in ci-agent hardening design
- Finalize ci-agent hardening plan and spec (uv+pytest, corrected signatures)
- Bench mise task design spec
- Fix bench spec — ssh capture pattern, tmp cleanup, iters rationale, working dir
- Bench mise task implementation plan
- Property-based test design — daemonbox boundary + ImageRef + cgroup bounds
- Fix proptest spec — ContainerInfo.command is String not Vec, drop ImageRef tests, correct cgroup fixture requirements
- Proptest daemonbox boundary implementation plan
- Update test counts, bench pipeline, and bench/README
- Update bench-vps usage — --commit/--push flags now required for git ops
- Update stale information across all user-facing docs
- Add Firefox Profiler integration design spec
- Add minibox-llm timeouts & retries design spec
- Fix spec review issues in llm timeouts design
- Fix max_tokens duplicate field in invoke macros
- Add implementation plan for minibox-llm timeouts & retries
- Comprehensive inline documentation pass across all 9 crates
- Update AI agent scripts list in CLAUDE.md
- **standup:** Add STANDUP.md log and rename timeline target
- **CLAUDE.md:** Add just commit-msg to AI agent scripts
- Add minibox-secrets credential crate design spec
- Add macOS Colima adapter parity design spec
- Add macOS Colima parity implementation plan
- **claude:** Note linuxbox was formerly minibox-lib for git history context
- **spec:** Networking cleanup — NetworkLifecycle, docs, conformance tests, Colima regression
- **plan:** Networking cleanup — NetworkLifecycle, docs, conformance tests, Colima regression
- Expand NetworkMode and NetworkConfig doc comments
- Add dagu-minibox orchestration design spec
- Add dagu-minibox implementation plan
- **spec:** Sandbox tests — SandboxClient, 15 agent contract scenarios
- **spec:** Fix image:tag parsing and concurrency test design
- **plan:** Sandbox tests implementation plan — 7 tasks, 15 scenarios
- **plan:** Fix review issues — add --ignored flag, imports note, OOM assertion
- **CLAUDE.md:** Update for minibox-core extraction and new testing gotchas
- Add agentbox design spec — Go agent runtime for minibox
- Add agentbox Tier A implementation plan — 16 tasks
- Add agentbox architecture diagrams — data flow, conventions, tier evolution
- **minibox-secrets:** Add crate README
- Add OTEL tracing and Prometheus metrics design spec
- Update root README crate table to include all 12 crates
- Add minibox architecture diagrams — lifecycle, security, internals
- Add minibox architecture reference with Mermaid diagrams
- Add OTEL tracing & Prometheus metrics Phase 1 implementation plan
- Update OTEL spec and plan for 0.31 APIs + prometheus-client
- Add telemetry module and env vars to CLAUDE.md
- Update HANDOFF for 2026-03-26 session
- Add 3-tier git workflow design spec
- Update HANDOFF with 3-tier git workflow and implementation checklist
- Add 3-tier git workflow section to README
- Update TESTING.md with serial/polling e2e harness details
- Add bind mounts + privileged mode + DinD design spec
- Add bind mounts + privileged mode + DinD implementation plan
- **CLAUDE.md:** Add handler testing patterns and coverage focus areas
- **HANDOFF:** Mark test failure fix and handler coverage work as complete
- **CLAUDE.md:** Quality improvements from code audit
- **diagrams:** Add mbxctl SSE pipeline, env-var flow, and dagu integration diagrams
- **CLAUDE.md:** Add protocol gotchas and execve note from session learnings
- **HANDOFF.md:** Update for 2026-03-28 session
- Add macOS VZ adapter and VM image pipeline plans
- Add linuxbox → mbx rename spec
- Add linuxbox → mbx rename implementation plan
- Update CLAUDE.md and all .md files linuxbox → mbx
- Wire build-vm-image into Justfile and CLAUDE.md
- Update CLAUDE.md — document VZ adapter suite
- **CLAUDE.md:** Add macbox/vz gotchas from 2026-03-29 session
- **HANDOFF.md:** Update for 2026-03-29 session ([#40](/89jobrien/minibox/issues/40), [#44](/89jobrien/minibox/issues/44))
- Add license files task to HANDOFF.md
- **handoff:** Add issue backlog timeline with tier breakdown
- **handoff:** Reflow tables to 100-column width
- **handoff:** Reflow Ready/Blocked/Future tables to 100-column width
- **mbx-dagu:** Add README documenting integration architecture and usage ([#31](/89jobrien/minibox/issues/31))
- **handoff:** Update for 2026-04-01 VZ isolation test session
- **spec:** Test-linux dogfood — run Linux tests via minibox on macOS
- **plan:** Test-linux dogfood implementation plan
- **handoff:** Update for test-linux-dogfood session 2026-04-01
- **handoff:** Remove emojis
- Add docker parity roadmap spec (exec, push, commit, build)
- Add docker parity implementation plan (exec/push/commit/build)
- Add quick-wins spec and implementation plan (freeze/events/gc/bridge)
- Close Tier 1 quick win issues in backlog
- Bootstrap HANDOFF.yaml from HANDOFF.md
- Sync HANDOFF.yaml — P0/P1 items closed in doob
- Update handoff — sentinel watch session, dashbox deep scan
- Update handoff — forge session, minibox-8 done, minibox-12 opened
- Sync GH issues #16-23, #40-45 into handoff as minibox-13..minibox-23 ([#16](/89jobrien/minibox/issues/16), [#40](/89jobrien/minibox/issues/40))
- Update handoff — minibox-12 done, minibox-13..23 synced from GH issues
- Update handoff — orca strait session, dashbox actionable tabs, sprint plan
- Close minibox-13/14/15 — exec, named containers, log capture shipped
- Update handoff — metrics tab dual-source snapshot fallback
- Update handoff — reviewed minibox-13/14/15 human-edits
- Add dashbox space-leader palette implementation plan
- Update handoff — minibox-5 dual-license done
- Update handoff — dashbox space-leader palette shipped
- Update handoff — PTY/stdio piping plan written (minibox-24)
- Mark pty-stdio-piping done, commit plan file
- Update handoff — council sweep log entry
- Update handoff — add minibox-25/26, close stale issues
- Update handoff — CI recovery session, adapt!/as_any! gotcha, HandlerDependencies wiring
- Mark minibox-6 done
- Update handoff — minibox-6 done, minibox-27 opened, CI runner fixes
- Fix YAML scalar with colon in log entry
- **conformance:** Add conformance suite usage and capability matrix docs
- **claude.md:** Document conformance suite entry point and env vars
- Update handoff
- Sync GitHub issues into HANDOFF
- Update README and CHANGELOG for v0.2.0 release
- Mark minibox-25 and minibox-27 done
- Update handoff
- Update handoff
- **claude:** Document .ctx/ force-add and obfsck bare-path gotcha
- Update handoff
- Update handoff — close P1s minibox-50/51/57/59/60
- Update handoff — add minibox-68 VM overlay feature (not yet implemented)
- Prune 10 duplicate HANDOFF items (minibox-9/10/17/19/20/21/22/23/29/36)
- Update handoff
- Standardize HANDOFF item format — add GH issue refs and description prefixes ([#61](/89jobrien/minibox/issues/61), [#60](/89jobrien/minibox/issues/60), [#55](/89jobrien/minibox/issues/55), [#104](/89jobrien/minibox/issues/104), [#107](/89jobrien/minibox/issues/107))
- Update handoff — close minibox-69, minibox-26, minibox-56
- Update handoff — close #103 (RegistryRouter), surface T-arch chain #102-#106 ([#103](/89jobrien/minibox/issues/103), [#102](/89jobrien/minibox/issues/102), [#106](/89jobrien/minibox/issues/106))
- Update handoff — Wave 1+2 orca-strait session (2026-04-17)
- Tailnet integration design spec (tailscale-rs, NetworkMode::Tailnet)
- Tailnet integration implementation plan (tailbox crate, NetworkConfig, miniboxd wiring)
- Update handoff for 2026-04-17 session
- Update handoff (2026-04-18)
- Minibox-agent runtime design spec (loop, guards, MCP, events, compaction)
- Apply sentinel review to minibox-agent runtime spec
- State persistence model, socket paths, startup diagnostics (#114, #125) ([#114](/89jobrien/minibox/issues/114), [#125](/89jobrien/minibox/issues/125))
- State persistence model, socket paths, startup diagnostics (#114, #125) ([#114](/89jobrien/minibox/issues/114), [#125](/89jobrien/minibox/issues/125))
- Feature matrix, platform support, stability checklist (#120, #115, #119) ([#120](/89jobrien/minibox/issues/120), [#115](/89jobrien/minibox/issues/115), [#119](/89jobrien/minibox/issues/119))
- Feature matrix, platform support, stability checklist (#120, #115, #119) ([#120](/89jobrien/minibox/issues/120), [#115](/89jobrien/minibox/issues/115), [#119](/89jobrien/minibox/issues/119))
- Update handoff (20260420)
- Crate support tiers, CODEOWNERS, stabilization policy (#117, #127) ([#117](/89jobrien/minibox/issues/117), [#127](/89jobrien/minibox/issues/127))
- **readme:** Fix vf→vz adapter key, add QEMU macOS test path, update roadmap and testing section
- Update handoff
- Update handoff — smolvm adapter suite (session 10)
- Add crux-minibox integration spec and implementation plan
- Update handoff (session 11 — krun SmolvmProcess + conformance loop)
- **claude:** Add crate rename gotcha and FilesystemProvider supertrait note
- Update handoff (session 13)
- Update handoff (session 14)
- Update handoff (session 15)
- Update handoff (session 16)
- Add searchbox design spec
- **searchbox:** Rewrite spec — compact, denser, more informative
- **searchbox:** Add zoektbox crate split
- **searchbox:** Add implementation plan
- Add macOS path, serde default, and zoektbox gotchas to CLAUDE.md
- Update handoff — session 18, class diagram generator scoped
- **spec:** Update Phase B expectation — libkrun as primary adapter, QEMU as fallback
- Update handoff — session 19, qemu-cross-platform Phase A+C complete
- Fix feature-status contradictions, update state model and capability matrix ([#114](/89jobrien/minibox/issues/114), [#120](/89jobrien/minibox/issues/120), [#115](/89jobrien/minibox/issues/115), [#120](/89jobrien/minibox/issues/120), [#114](/89jobrien/minibox/issues/114), [#120](/89jobrien/minibox/issues/120))
- Fix feature-status contradictions, state model, capability matrix (merge feat/docs-stabilization)
- **readme:** Update crate table, test counts, fuzzing section, version to v0.19.0
- Update handoff after binary-consolidation merge
- Update handoff session 20 — binary-consolidation complete
- Add HTML diagrams, design docs, and archive
- Update handoff — session 21, diagram audit+html, branch cleanup, design docs
- Update handoff — session 23, plan audit
- **plans:** Mark 11 landed plans as done, archive 2 stale plans
- Update handoff — session 24 backlog triage and dep chain wiring
- **spec:** Promote libkrun as unified cross-platform adapter (macOS HVF + Linux KVM); update krun-adapter HANDOFF item
- **spec:** Add krun adapter conformance spec — 31 TDD tests across 4 phases, cross-platform HVF+KVM capability matrix
- Handjobs triage 2026-04-23 — 16 open items, 13 GH issues synced, 3 source TODOs
- **spec:** Krun adapter conformance — mark Phase 3 complete
- Handoff session 25 — close P1 minibox-70 (handler 80%) + minibox-75 (krun Phase 3)
- **feature-matrix:** Make FEATURE_MATRIX.md SOT — trim README/CLAUDE duplicates ([#131](/89jobrien/minibox/issues/131)) ([#131](/89jobrien/minibox/issues/131))
- Handoff session 25 — close 8 P1 items, Wave 1+2 orca-strait complete
- **handoff:** Session 2026-04-24 — linuxbox→minibox absorption complete, feat/tracing-init ready for PR
- Update maestro-minibox plan to reflect current capabilities; misc doc fixes
- Update handoff — session 26
- Update README, CLAUDE.md, FEATURE_MATRIX for post-plugin-split workspace
- Update handoff — EOD 2026-04-24

### Features

- Wire Colima adapter into daemon + fix adapter bugs (TDD)
- Add as_any!, default_new!, adapt! macros to minibox-lib
- Add minibox-macros crate with as_any!, default_new!, adapt! macros
- Add tracing instrumentation to image pull pipeline
- Add wall-clock timing and tracing spans to image pull pipeline
- Populate daemonbox with handler/state/server (copies from miniboxd)
- Add xtask, thin Justfile, and CI dogfooding specs
- **protocol:** Add ContainerOutput/ContainerStopped streaming types, ephemeral flag
- **daemonbox:** Pipe container stdout/stderr, stream ContainerOutput to client
- **cli:** Stream ContainerOutput to terminal, exit with container code
- **minibox-lib:** Vf/hcs stubs, wsl→wsl2 rename, platform-gate adapters
- **macbox:** Colima preflight, paths, adapter wiring, start() entry point
- **winbox:** Windows orchestration crate — preflight, paths, start() stub
- Feat(miniboxd): remove compile_error, platform dispatch, wire UnixServerListener to run_server
- **protocol:** Add ContainerOutput/ContainerStopped streaming types, ephemeral flag
- **daemonbox:** Pipe container stdout/stderr, stream ContainerOutput to client
- **cli:** Stream ContainerOutput to terminal, exit with container code
- Add container lifecycle hooks (pre-exec + post-exit)
- **ci:** Add AI diagnosis agent that spawns on CI failure
- **ci-agent:** Add providers.py with Anthropic support (TDD)
- **ci-agent:** Add OpenAI and Gemini providers with fallback chain
- **ci-agent:** Add issues.py — commit status and label (TDD)
- **ci-agent:** Add issues.py — Gitea issue lifecycle with SHA deduplication
- **ci-agent:** Add orchestrator **main**.py
- **ci-agent:** Migrate to package — provider fallback + Gitea issue creation
- **mise:** Add bench:setup + bench tasks — VPS benchmarking with Gitea comment and local JSON result
- **bench:** Move bench-vps to xtask, save latest.json for devloop
- **bench:** SHA-based build caching + git_sha in results for devloop
- **bench:** Commit and push vps bench results after save
- **bench:** Add codec and adapter microbenchmark suites to minibox-bench
- **ops:** Replace sshpass with 1Password SSH agent key auth
- **bench:** Print JSON output path to stdout for caller capture
- **mocks:** Add has_image_sync and spawn_process_sync test helpers
- **test:** Add shared test fixtures module for adapter tests
- **mocks:** Add FailableFilesystemMock with runtime-controllable failure injection
- **testing:** Add test-adapters Just target for adapter isolation tests
- **minibox-llm:** Scaffold crate with types, trait, and error types
- **minibox-llm:** Add FallbackChain with fallback logic and sync wrapper
- **minibox-llm:** Add Anthropic provider with structured output via tool_use
- **minibox-llm:** Add OpenAI provider with structured output via json_schema
- **minibox-llm:** Add Gemini provider with schema sanitization
- **minibox-llm:** Add FallbackChain::from_env with auto-discovery
- **minibox-llm:** Add FallbackChain::from_env, quality gates, feature flag verification
- **ci:** Bake environment setup into runner with composite action
- **minibox-llm:** Add HttpStatusError and is_transient() classification
- **minibox-llm:** Add ProviderConfig and CompletionRequest timeout/retry fields
- **minibox-llm:** Add RetryingProvider wrapper with exponential backoff
- **minibox-llm:** Add provider timeouts, provide! macro, explicit HTTP status errors
- **minibox-llm:** Wire RetryingProvider into FallbackChain with from_env_with_config
- **minibox-llm:** Add invoke! and ainvoke! ergonomic macros
- **bench:** Add bench-diff, bench-report, profiling, and error dedup
- Add Claude Agent SDK scripts for review, test-gen, and diagnosis
- Add agent run logging and rich terminal dashboard
- Add council and standup agent scripts
- Add sync-check agent for pre-push conflict resolution
- **justfile:** Restore push/pull/commit git recipes with sync-check gate
- Add commit-msg agent for AI-generated commit messages
- **mise:** Add interactive task recipes and demo commands
- **standup:** Auto-append standup output to docs/TIMELINE.md
- **mise:** Run ai-review as post-push step in all:push
- **ci:** Ai-review in pre-push gate, council analysis post-push
- **scripts:** Add meta-agent — designs and spawns parallel agents from user intent
- **minibox-secrets:** Add credential validation and passthrough crate
- **domain:** Add NetworkMode enum to NetworkConfig
- **networking:** Add DynNetworkProvider type alias and MockNetwork test double
- **networking:** Add NoopNetwork adapter for NetworkMode::None
- **protocol:** Add network field to DaemonRequest::Run
- **handler:** Add network_provider to HandlerDependencies and wire lifecycle
- **cli:** Add --network flag to minibox run
- **colima:** Add LimaSpawner for streaming output from containers
- **daemonbox:** Widen streaming cfg gates from linux-only to unix
- **macbox:** Wire LimaSpawner and executor into composition root
- **bench:** Add colima suite — limactl-roundtrip, spawn-to-first-byte, stop-latency
- **colima:** LIMA_HOME/COLIMA_HOME env support + manifest.json layer extraction
- **daemonbox:** Add NetworkLifecycle wrapper with best-effort cleanup
- Add minibox-client library with Unix socket communication
- **test:** Add SandboxClient agent-oriented test wrapper
- Initialize mbxctl HTTP server skeleton with axum
- **mbxctl:** Add SSE log streaming, timeout enforcement, and job tracking
- Add ImageRef parsing; add normalize_name!/normalize_digest!/normalize!/denormalize_digest! macros
- **preflight:** Include active data dir in doctor report
- **miniboxd:** Resolve data dir to ~/.mbx/cache for non-root
- **minibox-lib:** Add GhcrRegistry adapter with WWW-Authenticate auth
- **daemonbox:** Add select_registry() routing; wire GhcrRegistry in handler
- **agentbox:** Initialize Go module with domain types and interfaces
- **agentbox:** Add pub/sub core with ChannelBroker
- **agentbox:** Add JSONL and markdown output writers
- **agentbox:** Add Anthropic LLM provider wrapping official SDK
- **agentbox:** Add FallbackChain with sequential provider fallback
- **agentbox:** Add RetryingProvider with exponential backoff
- **agentbox:** Add GitContextProvider for repo context discovery
- **agentbox:** Add ClaudeSDKRunner wrapping claude-agent-sdk-go
- **agentbox:** Add council agent with 5 roles and synthesis
- **agentbox:** Add meta-agent with design-spawn-synthesize workflow
- **agentbox:** Add commit message tool agent
- **agentbox:** Add orchestration binary with council and meta-agent subcommands
- **agentbox:** Add standalone mbx-commit-msg binary
- **core:** Add MetricsRecorder domain trait (port)
- **core:** Add RecordingMetricsRecorder test double
- **daemonbox:** Add NoOp and Prometheus MetricsRecorder adapters
- **daemonbox:** Add OTEL trace exporter with optional OTLP bridge
- **daemonbox:** Add /metrics HTTP server for Prometheus scraping
- **daemonbox:** Add metrics field to HandlerDependencies
- **daemonbox:** Instrument handlers with MetricsRecorder
- **miniboxd:** Wire OTEL tracing, Prometheus metrics, /metrics endpoint
- Implement 3-tier git workflow (main → next → stable)
- Wire samply/cargo-flamegraph into bench pipeline
- **protocol:** Add BindMount type and mounts/privileged to DaemonRequest::Run
- **domain:** Add mounts and privileged fields to ContainerSpawnConfig
- **filesystem:** Add apply_bind_mounts and cleanup_bind_mounts
- **process:** Add mounts/privileged to ContainerConfig; apply bind mounts and capset in child_init
- **runtime:** Wire mounts and privileged from ContainerSpawnConfig to ContainerConfig
- **handler:** Wire mounts and privileged through handle_run, run_inner, run_inner_capture
- **colima:** Add Lima path validation and bind mount injection into spawn script
- **cli:** Add --privileged, -v/--volume, --mount flags to minibox run
- **justfile:** Add build-linux recipe and update just trace for macOS DinD path
- Wire env vars end-to-end and add mbx-dagu Go module ([#33](/89jobrien/minibox/issues/33), [#34](/89jobrien/minibox/issues/34), [#31](/89jobrien/minibox/issues/31), [#35](/89jobrien/minibox/issues/35), [#36](/89jobrien/minibox/issues/36))
- **scripts:** Add tracked_run context manager and crash status to dashboard
- **dashbox:** Add Ratatui TUI dashboard with 6 tabs
- **macbox/vz:** VzProxy — JSON-over-vsock request/response
- **xtask:** Add VmImageManifest type with load/save
- **xtask:** AlpineAssets URL builder and download_file helper
- **xtask:** Rootfs extraction helper with skip-if-cached
- **xtask:** Cross-compile agent and install into rootfs/sbin
- **xtask:** Build-vm-image command — download Alpine + cross-compile agent
- **macbox:** VZ.framework module skeleton — objc2 deps, VzVmConfig, stubs
- **macbox/vz:** VzVm boot implementation using objc2-virtualization
- **macbox/vz:** Vsock connect_to_agent module
- **macbox/vz:** Four VzAdapter domain trait impls forwarding to in-VM agent
- **macbox/vz:** Agent PID-1 init script — mounts virtiofs, execs agent
- **macbox:** MINIBOX_ADAPTER=vz branch in start() — boots VzVm + wires adapters
- **macbox/vz:** Merge VZ.framework adapter suite into main
- **bench:** Merge codec+adapter microbench suites into main bench run
- **bench:** Add parallel suite — concurrent run/exec/ps-under-load
- **dockerbox:** Docker-compatible HTTP API shim for minibox
- **scripts:** Add Nu versions of all 15 scripts
- **dashbox:** Add OwnedDiagram types with owned String fields
- **dashbox:** Mermaid diagram engine complete — parser + .mmd sources + user file loader
- **vz,bench:** Fix macOS Tahoe main-queue dispatch + bench-sync unified dashboard
- **daemonbox:** Feature-gate OTLP/prometheus exporters — opt-in only ([#47](/89jobrien/minibox/issues/47))
- **bench:** Strip raw duration samples before writing bench.jsonl ([#10](/89jobrien/minibox/issues/10))
- Feat([#17](/89jobrien/minibox/issues/17)): add optional container names with stop/rm resolution ([#17](/89jobrien/minibox/issues/17))
- **#22,#23:** Native adapter isolation tests + VZ behavioral counterpart ([#22](/89jobrien/minibox/issues/22), [#23](/89jobrien/minibox/issues/23))
- **protocol:** Add LoadImage request and ImageLoaded response variants
- **domain:** Add ImageLoader trait port for local OCI tarball loading
- **adapters:** NativeImageLoader — extract OCI tarball into ImageStore
- **adapters:** Impl ImageLoader for ColimaRegistry via nerdctl load
- **handler:** Handle_load_image + image_loader in HandlerDependencies
- **macbox,miniboxd:** Wire real image_loader in composition roots
- **macbox,miniboxd:** Wire real image_loader in composition roots
- **minibox-cli:** Add minibox load subcommand
- **xtask:** Add build-test-image command
- **xtask,just:** Add test-linux command
- **xtask,scripts:** Replace OCI tarball with docker-build approach for test image
- **domain:** Add ExecRuntime trait and ExecConfig types
- **exec:** Implement Phase 1 — Exec domain trait, protocol, adapter, and handler
- **domain:** Add ImagePusher trait and PushError types
- **protocol:** Add Push request and PushProgress response variants
- **mbx:** Add OciPushAdapter with OCI Distribution Spec push support
- **domain,protocol:** Add ContainerCommitter trait and Commit protocol variant
- **mbx:** Add DockerfileParser with 10-instruction subset
- **mbx,daemonbox:** Add ImageBuilder trait, DockerfileParser, MiniboxImageBuilder, Build handler
- **dashbox:** Add MetricsSource with Prometheus text parser
- **dashbox:** Add MetricsTab with offline/live rendering
- **dashbox:** Wire Metrics tab as tab 8
- **grafana:** Add importable Minibox Container Runtime dashboard
- **protocol:** Add PauseContainer/ResumeContainer request+response variants
- **events:** Add EventSink/EventSource ports and BroadcastEventBroker adapter
- **image:** Add list_all_images, delete_image, image_size_bytes to ImageStore
- **image:** Add DiskLeaseService and ImageLeaseService trait
- **cgroups:** Add pause() and resume() via cgroup.freeze
- **state:** Add ContainerState::Paused and pause/resume transitions
- **protocol:** Add PauseContainer/ResumeContainer request+response variants
- **handler:** Add handle_pause and handle_resume
- **cli:** Add minibox pause and minibox resume subcommands
- **events:** Add EventSink/EventSource ports and BroadcastEventBroker adapter
- **handler:** Inject EventSink and emit lifecycle events
- **events:** Add SubscribeEvents protocol + minibox events CLI command
- **image:** Add list_all_images, delete_image, image_size_bytes to ImageStore
- **image:** Add DiskLeaseService and ImageLeaseService trait
- **image:** Add ImageGc and ImageGarbageCollector trait
- **gc:** Add Prune/RemoveImage protocol, handler, and minibox prune/rmi CLI commands
- **network:** Add IpAllocator for bridge subnet management
- **network:** Add BridgeNetwork adapter with veth/NAT setup
- **network:** Wire BridgeNetwork in miniboxd via MINIBOX_NETWORK_MODE=bridge
- **network:** Add port mapping via iptables DNAT in BridgeNetwork
- **daemonbox:** Auth policy gate + handler error path coverage
- **bench:** Add MINIBOX_BENCH_BROWSER env toggle; close P0/P1 handoff items
- **dashbox:** Add Items tab — handoff items list with detail pane
- **dashbox:** Add doob_uuid field to HandoffItem (serde rename uuid)
- **dashbox:** Add c/o/b action keys to Items tab for doob status updates
- **dashbox:** Fix Todos data source — use doob handoff list filtered by minibox- prefix
- **dashbox:** Auto-refresh active tab after background command exits 0
- **dashbox:** Wire OpenUrl in CI tab (o key) and main.rs open/xdg-open handler
- **minibox-cli:** Named containers --name flag, ps name column, exec subcommand
- **miniboxd,minibox-cli:** Wire exec runtime for native adapter, add logs subcommand
- **dashbox:** Metrics tab dual-source — live poll writes snapshot, fallback to STALE on offline
- **dashbox:** Todos action keys, agents detail pane, hostname fix
- **dashbox:** Add PaletteEntry type and palette_actions() to TabRenderer
- **dashbox:** Add CommandPalette struct with render and key handling
- **dashbox:** Wire CommandPalette into App
- **dashbox:** Render palette overlay and update status bar hints
- **dashbox:** Route Space to palette, extract dispatch_action helper
- **dashbox:** Move bench actions to palette (t/b/B)
- **dashbox:** Move ci/items/todos actions to palette
- **dashbox:** Update diagrams/metrics tabs for palette refactor
- Add cargo xtask bump and auto-bump pre-commit hook
- **protocol:** Add ResizePty, SendInput variants; tty field on Run
- **domain:** Add stdin_tx, resize_rx, tty to ExecConfig; remove Clone
- **exec:** PTY allocation path in NativeExecRuntime (nix::pty::openpty + setsid + TIOCSCTTY)
- **domain:** Add SessionId newtype; use in SendInput/ResizePty protocol variants
- **cli:** -it flag, raw mode, stdin relay, SIGWINCH forwarding for exec + run
- **handler:** SendInput + ResizePty dispatch + PtySessionRegistry
- RootfsLayout return type, version bump to 0.4.10, CLAUDE.md gotchas
- **conformance:** Define commit/build/push capability boundary
- **conformance:** Add BackendDescriptor and fixture helpers
- **xtask:** Add test-conformance subcommand with artifact path output
- **conformance:** Emit Markdown and JSON reports to artifacts/conformance/
- **hooks:** Add pre-push commit range resolver
- **xtask:** Add run-vm and test-vm — QEMU-based local Linux VM for tests
- **vm:** Run Linux tests in QEMU HVF VM — bypass 9p with embedded initramfs
- **colima:** Introduce BackendRootfsMetadata — typed writable-layer contract (minibox-40–42, 49)
- **secrets:** Add dotenv provider, secret_env script, start-daemon helper, and conformance spec
- **xtask:** VM image rootfs overlay directory (~/.mbx/vm/overlay/)
- **xtask:** CAS overlay — content-addressed files with drift detection
- **minibox-oci:** Extract standalone OCI image-pulling library ([#21](/89jobrien/minibox/issues/21)) ([#21](/89jobrien/minibox/issues/21))
- **xtask:** Wire test-conformance into test-unit gate with artifact path output ([#68](/89jobrien/minibox/issues/68)) ([#68](/89jobrien/minibox/issues/68))
- **daemonbox:** Decompose HandlerDependencies into ISP sub-structs and extract StateRepository port (#101, #102) ([#101](/89jobrien/minibox/issues/101), [#102](/89jobrien/minibox/issues/102))
- **xtask:** Add preflight capability check with ToolProbe port ([#95](/89jobrien/minibox/issues/95)) ([#95](/89jobrien/minibox/issues/95))
- **daemonbox:** Add TestBackendDescriptor with handler-level capability flags ([#69](/89jobrien/minibox/issues/69)) ([#69](/89jobrien/minibox/issues/69))
- **daemonbox:** Add commit/build/push conformance tests (#62, #67, #71) ([#62](/89jobrien/minibox/issues/62), [#67](/89jobrien/minibox/issues/67), [#71](/89jobrien/minibox/issues/71), [#67](/89jobrien/minibox/issues/67), [#71](/89jobrien/minibox/issues/71), [#62](/89jobrien/minibox/issues/62))
- **domain:** Add PtyConfig and PtyAllocator port for interactive containers ([#83](/89jobrien/minibox/issues/83)) ([#83](/89jobrien/minibox/issues/83))
- **protocol:** Add TailnetMode enum and tailnet fields to NetworkConfig
- **tailbox:** New crate skeleton — TailnetNetwork stub, TailnetConfig, auth stub
- **tailbox:** Auth key resolution chain + unit tests
- **tailbox:** TailnetNetwork gateway + per-container setup/cleanup
- **miniboxd:** Tailnet feature flag + TailnetNetwork wiring
- **minibox-agent:** FallbackChainAdapter + CruxLlmStep wired to crux-agentic 0.2.3
- **minibox-agent:** Wire into workspace + finalize AgentError + import cleanup
- **domain:** Add PtyConfig and PtyAllocator port for interactive containers ([#83](/89jobrien/minibox/issues/83)) ([#83](/89jobrien/minibox/issues/83))
- **domain:** Merge PtyConfig and PtyAllocator port for interactive containers ([#83](/89jobrien/minibox/issues/83)) ([#83](/89jobrien/minibox/issues/83))
- Add SmolVM adapter suite + wire into miniboxd
- **protocol:** Add RunPipeline request variant
- **protocol:** Add PipelineComplete response variant
- **core:** Add TraceStore trait (hexagonal port)
- **agent:** Add FileTraceStore adapter for pipeline traces
- **krun:** Add SmolvmProcess adapter + krun conformance test suite
- **dockerbox:** Add exec API endpoints (create, start, inspect)
- **minibox-testers:** Phase 1 migration — centralize test infrastructure
- **minibox-testers:** Add ConformanceCapability trait with built-in descriptors
- **zoektbox:** Scaffold crate with release manifest
- **zoektbox:** Download + SHA256 verify
- **zoektbox:** Deploy + service adapter
- **searchbox:** Scaffold crate with domain types and ports
- **searchbox:** SearchboxConfig with TOML parsing and validation
- **searchbox:** MergedAdapter with dedup, score sort, and failure tolerance
- **searchbox:** ZoektAdapter — HTTP client to zoekt-webserver
- **searchbox:** GitRepoSource, FilesystemSource, LocalZoektSource
- **searchbox:** MCP stdio JSON-RPC server
- **searchbox:** Searchboxd binary — mcp, status, reindex, provision
- **scripts:** Add ai-review.rs rust-script; fix ai-review.py sentinel findings
- **scripts:** Stream ai-review.rs output live via claude --stream
- **fuzz:** Add cargo-fuzz harness for protocol codec and tar extraction
- **xtask:** Add HostPlatform enum with detect() and unit tests
- **xtask:** Thread HostPlatform through run_vm_interactive and test_vm
- **xtask:** Platform-aware build_vm_image_with_platform and build_and_install_agent_for_target
- **xtask:** Add VmHandle struct with connect_serial/wait/kill
- **xtask:** Add VmRunner struct with spawn_vm/run_tests/run_interactive
- **xtask:** QEMU cross-platform VM runner — Phase A+C (merge feat/qemu-cross-platform)
- **minibox-llm:** Multi-turn infer() + Ollama provider + create_provider factory
- **minibox-llm:** Ollama auto-detection in create_provider
- **scripts:** Wire ai-review.rs to minibox-agent Agent instead of claude CLI
- **minibox-llm:** Ollama provider, multi-turn infer, ai-review wiring, socket naming (merge feat/minibox-llm-infer)
- **daemonbox:** Handler.rs coverage to 80% + minibox-agent-loop (merge feat/minibox-agent-loop)
- **minibox-llm:** Ollama auto-detection in create_provider
- **minibox-agent:** Port looprs agentic loop
- **minibox-agent:** Port looprs agentic loop (merge feat/minibox-llm-ollama)
- **testers:** Add make_mock_deps_with_policy helper and MockExec
- Wire AgentError through provider/step runtime paths ([#111](/89jobrien/minibox/issues/111)) ([#111](/89jobrien/minibox/issues/111))
- **minibox-agent:** Add ATIF v1.6 trajectory types and writer
- **ci:** Add bench-regression, conformance, protocol-drift workflows; port sync-check to Rust script
- **crux:** Add pipeline files for hooks and CI watch
- **macbox:** Krun Phase 2 — KrunRuntime K-R-01..10, KrunFilesystem K-F-01..03, KrunLimiter K-L-01..05
- **macbox:** Krun Phase 2d — KrunRegistry K-I-01..05 adapter wiring
- **macbox:** Krun Phase 3 — start_krun() wiring + K-H-01..05 handler integration tests
- **ci:** Add coverage-check xtask gate — handler.rs 80% function threshold ([#133](/89jobrien/minibox/issues/133)) ([#133](/89jobrien/minibox/issues/133))
- **docs:** FEATURE_MATRIX.md SOT — trim README platform tables ([#131](/89jobrien/minibox/issues/131)) ([#131](/89jobrien/minibox/issues/131))
- **docs:** Add gen-class-diagrams.py — Mermaid class diagram generator ([#76](/89jobrien/minibox/issues/76)) ([#76](/89jobrien/minibox/issues/76))
- **docs:** Add gen-class-diagrams.py + generated Mermaid class diagrams ([#76](/89jobrien/minibox/issues/76)) ([#76](/89jobrien/minibox/issues/76))
- **minibox-llm:** Add infer() API + Message/ContentBlock types; port minibox-agent
- **minibox-llm:** Add infer() API + Message/ContentBlock types; port minibox-agent
- **minibox-oci:** Parallel layer pulls — JoinSet+Semaphore, HashingReader, LimitedStream
- **minibox-core:** Add init_tracing() reading MINIBOX_TRACE_LEVEL
- **cargo-ai:** Add minibox-assistant agent definition

### Miscellaneous

- Allow CHANGELOG.md in gitignore
- Scaffold daemonbox crate (empty placeholders)
- Add local quality gates; slim GHA to Linux-only
- Switch Linux job to self-hosted runner on jobrien-vm
- Use mise to manage Rust toolchain on self-hosted runner
- Use full path for mise on self-hosted runner
- Drop miniboxd --lib step — no lib tests exist
- **workspace:** Add macbox, winbox members and dirs dep
- Remove broken workflows, keep macOS-only GHA gate
- Remove linux self-hosted job from GitHub Actions (moves to Gitea)
- **gitea:** Add full VPS pipeline — unit+property → integration+e2e → bench
- Trigger rerun after mise fix on git user
- Route all CI steps through xtask (test-property, test-integration)
- Rerun after disk cleanup on VPS
- **xtask:** Use --release for all test tasks to avoid debug symbol bloat
- Slim pipeline to fmt + deny + audit (no compilation)
- Drop fmt check (handled by pre-commit hook)
- Retrigger after installing cargo-deny for runner
- **ci-agent:** Scaffold package structure with uv + pytest
- Slim GHA to deny+audit only — heavy gates on Gitea self-hosted
- Install cargo-audit via taiki-e/install-action
- Add typos+machete lint, coverage→codecov, nightly geiger; deps.rs badge
- Remove typos from lint job
- Commit pending docs, Justfile ops tasks, and xtask serde_json dep
- Update docs, scripts, and specs accumulated across recent sessions
- Add macOS Colima smoke test job
- **xtask:** Add test-sandbox subcommand and Just recipe
- Update mbx-dagu submodule (executor implementation)
- Update mbx-dagu submodule (e2e tests + gitignore)
- Update mbx-dagu submodule (final Docker image + example workflow)
- Adapt minibox_lib → linuxbox after crate rename
- Add Linux test-unit job on self-hosted minibox runner
- Add e2e test job on self-hosted runner with root
- Update HANDOFF, bench results, and script fixes
- Add agentbox build and test recipes to Justfile
- Add op run secrets injection to agentbox Justfile recipes and gitignore updates
- Add agentbox diagrams, fix gitignore, remove stale submodule
- Remove e2e test job until run regression is fixed
- Update Cargo.lock and bench results
- Update CLAUDE.md for dashbox crate and refresh bench results
- Add repo-level Claude Code hooks for minibox
- Git mv crates/linuxbox → crates/mbx
- Rename linuxbox → mbx in all Cargo.toml manifests
- Update all .rs files linuxbox → mbx
- Update mise.toml command strings linuxbox → mbx
- Update CI workflows linuxbox → mbx
- **scripts:** Add start-daemon.nu helper
- **dashbox:** Add ureq for metrics HTTP polling
- **xtask:** Add fmt + clippy --fix to pre-commit gate
- Move state to .ctx/, gitignore .ctx/
- **daemonbox:** Cargo fmt handler.rs
- **dashbox:** Drop unused AgentsSource legacy stub; update handoff
- Cargo fmt cleanup and CLAUDE.md gotcha addition
- Add dual MIT/Apache-2.0 license (minibox-5)
- **dashbox:** Post-refactor cleanup
- Prefix mbx eprintln messages, update lockfile, gitignore tweak
- Update Cargo.lock and HANDOFF before merge
- Retrigger after VPS rust toolchain reinstall
- Add just workspace recipe
- Refresh session tooling and roadmap docs
- Apply conformance gate fixups
- Migrate HANDOFF file to .ctx/ convention
- Misc housekeeping — gitignore, Justfile VM targets, standup migration, STANDUP log
- Cargo fmt, extract QEMU_BASE_ARGS const, add CAS runtime spec
- Bump version 0.18.1 → 0.18.2
- Clean repo hygiene — untrack artifacts, tighten .gitignore (#121, #126) ([#121](/89jobrien/minibox/issues/121), [#126](/89jobrien/minibox/issues/126), [#126](/89jobrien/minibox/issues/126))
- Clean repo hygiene — untrack artifacts, tighten .gitignore (#121, #126) ([#121](/89jobrien/minibox/issues/121), [#126](/89jobrien/minibox/issues/126))
- Bump workspace version to 0.19.0
- Rename cleanup + protocol evolution tests (#118, #124) ([#118](/89jobrien/minibox/issues/118), [#124](/89jobrien/minibox/issues/124))
- Rename cleanup + protocol evolution tests (#118, #124) ([#118](/89jobrien/minibox/issues/118), [#124](/89jobrien/minibox/issues/124))
- Apply cargo fmt and fix bench import path
- Remove unused imports flagged by cargo fix during pre-push
- **minibox:** Remove unused imports in adapters and test files
- Apply cargo fmt to test files and scripts
- Add zoektbox and searchbox to xtask clippy gates
- **xtask:** Phase-a complete — qemu cross-platform detection
- Fmt cleanup, diagrams updates, plan docs before merge to main
- Add stability checklist enforcement gates
- Stability checklist enforcement gates (merge feat/ci-stability-gates)
- **xtask:** Expand crate coverage in all gate commands
- Add stability checklist enforcement gates
- Apply pre-session stash — llm simplification, preflight cleanup, socket rename
- Complete linuxbox→minibox rename cleanup ([#124](/89jobrien/minibox/issues/124)) ([#124](/89jobrien/minibox/issues/124))
- Move fuzz crate to ~/dev/minibox-fuzz
- Cargo fmt post-Phase3 (conformance_tests.rs, runtime.rs) + Cargo.lock
- **handoff:** Promote 13 unblocked P2→P1 items (excluding vz-blocked)
- **handoff:** Mark minibox-34/68/72/73/76/agent-llm-api done; close Wave 3 partial
- Extract plugin crates to minibox-plugins workspace
- Move grafana, minibox-dagu, bench to minibox-plugins
- Move dashbox to minibox-plugins, remove from xtask gates
- Prepare minibox-macros/oci/core/client for crates.io publish
- Remove minibox-secrets, tailbox, dockerbox, miniboxctl — moved to minibox-plugins
- Delete minibox-bench crate and xtask bench/flamegraph commands
- Rename crate minibox -> linuxbox (name only, refs not yet updated)
- Complete rename minibox -> linuxbox (Cargo deps, source refs, directory)
- Bump version 0.19.0 → 0.20.0, fix minibox-core tempfile dep, remove stale tailbox ref
- Promote v0.20.0 to stable

### Other

- Add protocol encode/decode benchmarks
- Register protocol codec bench
- Add protocol encode/decode benchmarks
- Register protocol codec bench
- Add metrics report generator and sample export
- Fix formatting in Architecture section of README
- Add structured warn/debug events at security rejection and FD close boundaries
- Promote tracing to coherent contract — canonical fields, message prefix, severity rules
- Remove samply from prepush gate
- Fix formatting in Hexagonal Architecture diagram
- Vps results @ b537d72
- Fix README description for cgroups resource limits
- Update README.md
- Document platform adapter selection process
- Auto-commit from context
- Remove commented CI badge links from README
- Update README with supported platforms and status
- Msg
- Refine dagu-minibox design spec based on recommendations
- **mbxctl:** Add installation script with systemd and local bin support
- Add opentelemetry, prometheus, axum, dashmap workspace deps
- **handler:** Add streaming lifecycle tracing to handle_run_streaming
- Vps results @ d6b7203
- Vps results @ 4f0ccaf
- Update stop suite results — 2s after SIGTERM fix
- Eod snapshot — commit/build/push adapter work + conformance matrix plan
- Minibox-secrets + tailbox boundary verified
- Minibox-llm provider chain verified
- Dockerbox ContainerRuntime trait verified
- Minibox-client socket path resolution verified
- Minibox-oci ImageRef parsing verified (34 tests)
- Searchbox SearchProvider trait verified (15 tests)

### Performance

- Downgrade inner pull spans to debug_span; fix pre-existing fmt/clippy issues
- **proptest:** Replace per-case make_rt() with shared OnceLock<Runtime>
- **bench:** Remove block_on from adapter direct tests — measure adapter cost not scheduler overhead
- **mocks:** Eliminate per-call String alloc in has_image / has_image_sync ([#12](/89jobrien/minibox/issues/12))
- **proptest:** Share single TempDir across proptest iterations in proptest_suite ([#13](/89jobrien/minibox/issues/13))
- Tier 1 quick wins (#10, #12) ([#10](/89jobrien/minibox/issues/10), [#12](/89jobrien/minibox/issues/12), [#10](/89jobrien/minibox/issues/10), [#12](/89jobrien/minibox/issues/12), [#7](/89jobrien/minibox/issues/7), [#8](/89jobrien/minibox/issues/8), [#9](/89jobrien/minibox/issues/9), [#13](/89jobrien/minibox/issues/13))

### Refactor

- Replace 8 boilerplate blocks in colima.rs with adapt\!
- Replace 8 boilerplate blocks in mocks.rs with adapt!
- Replace AsAny/Default boilerplate with adapt!/as_any! in native adapters
- Replace boilerplate in gke.rs with adapt!/as_any! macros
- Replace AsAny boilerplate in wsl.rs and docker_desktop.rs with as_any!
- Extract handler/state/server into daemonbox crate
- **daemonbox:** Use minibox_lib::wait_for_exit; add OwnedFd safety comment
- **daemonbox:** Gate nix on cfg(unix), add Windows stubs for stop/wait
- **daemonbox:** ServerListener + PeerCreds + generic run_server/handle_connection
- **daemonbox:** Use minibox_lib::wait_for_exit; add OwnedFd safety comment
- **mise:** Namespace tasks with all:/linux:/macos: prefixes
- **scripts:** Centralize logging in agent_log.py, add SHA-pinned output files
- Rename minibox-lib crate to linuxbox
- **daemonbox:** Replace inline network calls with NetworkLifecycle
- **cli:** Use minibox-client library for socket communication
- **e2e:** Extract DaemonFixture to shared helpers module
- Extract minibox-core crate from linuxbox
- **minibox-lib:** Pull_image accepts &ImageRef directly
- Move xtask into crates/ directory
- **macbox/vz:** Remove stale stub functions from bindings.rs
- **xtask:** Split main.rs into focused modules
- **bench:** Replace serde_json::Value with typed BenchReport structs in xtask ([#7](/89jobrien/minibox/issues/7))
- **cgroups:** Make cgroup_path field private, use accessor
- **handler:** Use ContainerState::as_str() for state comparisons
- **dashbox:** Hexagonal AutomationLogPort for Agents tab
- **domain:** Replace ExecConfig with pure ExecSpec; move channel fields to exec adapter
- **handler:** Replace dual-registry fields with RegistryRouter port
- **domain:** OCP fix BackendRootfsMetadata ([#106](/89jobrien/minibox/issues/106)), ISP split FilesystemProvider ([#105](/89jobrien/minibox/issues/105)) ([#106](/89jobrien/minibox/issues/106), [#105](/89jobrien/minibox/issues/105))
- **protocol:** Consolidate DaemonRequest into minibox-core ([#122](/89jobrien/minibox/issues/122)) ([#122](/89jobrien/minibox/issues/122))
- **protocol:** Consolidate DaemonRequest into minibox-core ([#122](/89jobrien/minibox/issues/122)) ([#122](/89jobrien/minibox/issues/122))
- **protocol:** Finalize single-source-of-truth for DaemonRequest/Response ([#128](/89jobrien/minibox/issues/128)) ([#128](/89jobrien/minibox/issues/128), [#122](/89jobrien/minibox/issues/122))
- **mbx:** Rename crates/mbx -> crates/minibox, crates/mbxctl -> crates/miniboxctl
- **xtask:** Delegate free functions to VmRunner; VmRunner is Phase B seam
- **minibox-core:** Consolidate DaemonRequest, add protocol snapshot tests ([#122](/89jobrien/minibox/issues/122), [#118](/89jobrien/minibox/issues/118))
- Extract linuxbox crate, make minibox a thin facade
- Rename minibox-cli → mbx, binary name mbx
- Extract linuxbox, minibox facade, rename cli to mbx
- **minibox-agent:** Wire AgentError through public API, trim deps ([#113](/89jobrien/minibox/issues/113), [#111](/89jobrien/minibox/issues/111), [#112](/89jobrien/minibox/issues/112))
- Preserve upstream error sources in AgentError ([#110](/89jobrien/minibox/issues/110)) ([#110](/89jobrien/minibox/issues/110))
- **mbx:** Extract shared test_helpers, add exec/events subprocess tests, disable mise.toml
- **minibox-core:** Extract workspace-aware preflight helpers, improve diagnostics (#98 #99) ([#98](/89jobrien/minibox/issues/98), [#99](/89jobrien/minibox/issues/99))
- **minibox:** Absorb linuxbox crate — move all content into crates/minibox

### Reverts

- Revert "feat: add as_any!, default_new!, adapt! macros to minibox-lib"
- Revert "Merge branch 'feat/minibox-agent-error'"

### Security

- Add specific ImageError variants for security rejections; align with tracing fields
- **dockerbox:** Enforce socket permissions + document auth model ([#48](/89jobrien/minibox/issues/48))

### Styling

- Cargo fmt --all
- Cargo fmt after T-arch merge (import ordering)
- Cargo fmt reformats across searchbox, zoektbox, dockerbox README

### Testing

- Fix daemon fixture child handling
- Add named unit tests for relative_path
- Add regression tests for tar root-entry skip
- Add regression tests for absolute symlink rewriting (busybox applet + cross-dir)
- Add macro contract tests for as_any!/default_new!/adapt! downcast behaviour
- Add unit tests for minibox-cli pure logic (truncate, socket_path)
- Add unit tests for OCI manifest parsing
- Move handler/conformance tests to daemonbox; add macOS CI job
- **minibox-lib:** Add property-based tests for protocol roundtrip and path validation
- **proptest:** DaemonState invariants — add/remove/list consistency
- **proptest:** Silence proptest warning + improve test name + add disk I/O note
- **proptest:** Handler input safety — stop/remove unknown IDs return Error, list always ContainerList
- **proptest:** Cgroup config bounds — memory < 4096 and cpu_weight out of range always rejected (Linux-gated)
- **xtask:** Wire daemonbox proptest_suite into test-property gate
- **daemonbox:** Add handler adapter swap tests covering each failure injection point
- **colima:** Add integration tests for Colima adapter suite with injected executors
- **proptest:** Add protocol codec edge cases and domain type validation properties
- **image:** Add property-based tests for digest verification and manifest parsing
- **phase3:** Add adapter failure injection tests (Task 13)
- **daemonbox:** Add daemon recovery and state resilience tests
- **mocks:** Add with_cleanup_failure() to MockNetwork
- **conformance:** Add NetworkProvider conformance tests
- **colima:** Add env var regression tests for colima_home/lima_home/limactl_command
- **colima:** Add manifest.json layer extraction regression tests
- **sandbox:** Add shell scenarios — stdout, stderr, exit codes, network isolation
- **sandbox:** Add filesystem, isolation, concurrent, and OOM scenarios
- **sandbox:** Add Python scenarios — script execution, JSON, exceptions, network
- **linuxbox:** Add domain type unit tests (21 cases)
- **linuxbox:** Add ImageStore unit tests (12 cases)
- **daemonbox:** Expand handler coverage (12 new cases)
- **linuxbox:** Add registry client unit tests
- Add registry wiremock tests, server coverage, and CLI subprocess tests
- Improve unit test coverage across handler, state, gke, and registry
- **handler:** Improve coverage from 57% → 85% line, 72% → 87% fn
- **agentbox:** Add domain type serialization tests
- Serialize e2e tests and replace fixed sleeps with polling
- **handler:** Add error path coverage for empty images and registry failures
- **server:** Exhaustive is_terminal_response variant coverage (F1)
- **client:** Socket path construction and env var override tests (F2)
- **mbxctl:** Security regression tests for auth and input validation (F3)
- **e2e:** Add DinD integration test — nested miniboxd pull and run
- Regression test for minibox run streaming protocol order
- **macbox/vz:** Smoke test for VzAdapter — boots VM, checks ListContainers
- Implement all 4 devloop recommendations
- **bench:** Contract test — stdout last line must be the JSON output path ([#15](/89jobrien/minibox/issues/15))
- **network:** Add ignored integration test for BridgeNetwork setup
- **conformance:** Add commit conformance tests
- **conformance:** Add build conformance tests
- **conformance:** Add push conformance tests
- **minibox-60,51:** Add regression tests for rootfs metadata and commit/build cycle
- Add isolation, lifecycle failure, and Colima conformance test suites
- **daemonbox:** Update handler/conformance tests to use RegistryRouter port ([#103](/89jobrien/minibox/issues/103))
- Add handler error-path and security regression tests (#116, #123) ([#116](/89jobrien/minibox/issues/116), [#123](/89jobrien/minibox/issues/123))
- Add handler error-path and security regression tests (#116, #123) ([#116](/89jobrien/minibox/issues/116), [#123](/89jobrien/minibox/issues/123))
- **daemonbox:** Add duplicate container name error-path test ([#129](/89jobrien/minibox/issues/129))
- **conformance:** Add Phase 4 error-path and robustness tests
- **daemonbox:** Expand backend-agnostic conformance suite with 5 lifecycle tests
- **daemonbox:** Add handler coverage for push, commit, build, exec — no-adapter + error + success paths
- **minibox:** Security regression tests for tar traversal, symlink escape, path validation, IpAllocator, NoopExecRuntime, and persistence semantics ([#123](/89jobrien/minibox/issues/123), [#134](/89jobrien/minibox/issues/134))
- **minibox:** Expand proptest arb_request/arb_response to cover all protocol variants
- **daemonbox:** Increase handler.rs coverage to 80% threshold
- **daemonbox:** Integration tests for native/gke/colima adapter paths ([#130](/89jobrien/minibox/issues/130))
- **daemonbox:** Integration tests for native/gke/colima adapter paths (merge feat/socket-naming)
- Add unit tests for AgentError conversions ([#109](/89jobrien/minibox/issues/109)) ([#109](/89jobrien/minibox/issues/109))
- **miniboxd:** Conformance and proptest suites
- **coverage:** Proptest + conformance + fuzz sweep across 7 crates
- **daemonbox:** Add error-path tests — raise handler.rs coverage toward 80%
- **daemonbox:** Add bridge/exec/persistence surface tests ([#134](/89jobrien/minibox/issues/134)) ([#134](/89jobrien/minibox/issues/134), [#134](/89jobrien/minibox/issues/134))
- **daemonbox:** Add bridge/exec/persistence surface tests ([#134](/89jobrien/minibox/issues/134)) ([#134](/89jobrien/minibox/issues/134))
- **security:** Regression tests for tar traversal, path validation, socket auth ([#123](/89jobrien/minibox/issues/123)) ([#123](/89jobrien/minibox/issues/123))
- **conformance:** Pause/resume handler conformance — 10 tests ([#142](/89jobrien/minibox/issues/142)) ([#142](/89jobrien/minibox/issues/142))

## 0.1.0 - 2026-03-17

### Bug Fixes

- Enable cgroup subtree controllers before writing limits
- Cgroup v2 delegation via supervisor leaf cgroup
- Add SAFETY comments to unsafe blocks, deepen cgroup cleanup
- Resolve all clippy warnings for CI
- Resolve Linux-only clippy warnings
- Collapse collapsible_if in handler.rs
- Move test module to end of filesystem.rs, fix unit struct defaults, fix e2e kill capture
- Narrow security clippy lints to suspicious group only
- Suppress dead_code on DaemonFixture fields/methods, fix needless borrow
- Cgroup_tests unused variable and needless borrow
- Switch reqwest to rustls-tls for static musl cross-compilation

### Documentation

- Add comprehensive security fixes summary
- Add comprehensive CLAUDE.md project documentation
- Remove emojis from documentation
- Comprehensive README update reflecting hexagonal architecture
- Add comprehensive test results and validation report
- Add Zombienet-SDK architectural pattern analysis
- Update README with comprehensive improvements
- Add GKE unprivileged adapter to README
- Trim Zombienet-SDK acknowledgment in README
- Add ops runtime plan
- Add ops runtime instructions
- Add usage guide
- Add VPS usage guide
- Doc cgroup debug findings
- Docs update cgroup findings and try log
- Docs record cgroup fix and success
- Update cgroup findings with root cause and fix
- Docs merge cgroup findings update
- Docs add benchmark design
- Add e2e test infrastructure design spec
- Add e2e test infrastructure implementation plan
- Normalize formatting across cgroup findings, ops plan, and e2e spec
- Note macOS test limitation in CLAUDE.md, gitignore .claude.local.md
- Improve CLAUDE.md with current test status, justfile, env vars, arch pattern
- Docs add benchmark usage
- Docs update benchmark plan
- Update TESTING.md with full test pyramid and just recipes
- Update CLAUDE.md with current test counts, adapter suites, fix stale paths

### Features

- Add cross-platform adapters for Windows and macOS
- Add networking, TTY, exec, logs, state traits + performance benchmarks
- Add Colima/Lima adapter for native macOS support
- Add GKE unprivileged adapter suite (proot, copy FS, no-op limiter)
- Add RuntimeCapabilities and capabilities() to ContainerRuntime trait
- Persist container state across daemon restarts
- Make CLI socket path configurable via MINIBOX_SOCKET_PATH env var
- Add preflight host capability probing module
- Add justfile task runner for test workflows
- Add cgroup v2 integration tests exercising ResourceLimiter trait
- Add daemon+CLI e2e tests with DaemonFixture harness

### Miscellaneous

- Fix clippy lints and add license declarations
- Add Justfile with sync, build, smoke, and test recipes
- Allow USAGE.md in gitignore
- Chore ignore .worktrees
- Rustfmt cleanup in miniboxd main.rs
- Chore ignore .worktrees
- Add CI, release, and integration workflows; fix fmt

### Other

- Initial commit: Docker-like container runtime in Rust
- Add systemd unit for miniboxd
- Add tmpfiles config for runtime socket dir
- Add install script for systemd setup
- Install minibox CLI with systemd setup
- Add systemd slice and allow safe absolute symlinks
- Delegate cgroup controllers via systemd
- Remove unsupported DelegateControllers
- Systemd enable DelegateSubgroup for miniboxd
- Systemd point cgroup root at delegated subgroup
- Bench add skeleton
- Bench add report schema
- Bench add stats helper
- Bench add cli config
- Bench add command runner
- Bench add suites
- Bench add report writers
- Bench add dry-run and main
- Bench fix suite selection and reporting
- Bench skip stats on failed runs
- Add e2e/integration runners and configurable image base

### Performance

- Add cross-platform build support and validate trait overhead

### Refactor

- Add hexagonal architecture domain layer (Phase 1/5)
- Add infrastructure adapters (Phase 2/5)
- Add dependency injection to handlers (Phase 3/5)
- Phase 5/5 - Add comprehensive unit tests with mock implementations
- Adopt Dyn type aliases and structured DomainError variants from Zombienet patterns
- Replace runtime cfg gate with compile_error! for Linux-only enforcement
- Extract miniboxd lib crate, modernize format strings, fix review issues

### Security

- Fix critical vulnerabilities (CVSS 7.5-9.8)
- Implement high-priority hardening measures
- Implement comprehensive security framework (P1)

### Testing

- Add comprehensive integration tests with real infrastructure
- Add cross-platform conformance test suite
- Add security-critical path validation and tar extraction tests

[unreleased]: https://github.com/89jobrien/minibox/compare/v0.34.1...HEAD
[0.34.1]: https://github.com/89jobrien/minibox/compare/v0.34.0...v0.34.1
[0.34.0]: https://github.com/89jobrien/minibox/compare/v0.33.0...v0.34.0
[0.33.0]: https://github.com/89jobrien/minibox/compare/v0.32.0...v0.33.0
[0.32.0]: https://github.com/89jobrien/minibox/compare/v0.31.0...v0.32.0
[0.31.0]: https://github.com/89jobrien/minibox/compare/v0.30.0...v0.31.0
[0.30.0]: https://github.com/89jobrien/minibox/compare/v0.24.0...v0.30.0
[0.24.0]: https://github.com/89jobrien/minibox/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/89jobrien/minibox/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/89jobrien/minibox/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/89jobrien/minibox/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/89jobrien/minibox/compare/v0.1.0...v0.20.0

<!-- generated by git-cliff -->
