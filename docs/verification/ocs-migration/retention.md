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
