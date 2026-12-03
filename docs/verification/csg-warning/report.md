# Explicit CSG warnings in the OCS evaluation viewer

The default `load_ifc` remains strict. The new explicit
`load_ifc_with_csg_policy(..., IfcCsgFailurePolicy::Warn)` retains backend-returned
meshes and emits CSG summary/affected-object diagnostics. It does not repair CSG.
Invalid STEP, units, refused inputs and malformed buffers remain errors. The
preparation revision includes the policy; the source revision remains unchanged.

The opt-in OCS bridge selects Warn. The dialog shows a localized short warning
with a bounded status area, keeps Generate available after valid selection, and
preserves the warning when reopening the previous import. Detailed diagnostics
remain in logs/history. Ordinary successful opening statistics are informational.

Validation observed on 3 December 2026:

- Reader RED: policy relaxation, geometry-loss classification and preparation
  revision tests failed before implementation; existing tests passed.
- Complete reader suite: exit0, admitted and drained (reader-green.json).
- External SampleHouse test:1passed,0failed. Strict rejection maintained; Warn
  retained object2327 and produced nonempty projected segments.
- Clippy all reader targets with -D warnings: exit0, admitted and drained.
- Python installer suite:21passed. Formatter and diff whitespace checks passed.
- Fresh independent review: no Critical/Important findings. Minor informational
  logging level corrected before the web build.
- Full actual WASM/Trunk build: exit0, authoritative Job drain confirmed. Main Cargo74m36s; release worker19m56s. The shared runner used solo/compiler1 with the justified16GiB estimate. These are build observations, not a benchmark.
- Hidden browser: SampleHouse short Dutch warning fully visible, storey selection enables generation,2664 CAD lines drawn. Command history identifies CSG failure on2327; a selected IFCWALL line has the matching visible GlobalId prefix. Warning and selection survive reopening.
- Clean two-walls input: warning clears, generation produces8lines; selected IFC-CUT line has source IFCWALL/two-walls.ifc and coordinates(-100,-2000,0) to(-100,2000,0)mm. No captured console errors. See browser.json.
- Selected production-source hashes remained unchanged across build and qualification. Full candidate qualified on8793, then the exact owned old8792 server was replaced. HTTP200 references the qualified new WASM asset and retains COOP/COEP/no-store headers. Temporary QA server/tab closed.

SampleHouse was not copied into the repository. User-local input SHA256:
7606dc4e96b538d6fe7f2fa76655f26186d64d0226f8a10fbc141b9f2cd6cbfe.

The native UI simulator and native OCS CAD external test are authored but OPEN,
unexecuted. Actual delivered-target browser qualification replaces a duplicate
cold native UI graph for this evaluation; no production/native integration claim.
Old broad OCS/Suite gates remain separately OPEN. No default consumer switch,
publishing, geometry repair, or Suite modification is part of this patch.

Worktrees and compiler outputs are retained for viewer development and review.
The qualified dist-warnings/app is now served on8792. The old dist-prepared
server is stopped; that bundle is retained as rollback material for user review.
No Cargo clean or cache deletion was performed.
Source resides in Open BIM Drawing/.worktrees/first-floor-plan, with consumers
in the sibling first-floor-plan-consumers folder. The obsolete .codex junction
is gone; chat cwd is confirmed project-local.
Remote audit was checked live via git ls-remote, not just stale tracking refs.
Drawing and OCS have no matching remote task refs. Suite has the other-task refs
listed with exact commits in remote-task-refs.json. These are retained: current
PR/squash/rebase integration, unique material and dependency pin status are not
established, and no authorization was given to remove other tasks' refs. They
are audit candidates, not verified obsolete branches. The task's local source
branches and consumer patches remain active/unintegrated and are not cleanup
candidates. Prior IFCCAD dirty worktree blockers remain in the earlier retention
report; no compiler-cache or source-worktree cleanup was performed in this patch.

Retained active build locations: this worktree/target for reader regressions and
API review; first-floor-plan-consumers/ocs/target for incremental development of
the now working viewer (original dev-WASM plus release-worker pipeline, including
host build dependencies). The current dist-warnings is the live runtime.
The old dist-prepared is a short-term rollback bundle pending user review.
first-floor-plan-consumers/suite/target and its unique helper patch remain for
the separately OPEN original consumer qualification, as recorded in the previous
retention report. Shared Cargo registry/git sources and the existing OCS web
tool versions remain dependency/tool pins. None is copied into an archive.
Untracked outputs/ explainers are unique earlier material and remain untouched.

This verification used the original monolithic Trunk invocation before the new
OCS step route was required. Future necessary OCS builds must use the installed
ocs_web_chain.py run outside the slot; read the build-slot README's Inspected OCS
app/worker chain section. Do not rebuild merely to exercise that new route.
