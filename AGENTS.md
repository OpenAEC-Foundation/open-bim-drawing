# Working directories

Keep task worktrees inside this repository's `.worktrees/<task>` directory.
Do not place project source checkouts in the user's `.codex/worktrees` directory.
Reuse or relocate an existing task worktree rather than creating duplicate work.
Keep task-owned evaluation consumer checkouts under `.worktrees/<task>-consumers`.

# V4 follow-up: workspace cleanup

- After the V4 OCS implementation and the user's acceptance of its development
  version, perform the agreed workspace cleanup and remind the user at that
  milestone. Do not relocate active sources during qualification.
- Preserve as much of the existing OCS build cache as possible. Source-path
  changes can invalidate Cargo fingerprints; do not move or clear the active
  consumer checkout/target just to improve directory names.
- Use names matching the active task for future core worktrees; do not keep
  reusing a historic task name for unrelated work. Remove obsolete task
  worktrees/branches after integration and the existing uniqueness/pin checks.
- The current audit and selected Suite source delta are recorded in
  `outputs/workspace-organization/` in the first-floor-plan worktree.
  Preserve unique source and selected verification/user fixtures before cleanup.
  A reminder is not permission to delete other tasks' or user-owned material.

# Branches, pull requests and cleanup

- Use descriptive task branch names **without `codex/`** for new work.
- For this repository, the default is to work on a task branch, review the diff,
  run the appropriate checks, merge locally into `main`, and push `main`.
  A PR is optional: use one for requested independent review, collaboration or
  a substantial contract change that should be discussed before integration.
  Do not automatically create a PR for every fix, document or agreed task.
- This default does not authorize merging contributions into other maintainers'
  repositories. OCS contributions still use upstream PRs and maintainer review.
- The user chose to keep existing open PR source names until merge rather than
  close/recreate PRs just to rename branches. OCS #4146 currently retains that
  exception. This is not permission to create new `codex/` branches.
- After a task PR merges, audit and remove its obsolete task branches locally
  and remotely. Check actual integration (including squash/rebase), unique
  material, active worktrees, open PRs, script references and dependency pins
  before deletion. A merged PR is not enough if another dependency still needs
  otherwise-unreachable commits.
- Own cleanup includes all task-used repositories/forks. Preserve other tasks'
  work; report their leftovers and blockers, and delete them only with explicit
  authorization. Never force-remove a worktree containing unique material.
- Audit worktrees/branches at resumption, after integration and before completion.
  State concrete reasons for retained sources, runtimes and compiler caches.
- Consumer dependencies should pin an immutable tested commit reachable from
  main, rather than a disposable task branch or floating main. A normal merge
  can preserve that ancestry; check pins before squash/rebase or ref cleanup.
- `main` is protected against force-pushes and deletion, including by admins.
  Ordinary pushes of locally reviewed/tested merges remain allowed; this rule
  does not require pull requests or GitHub status checks.

# Shared Windows build coordination

- Route every finite CPU/RAM-heavy command, including Cargo checks/tests that
  compile, through `C:/Users/bjorn/.codex/tools/build-slot/build_slot.py`.
  Necessary work uses `--wait-seconds 3600` from the first request.
- Read the installed `C:/Users/bjorn/.codex/tools/build-slot/README.md` for current
  policy and supported chain/OCS adapters. Keep the shared state and CPU/RAM
  limits; never bypass the runner, edit live queue/lock metadata or stop peers.
- Keep compiler policy, estimates, profiles, features, targets and caches honest.
  A serial memory measurement is not a two-compiler-job estimate. Preserve
  running/queued commands when policy changes; do not cancel/requeue for it.
- Reuse valid unchanged-source checks. Choose the smallest sufficient gate;
  do not rebuild OCS/Suite for each core experiment or documentation change.
  Core fixtures and an independent DXF preview are earlier checks, not a
  replacement for actual consumer integration qualification.
- BUSY means a required check remains open; recovery_required is escalated to
  the authorized build coordinator. Keep indefinite preview servers outside
  the slot. Apply the user's computer-wide build/storage instructions as well.

# OCS cache reuse: check the selected feature graph first

- Before a NEW heavy OCS component/integration compilation, compare its selected
  dependency features with the intended desktop build and the relevant existing
  cache. A matching source revision, compiler, profile or target directory alone
  does not prove that a dependency's compiled unit is reusable.
