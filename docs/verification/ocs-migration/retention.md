# Migration work and retained artifacts — 3 December 2026

This supplements the historical IFC-preparation retention report; it does not
change the status of an interrupted or still-open check into a pass.

The active core worktree is `Open BIM Drawing/.worktrees/first-floor-plan`,
branch `codex/ocs-projection-preview`, with core PR #5 open. The consumer is
`Open BIM Drawing/.worktrees/first-floor-plan-consumers/ocs`, branch
`codex/use-open-bim-drawing`, based on OCS e766db75. Its mandatory library pins
are ebd7900cfc43a042a75a3447d309b2c12f3a895a. Retain the core topic commits
while that dependency is used, including after any squash/rebase merge.

Keep the existing OCS `target`: its cold native component compilation took
72m14s and is reused for the focused compatibility and host integration gates.
Keep the existing core `target` for ongoing library/PR work. No alternate target
directory or feature variant was introduced by this migration.

The static viewer on port 8792 serves the accepted prototype's `ocs/dist-warnings`.
Its source checkpoint is the local `codex/shared-projection-preview` b81c9602d;
it is not a build of the final production migration. Keep that checkpoint,
served assets and the previously qualified rollback output during review.
The server does not itself need compiler caches; the pending integration work
is the separate reason for retaining those caches.

Keep the OCS reference branch `codex/shared-floor-plan-reference` f50150bf4
until comparison/integration is settled. Keep the Suite reference checkout
50bae3d and its unique evaluation helper; its old broad qualification remains
open. Keep local core `feat/first-floor-plan` fba669c and the original design
checkout `docs/projection-input-design` 857202a pending integration. Untracked
`outputs/` conversation explainers are unique material, not disposable caches.

The original OCS exporter was temporary test-only source. After its successful
export and confirmed drain, its three exact checked files were removed. The
golden retains ten synthetic cases, full endpoint bits, layers, handles and
source XDATA; `legacy-export.json` retains original-source and receipt evidence.
No user's IFC model was copied into either repository.

Other owners' checkouts were inspected read-only and retained:

- IFCCAD `.worktrees/ocs-ifc2plan`, d550d12cc, has unique uncommitted source.
- IFCCAD `.worktrees/xref-clip-studio`, 733a1cc36, has active source/build work.
- IFCCAD `.worktrees/xref-placement-studio`, branch
  `shared-file-sources-studio`, e9eade008, is clean; its integration/replacement
  and dependency/PR requirements have not been established. A search finding
  no matching PR is not proof of integration or obsolescence.
- The IFCCAD library root and its native worktree are separate from those OCS
  checkouts; their commits/cache cannot be substituted for an OCS test result.

No other owner's branch/worktree, remote ref or build output was removed.
None of the retained own task branches is classified obsolete while its PR,
dependency pin, live review runtime or unique material still needs it.

## 4 December update

The audit was repeated after resumption. OCS PR #4146 now has the test-only
iced API and simulator-scope corrections at 0e7faabcd4aad019db0a32d39609c2e0933908ff. Production
code and the two ebd7900 library pins are unchanged.

Two superseded own local refs were removed after checking ancestry, registered
worktrees, script/config pins, PRs and exact remote heads:

- Core `feat/first-floor-plan`, fba669c, is contained in the active core topic.
- OCS `codex/shared-floor-plan-reference`, f50150bf4, is contained in both the
  active migration and the retained live-viewer prototype.

Both removals were verified; the original commits remain reachable. Historical
reports above describe the earlier retention decision, superseded by this update.
No worktree, compiler cache, prototype branch or remote ref was deleted.

The other owner's IFCCAD `xformop-experiment` branch at 380b8a34 has two commits
not contained in main, including cbfeefed. It has no registered worktree; its
unique commits and unverified PR/pin requirements prevent classifying it as
obsolete. The IFCCAD library root also contains unique modified documentation
and untracked cadcodec material. All remain untouched, as do the other OCS
worktrees listed above.

The old local native/worker sessions ended without completion receipts. The
coordinator safely archived the exact stale normal owner on 4 December and
verified fresh runner admission/release; this does not establish a historical
test pass. Keep the existing native cache for the active unmerged OCS PR and
review feedback. Fresh full Windows/Linux PR CI supplies native qualification;
the interrupted local root build is not duplicated. The separate release-worker
check was actually rerun and passed. Free C: space observed during this audit
was approximately 429.7 GiB; no storage recovery was needed.

## Shared-core main integration

The user requested integrating the shared core independently of the remaining
OCS UI/runtime gates. Use a regular GitHub merge commit so the tested ebd7900
consumer pin remains in main's ancestry. Preserve the current source worktree
and its topic branch while the OCS migration, local UI check, private receipts
and unique untracked visualization files still use it. No compiler cache is
made obsolete by this integration.

The pre-merge audit found core remote main at 607cf44 and the topic at e1e15e9.
The OCS migration worktree is clean at 0e7faabcd; its local prototype b81c9602d
still belongs to the accepted viewer. Upstream OCS main has advanced to
539a3319e, independently of this core integration. Its old local main and other
tasks' retained refs have not been deleted or classified as obsolete.

Integration completed through GitHub merge 8d8dea377dda3acf1618acf6146499e5b8de4477.
Local and remote main were synchronized, and ebd7900 ancestry was verified.
The first-floor-plan worktree now checks out main; unique untracked outputs and
private verification receipts remain there. The former core topic is fully
integrated; it is retained as a review reference during OCS adoption, not to
keep the dependency pin reachable. It may be removed without losing that pin.
OCS source remains clean on codex/use-open-bim-drawing at 0e7faabcd, with its
fork branch still present. The prototype ref/runtime and native/WASM caches
remain for the open OCS PR and potential review fixes. The focused UI job has
finished with exit 0 and confirmed drain; no own build remains active.

## Local main workflow and completed PR cleanup — 4 December 2026

At the user's request, local integration and pushing main is now the default;
new task branches have no codex/ prefix. Existing upstream OCS PR #4146 keeps
its source branch until merge. The agreement is recorded in AGENTS.md.

Documentation PR #6 was integrated locally by e6ac0b09b6fc8988494cc96fa770327e8acbc618,
and PR #13 by cd84147699d21019359124c1e24fcb6250d5dd4e. After pushing main,
GitHub independently reported both PRs closed/merged. Both former task refs
were then removed locally and remotely and their absence verified:
codex/ocs-migration-verification (23a2e05) and
codex/ifclite-contour-evaluation-plan (4173729). The earlier merged core topic
codex/ocs-projection-preview (c7c3b27) had already been removed. All these
commits, including the consumer's tested ebd7900 pin, remain reachable on main.

The merged changes affect only AGENTS.md and documentation/evidence. Rust
sources, Cargo manifests and lockfile are unchanged from 8d8dea3. Documentation
diff checks and the three successful/drained native/worker/UI receipts were
checked; no redundant compiler run was needed.

The current worktree stays on main with unique untracked outputs and private
receipts retained. The clean root checkout stays on docs/projection-input-design
at 857202a, with two non-ancestor policy commits (857202a and 4caef68); that
checked-out branch was not part of either PR cleanup. OCS's clean migration
worktree/branch 0e7faabcd and prototype b81c9602d, plus existing native/WASM and
core caches, remain for the open OCS adoption PR and review feedback. The Suite
reference still contains unique evaluation changes. No other task's worktree,
source, runtime or cache was deleted.
