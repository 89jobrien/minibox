# Handoff — minibox (20261223.132739)

**Branch:** develop | **Build:** clean | **Tests:** passing: minibox-core 412, minibox 361 (+1 skipped), xtask 370, macbox 59; cargo xtask verify green at 4c6a7afa

## Items

| ID | P | Status | Title |
|---|---|---|---|
| dependabot-vuln-triage | P0 | open | triage-remaining-dependabot-vulnerabilities |
| gh-492 | P2 | pending | feat-security---apply-a-default-capability-drop-policy |
| gh-493 | P2 | pending | feat-security---add-user-namespaces-and-rootless-support |
| gh-494 | P2 | pending | feat-security---add-general-seccomp-workload-profiles |
| gh-495 | P2 | pending | feat-security---add-end-to-end-isolation-regressions |
| gh-497 | P2 | pending | feat-runtime---prove-control-plane-responsiveness-under-load |
| gh-499 | P2 | pending | feat-bench---benchmark-gke-proot-and-copy-filesystem |
| gh-501 | P2 | pending | feat-context---define-support-tier-graduation-thresholds |
| gh-503 | P2 | pending | feat-capabilities---report-operational-platform-support |
| gh-504 | P2 | pending | feat-mcp---complete-the-agent-control-surface |
| gh-505 | P2 | pending | feat-policy---unify-policy-across-control-surfaces |
| gh-506 | P2 | pending | feat-audit---persist-structured-agent-mutation-records |
| gh-508 | P2 | pending | feat-mac---support-exec-and-historical-logs |
| gh-509 | P2 | pending | feat-xtask---generate-dispatch-from-a-typed-registry |
| gh-511 | P2 | pending | feat-fuzz---discover-targets-and-normalize-corpus-paths |
| gh-513 | P2 | pending | feat-events---share-colima-event-and-metrics-infrastructure |
| gh-514 | P2 | pending | feat-cni---package-plugins-and-define-operational-rollout |
| gh-515 | P2 | pending | feat-mbx---expose-image-list--build--and-push-commands |
| gh-517 | P2 | pending | feat-checkpoint---replace-the-production-no-op-adapter |
| gh-518 | P2 | pending | fix-crux---align-handler-inputs-with-daemon-protocol |
| iso-colima-profile | P2 | pending | feat-colima---enforce-or-reject-isolation-profiles |
| iso-gke-profile | P2 | pending | feat-gke---enforce-or-reject-isolation-profiles |
| iso-krun-profile | P2 | pending | feat-krun---enforce-or-reject-isolation-profiles |
| iso-native-standard-v1 | P2 | pending | feat-security---integrate-native-standard-v1-enforcement |
| iso-profile-admission | P2 | pending | feat-policy---compile-and-authorize-isolation-profiles |
| iso-profile-conformance | P2 | pending | test-security---add-isolation-profile-conformance-suite |
| iso-profile-docs | P2 | pending | docs-security---document-isolation-profiles-and-migration |
| iso-profile-protocol | P2 | pending | feat-protocol---carry-isolation-profile-requests |
| iso-profile-runtime-port | P2 | pending | feat-runtime---add-isolation-plan-and-evidence-port |
| iso-profile-selection | P2 | pending | feat-runtime---select-adapters-by-isolation-profile-support |
| iso-smolvm-profile | P2 | pending | feat-smolvm---enforce-or-reject-isolation-profiles |
| iso-vz-profile | P2 | pending | feat-vz---enforce-or-reject-isolation-profiles |
| iso-winbox-profile | P2 | pending | feat-winbox---define-standard-v1-equivalent-or-rejection |
| register-signing-key-required-signatures | P2 | open | register-signing-key-and-require-signatures |
| investigate-promote-job-skip | P2 | open | investigate-merge-promote-job-skip |
| release-branch-auto-delete | P2 | open | decide-release-branch-auto-delete |
| land-open-prs | P2 | open | land-open-pull-requests |
| restore-selfhosted-runner | P1 | blocked | restore-selfhosted-minibox-runner |
| gh-473 | P2 | blocked | feat-xtask---squash-chain-branches-during-promotion |
| gh-496 | P2 | blocked | feat-context---validate-readiness-claims-with-evidence |
| gh-507 | P2 | blocked | feat-oci---stabilize-push--commit--and-build |

## Log

- 20261223.132739: Triage sweep and P1/P2 fixes: closed 9 already-resolved issues (#520 #522 #523 #525 #528 #529 #553 #554 #571); landed #525 run cleanup, #526 UID-range pool, and #590 durable atomic writes; refreshed derived docs; opened PRs #629 (#116 CI gates), #630 (#590), #631 (#524), and #632 (#521). [8752bb67, ebf7aced, 468fc94f, 5a1d47de, 70a3b90d, a1ebf424, 4c6a7afa, 16e3c70e, 163b3845, 0aabaef8, d70c93ea, c9c03d27]
- 20261216.220753: Ran doob handoff sync linking 36 HANDOFF items; captured pending items as doob todos; closed duplicate GitHub issues #608-610 in favor of originals #507/#496/#473 and remapped doob gh-sync state to the originals.
- 20261214.124119: Completed remote promotion to main (PRs #611/#612/#613/#614) and enabled sha_pinning_required; aligned labels, milestones, git-cliff, and issue templates; fixed five pre-existing CI gate failures on develop. [8162e3d5, 3598d2d3, f95303f2, 3c2046a5, dba7b611, fbed757d, d53dc45a, 45151623, f21b403d, 3de817cf, 9485000b, 3bd75db4]
- 20261212.003915: Added minibox-decision clippy fixes; local taskit flow checks passed; remote promotion remains blocked. [7057f420, cd784b97, 607b59fa, e93f826f, f9370e72, 6a9be8ec]
- 20261114.043721: done=114 running=0 pending=32 blocked=3