- Use lightweight metadata inspection, such as targeted `cargo tree -e features`
  queries and the relevant completed fingerprints, before queueing. Do not start
  a cold build to discover the graph. Inspect the cache layout actually used by
  the current Cargo; old `target/debug/.fingerprint` entries can coexist with
  newer `target/debug/build/<package>/<unit>/fingerprint` entries.
- Known incident on 10 December 2026: selecting only `ocs_io` omitted
  `smallvec/serde`, which the full app enables through `printpdf`. That changed
  `spade` and forced a different `solidcore-kernel` unit, despite unchanged
  Solidcore source, compiler and optimization flags. Preserve this distinction
  when explaining cache misses; do not attribute them to source changes without
  evidence.
- For the IFC host/application milestone, prefer one necessary selection such as
  `cargo test -p ocs_io -p OpenCADStudio --lib ifc_ --locked --timings` when it
  exercises the required tests and retains the app's dependency-feature context.
  Verify the actual filters and graph; this is not a universal fixed command.
- Keep genuinely headless `ocs_ifc` tests standalone for fast earlier feedback.
  Do not pull in the app merely to run them.
- Do not hardcode extra production features, change profiles, clear caches,
  create another target directory, or run an extra benchmark just to force a
  cache match. Retain all required tests and normal runner/memory policies.
  Already running or queued commands finish with their frozen inputs.
- Record the chosen graph/build route and any expected heavy cache miss before
  starting. Group the necessary heavy integration checks with app qualification
  rather than accidentally compiling multiple feature variants.

# Choosing local builds or CI artifacts

- Choose the build route per change and required acceptance check. Neither local
  compilation nor GitHub Actions is the default for every feature. Consider the
  affected core/adapter/UI, target and platform, usable existing artifacts, warm
  local caches, CI queue/build/download time and load on the user's computer.
- Use focused local tests for short feedback where appropriate. Reuse a matching
  CI application or complete web bundle for runtime/browser testing when that
  avoids duplicate heavy work; prefer a warm local build or local debugging when
  it better serves the change. Briefly record the reason before a heavy build.
- Inspect what the workflow actually executes. `cargo check` is not an executable
  or a complete app/worker bundle, and green CI is not evidence that an untested
  browser interaction works.
- Verify the artifact's exact source revision (including any synthetic merge),
  dependency pins, target, features and profile. A web artifact must contain the
  matching app, worker and required assets. Record which artifact was tested;
  do not present an older artifact as qualification of newer source.
- Serve the artifact with the required headers and run the relevant real
  integration flows. Focused core/adapter tests remain the first checks; browser
  acceptance is grouped around relevant web changes or integration milestones,
  rather than requiring a full local app rebuild for every core edit.
- If no suitable artifact is available, consider a scoped CI-artifact workflow
  improvement through the owning repository's normal contribution process.
  Local builds remain appropriate for unavailable variants and specific local
  debugging; record the reason and retain the shared build runner rules.
- This assessment does not cancel or retune an already running/queued build.
  Let existing work finish under its frozen source, configuration and policy.

# Development viewers

- Never open a project development viewer visibly in the Codex/ChatGPT side panel.
  Browser verification is background-only with the panel hidden.
- When asked to start/restart a viewer, start/check the local server as needed
  and reply with only its clickable URL; the user opens their own browser.
- Preserve the last accepted served output while qualifying a new candidate.
  An older prototype viewer is not evidence that a later source revision was
  browser-tested.

# Project boundary and contracts

- `bim-drawing` is a format-independent headless geometry/projection library.
  Keep the borrowed evaluated-model API; do not turn it into an all-encompassing
  IFC/IFCX model or require a CAD document, UI, JavaScript runtime or edit history.
- `bim-drawing-ifc` owns IFC admission, IFClite preparation, metadata and selection.
  Prepare geometry once; vary view parameters afterward. Existing range selection
  excludes whole prepared objects conservatively; it is not selective tessellation.
- Consumers own CAD materialization/units/layers, document persistence, dimensions,
  persistent handles, editing, synchronization UI, undo and conflict decisions.
  Reusable geometric comparison or drawing-policy contracts may live here without
  importing consumer application dependencies.
- Source identity, source revision, object occurrence and projection-result identity
  are distinct. Dense table/triangle/segment indices and snapshot-local identities
  are not persistent correspondence keys. A GlobalId identifies an object, not
  every generated line. Preserve source/instance scope and ambiguous-ID diagnostics.
- Preserve multi-contributor attribution over each emitted span. Do not lose other
  contributors merely to choose a layer/style or collapse overlapping geometry.
- Distinguish source geometry, cut regions, projected-area footprints and visible
  drawing segments. A closed footprint does not prove a solid or closed section.
  Ring order or a bounding depth range does not supply per-point depth/support.
- Geometric consolidation and architectural join rules are separate. Do not silently
  join objects, close real gaps, fill openings, repair open shells or discard valid
  small features. Any inference/cleanup policy needs explicit tolerances and status.
- Incomplete/filtered/hidden output is not proof of source deletion. Failed projection
  or uncertain correspondence must not overwrite the last accepted consumer state
  or silently redirect an attachment to another object.
- Keep package/API versions, output/storage-contract versions, generation semantics
  and future comparison-policy versions separate. Version tags do not establish
  geometric continuity by themselves.
- Persisted `OcsLegacyV1` is deliberately frozen. Do not change it, silently upgrade
  old XREFs, or promise its removal after a few releases without a supported
  migration or explicit end-of-support decision.
- Prefer optional, justified contract extensions over mandatory new payloads.
  New contour attribution, support depth, cut-region output or source features
  require their own defined semantics and consumer qualification.

# Research, plans and verification

- A request for research, issues or an implementation plan is not a request to
  implement it or change the production backend. Clearly distinguish proposed
  types, inspected source/tests and actual executed results.
- The current production slice is downward line projection. Optional derivation
  types exist, but retained-evidence requests are not implemented. Do not claim
  automatic continuity, regions, arbitrary sections or editable-view synchronization
  merely because a design/issue describes them.
- Keep provenance/license notices when reusing external code. Prefer calling an
  existing qualified dependency to copying its implementation; a port needs an
  explicit applicable licensing route, not a replacement copyright header.
- Compare against independently specified coverage, attribution and geometry;
  current line counts/order and generated handles are not universal quality oracles.
  Use the architectural junction examples, negative cases and continuity scenarios.
- State versions and source revisions. Do not infer fork/upstream equivalence from
  package version numbers. Source inspection is not a benchmark or a passed test.
- Record unrelated upstream CI failures accurately; do not call a full gate green
  because focused IFC checks passed, or expand the migration with unrelated fixes
  unless requested. Previously identified unrelated OCS failures were left outside
  the adoption PR at the user's request.

# Current follow-up routes

- 7 December implementation: `compare_views` provides the bounded
  `unchanged-visible-line/1` policy; explicit `ObjectScopedV3` provides #1's
  object-scoped adjacency. Default SharedV2 and frozen V1/V2 remain unchanged.
  These core APIs do not themselves implement CAD attachment migration.
  OCS adoption is tracked in upstream draft PR #4380; consult its actual
  qualification status and `docs/verification/bounded-continuity/report.md`.
  Do not repeat old-pin results as proof of a newer consumer dependency graph.
- Issues #1–#3: adjacency, silhouettes and ambiguous topology.
- #7: generic line/feature correspondence; #8: architectural quality fixtures;
  #9: explicit overlap/junction drawing rules.
- #10 and `docs/superpowers/plans/2026-12-04-ifclite-contour-evaluation.md`:
  bounded test-only evaluation of the existing IFClite Rust contour helper.
  No production input/output contract change is included in that experiment.
- #11: optional attributed cut regions; #12: visibility and self-occlusion.
- #14: source-linked editable generated views, local-edit reconciliation and
  format-neutral persistence. It is separate from #7 and is not an implemented
  OCS feature. DWG/DXF are legitimate persistence targets; IFCCAD is not a
  prerequisite, and every format needs its own qualified mapping/roundtrip.
- Read the relevant design and actual issue state before starting follow-up work;
  this route list describes the state agreed on 4 December 2026, not completion.


## Current projection follow-up (10 December 2026)

- `ProjectionProfile::Current` replaces the production `ObjectScopedV3` selector.
  It reports downward-plan/4, output contract2, direct mesh silhouettes and
  same-point triangle-grid visibility. Frozen V1/V2 and the SharedV2 default remain.
- Do not retain/reintroduce a frozen V3 algorithm for compatibility. Saved V3
  comparison snapshots remain supported; compare stored old geometry with new
  output under explicit qualified pairs instead of regenerating the old algorithm.
- Read docs/verification/visibility-silhouettes/report.md for actual gates and
  remaining bounded visibility/topology limitations. Partial topology output
  must not automatically replace an accepted XREF baseline.
- Core qualification is distinct from consumer adoption. The new OCS integration
  waits for the planned visual review; old accepted OCS results do not qualify
  the new core pin/API/storage contract. Suite still waits for its modular baseline.
