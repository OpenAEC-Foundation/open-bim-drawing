# Bounded comparison and OCS XREF transition implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan inline, task by task, with one fresh whole-change review before integration. Steps use checkbox (`- [ ]`) syntax for tracking. The user has requested a plan, not execution yet.

**Goal:** Reuse OCS source handles for unchanged, uniquely corresponding visible
strokes across IFC/projection revisions, including saved-file recovery, before
enabling production object-scoped adjacency (#1).

**Architecture:** Add an independent, format-neutral comparer and compact
comparison view to `bim-drawing`. OCS captures its final CAD strokes, persists a
snapshot with source handles, resolves supported anchors, and transactionally
reconciles reloads. Bootstrap old v2 files once through frozen SharedV2; v1 stays
frozen. Implement #1 only in a subsequent qualified generation profile.

**Tech Stack:** Rust, Cargo, existing OCS CAD/XRecord codecs and serde_json;
headless fixtures, DWG/DXF persistence tests, existing OCS integration routes.

**Spec:** [Bounded visible-line comparison and OCS XREF transition](../specs/2026-12-07-bounded-xref-continuity-design.md).
The [roadmap compatibility review](../specs/2026-12-07-continuity-roadmap-audit.md)
defines future-change negative cases and the #19 preparation/bootstrap constraint;
it does not add their production capabilities to this implementation slice.

**Approved delivery update, 7 December:** the user chose transition plus #1 in
one OCS PR/integration round. Execute Tasks 1-6 first with focused tests, then #1
as independently tested core commits, then the combined final consumer gates and
one PR. No intermediate upstream merge is required; #2 and later issues stay out.

## Global constraints

- First slice: unique one-to-one unchanged whole visible lines, not moved lines,
  splits/merges, physical IFC-edge identity or general attachment transfer.
- Endpoint equality tolerance: 0.000001 metres; length must exceed twice this.
- Retain full contributor sets and stable source/occurrence scope; no group hash,
  basename, STEP ordinal, local output index or invocation ID as durable identity.
- Comparison snapshot contract 1 and policy `unchanged-visible-line/1` are
  separate from package versions, storage schema and generation semantics.
- Record the complete generation recipe. Supported snapshot-less v2 requires
  its old preparation/selection/materialization/key route, not merely SharedV2
  projection on current prepared geometry. Saved tracked snapshots avoid reruns.
- XRecord string chunks at most 240 UTF-8 bytes; decoded payload at most 64 MiB
  and 1,000,000 strokes. Prove the proposed transport before enabling it.
- No production geometry/profile/pin change in the initial comparison delivery.
  OcsLegacyV1 and existing v2 interpretation remain frozen.
- Heavy commands always use the shared runner with `--wait-seconds 3600`, honest
  estimates and the existing target/cache/profile/features. Reuse valid checks.
- Use one OCS upstream baseline per integration round. Remap old adoption paths;
  never keep rebasing the consumer while qualifying this change. Suite waits.
- Core changes are reviewed/tested, merged locally to main and pushed. OCS changes
  require an upstream PR; do not merge on the maintainer's behalf. Pin core commits
  reachable from main, never disposable branches. Use no new `codex/` branches.

## Review focus

1. A v2 drawing opens after its IFC changed and no old geometry is cached: missing
   saved keys remain unresolved; current geometry is not claimed to be history
   (Tasks 4 and 6).
2. Two near-equal candidates cross tolerance buckets: both directions must be
   unique, with no greedy reassociation (Task 2).
3. OCS deduplication combines roles/contributors: compare final materialization,
   not a fabricated one-core-segment/one-CAD-line mapping (Task 3).
4. Endpoint reversal preserves the physical end a dimension refers to; unsupported
   anchor classes do not gain permission from handle reuse (Tasks 5 and 6).
5. Corrupt/missing snapshots, overlapping documents and undo after reload cannot
   mix a new handle map with old geometry or steal another XREF's state
   (Tasks 4, 5 and 6).

## Proposed interfaces and file ownership

These names/signatures are proposed, not existing APIs. The new comparison module
owns its types; do not grow the projection input model to carry old CAD state.

```rust
// crates/bim-drawing/src/compare/mod.rs
pub fn compare_views(
    previous: &ComparisonView,
    current: &ComparisonView,
    policy: &ComparisonPolicy,
) -> Result<CorrespondenceReport, ComparisonFailure>;
```

`ComparisonView` owns `result_id`, `context`, `lines` and qualification/status.
`ComparisonLine` owns ordered metre endpoints, role, full contributors and an
eligibility reason. `ComparisonContext` owns source snapshots, canonical world
plane/frame, preparation/selection/materialization policy identifiers and exact
configuration, generation stamp and coverage qualifications. Preserve source
revisions for audit without treating changes to them as a mismatch.
`ComparisonContributor` owns source-scoped object/occurrence, part and material
identities and derivation kind; missing/local identity cannot become persistent.

`ComparisonPolicy::unchanged_visible_v1()` sets the declared numerical tolerance
and an explicit SharedV2-to-SharedV2 semantics allowlist. Result types carry both
result IDs, policy version, `UnchangedLineMatch { previous: ComparisonLineIndex,
current: ComparisonLineIndex, orientation: EndpointOrientation,
endpoint_errors_metres: [f64; 2] }`, and reasons for each unmatched, ambiguous or
ineligible line. Indices are local to the specified comparison views, never handles.
`EndpointOrientation` is `Preserved` or `Reversed`. No split/move result is implied.

OCS-local interfaces (headless capture in `ocs_ifc`, host operations in the new
`ocs_io::io::xref::ifc_slice::continuity` module):

```rust
// ocs_ifc::comparison (public within the adapter API)
fn capture_view(input: &ProjectedCadSlice) -> Result<ComparisonView, ComparisonCaptureError>;
// ocs_io::io::xref::ifc_slice::continuity
fn read_snapshot(doc: &Document, block: Handle)
    -> Result<Option<SavedIfcXrefSnapshotV1>, ContinuityError>;
fn stage_reload(previous: &SavedIfcXrefSnapshotV1, next: ProjectedCadSlice)
    -> Result<StagedIfcReload, ContinuityError>;
fn stage_v2_upgrade(input: &FrozenIfcReloadInput)
    -> Result<StagedIfcReload, ContinuityError>;
fn commit_reload(doc: &mut Document, staged: StagedIfcReload)
    -> Result<ReloadSummary, ContinuityError>;
```

`ProjectedCadSlice` is the OCS result of projection plus final materialization,
with qualified per-span attribution, actual final endpoints and explicit context.
`SavedIfcXrefSnapshotV1` owns that neutral snapshot, block token/binding, handle
table, endpoint order, used/retired handles, last source digest and policy IDs.
`StagedIfcReload` owns replacement source entities, the new saved packet, accepted
anchor decisions and unresolved paths; `ReloadSummary` reports reused/new and
unresolved counts. `FrozenIfcReloadInput` owns immutable IFC bytes, their digest,
resolved source/view parameters and selected recipe IDs so bootstrap cannot race
an external file change. Old/target preparations may differ; reuse one prepared
model only when the recipes are qualified equivalent. It must not be just a
current model that makes historical v2 preparation impossible to reproduce.

### Task 1: Define and validate comparison snapshots

**Files:** Create `crates/bim-drawing/src/compare/{mod.rs,types.rs,validate.rs}`;
modify `crates/bim-drawing/src/lib.rs`; create
`crates/bim-drawing/tests/{comparison_contract.rs,support/comparison.rs}`.

**Consumes:** Existing identity, geometry, generation and coverage types from
`input.rs` and `output.rs`. **Produces:** The neutral types and validation used by
`compare_views`, without serde/CAD dependencies or changed projection fields.

- [ ] Write `reject_invalid_comparison_view` cases: NaN/Inf, invalid identity,
  missing contributor/source binding, duplicate persistent occurrence, invalid
  tolerance and unsupported snapshot version; assert typed failure, no matches.
- [ ] Run the focused contract target through the runner; expect failure because
  the comparison module/API does not exist.
- [ ] Define the types above and validation. Keep per-line ineligibility distinct
  from view failure; partial generation and unlocalized prep failure block reuse.
- [ ] Add `revision_is_not_configuration`: different source/scene/result revisions
  with equal preparation policy/config remain eligible; changed CSG/selection
  policy, cut/depth/crop/materialization contract or unknown semantic pair does not.
- [ ] Run the contract target; require all cases pass. Review the additive public
  contract and commit `feat: define bounded visible-line comparison contract`.

### Task 2: Implement the unique unchanged-line comparer

**Files:** Create `crates/bim-drawing/src/compare/{context.rs,match_lines.rs}` and
`crates/bim-drawing/tests/visible_line_comparison.rs`; extend the Task 1 fixtures.

**Consumes:** Task 1 types. **Produces:** `compare_views` and complete reports
under `ComparisonPolicy::unchanged_visible_v1()`.

- [ ] Write `unrelated_line_keeps_old_candidate`: source A's unchanged `[0,0] ->
  [5,0]` maps uniquely after another A line is added; no whole-group hash appears.
  Reorder every table/line and require the same geometric correspondence.
- [ ] Write the comparison matrix: new IFC revision; presentation-only change;
  reversed ends; coincident different sources/occurrences; changed contributor
  set/role/kind; duplicate/local IDs; source-depth ambiguity documented as visible
  stroke identity only; valid rebasing versus changed world plane; split/merge,
  moved/hidden lines and incomplete output produce no automatic transfer.
- [ ] Write `tolerance_is_not_a_tie_break`: residual 0.5 micrometre matches a lone
  candidate; 1.5 micrometres does not; two candidates inside 1 micrometre make
  both ambiguous regardless of order/bucket; length <= 2 micrometres is ineligible.
- [ ] Encode the roadmap review's bounded decisions: #9/#12 interval changes
  yield no whole-line reuse, #19's 25 mm correction exceeds equality tolerance,
  adding a future optional region does not establish region identity, and a
  changed view direction is incomparable. Equal 2D geometry never claims physical
  depth/support continuity. These are comparison records, not implementations
  of the future producers, hidden modes or region output.
- [ ] Run this test target and confirm the missing matcher fails.
- [ ] Implement explicit context gates, full contributor-key comparison,
  endpoint-orientation checks and mutual degree-one candidate selection. Use an
  indexed search with exact residual checks and expose candidate-pair counts
  for the later overhead probe; do not scan all pairs across unrelated objects.
- [ ] Run both comparison targets; require pass, then commit
  `feat: compare unique unchanged visible lines`.

### Task 3: Capture OCS's displayed strokes with durable source scope

**Files (split verified at OCS `ba49050506fbde8f362162253dbe315afa4fde71`):**
Modify `crates/ocs_ifc/src/{prepared_loader.rs,shared_projection.rs,lib.rs}`;
create `crates/ocs_ifc/src/{comparison.rs,comparison_tests.rs}`. Modify
`crates/ocs_io/src/io/xref/ifc_slice.rs`; create host glue
`crates/ocs_io/src/io/xref/ifc_slice/continuity/mod.rs`.

**Consumes:** Core `ComparisonView`. **Produces:** `ProjectedCadSlice` and
`capture_view`, with per-block persistent token and original context stamps.

- [ ] Freeze one clean upstream baseline in the existing consumer checkout,
  containing the `ocs_ifc` split, preserving historical prototype/Suite sources.
  Locate the actual current XREF/save/undo hooks and codecs; record revisions.
  Verify `ocs_ifc` still has no UI/GPU/solid dependency path. Do not copy the
  adapter back into `ocs_io` or pull host/session types into `ocs_ifc`.
- [ ] Write capture tests for two same-basename IFC attachments, two occurrences,
  one block with multiple inserts, source relocation, frame rebasing, full-span
  multi-source union and cut precedence. Assert actual CAD endpoints in world
  metres, full attribution and no cross-XREF namespace match.
- [ ] Run `cargo test -p ocs_ifc --locked` through the runner; confirm the new
  capture API fails. Capture assertions live in this headless crate, not in
  tests that require the complete host dependency graph.
- [ ] Preserve the projection report through materialization, supplying the
  persistent block scope at preparation time or an explicit validated remap.
  Mark unqualified collapsed/partial attributions ineligible. Do not rewrite the
  frozen v1/v2 source-key calculation, and keep IFC2PLAN's CAD output unchanged.
- [ ] Run the adapter tests, including existing CAD parity/source/unit tests; require
  pass and commit `feat: capture attributed IFC XREF comparison snapshots`.

### Task 4: Prove and implement snapshot persistence

**Files:** Create OCS
`crates/ocs_io/src/io/xref/ifc_slice/continuity/{storage.rs,storage_tests.rs}`;
modify the actual XREF view-tag/save/strip hooks found in Task 3. Use current
`document::objects` dictionary/XRecord codecs, not the plugin host runtime.

**Consumes:** Task 3 capture and the spec's packet fields/limits.
**Produces:** `SavedIfcXrefSnapshotV1`, `read_snapshot` and an off-document packet
writer used by `commit_reload`.

- [ ] First write a codec qualification test: bind a packet to a real XREF block,
  use >1 chunk with non-ASCII text, save/read DWG and DXF, clear all session
  `merged_copies`/caches, and assert exact JSON bytes, digest, scope and handles.
  Include two blocks and shared-block multiple inserts. This is a hard gate.
- [ ] Run it through the runner. If the proposed XRecord mapping fails, isolate
  the codec failure and stop enabling consumer persistence until its smallest
  fix is reviewed; no RAM-only or sidecar substitution.
- [ ] Write packet validation cases: duplicate/reordered/missing chunks, wrong
  byte count/digest, duplicate handle/token, wrong block, unknown version,
  >64 MiB JSON, >1,000,000 strokes, non-finite coordinates, and tracked tag without
  packet. Assert error without host mutation; untracked v1/v2 returns `None`.
- [ ] Pin future-read behavior in the v1 contract documentation: keep known old
  line snapshots readable when optional capabilities are later added; missing
  support/depth/region data is unavailable, never invented. Actual future schema
  migrations/readers are implemented with those future capability changes.
- [ ] Implement compact serde mirror/validation in OCS, 240-byte UTF-8-safe
  chunks, block ownership and tracked metadata; keep snapshot schema separate
  from generation and comparison policy. Save hooks must retain the packet when
  generated XREF entities are stripped. Remove it only on true detach, undoably.
- [ ] Require both codec and validation tests pass; commit
  `feat: persist IFC XREF comparison state in host drawings`.

### Task 5: Reconcile handles and supported dimension anchors atomically

**Files:** Create OCS
`crates/ocs_io/src/io/xref/ifc_slice/continuity/{reconcile.rs,anchors.rs,reconcile_tests.rs}`;
modify `io/xref.rs` reload/relink/save paths and the actual undo caller from Task 3.

**Consumes:** Saved packet, next `ProjectedCadSlice`, core report.
**Produces:** `stage_reload`, `commit_reload` and `ReloadSummary`.

- [ ] Write a three-line reload test: old A/B keep source handles after unrelated
  C is added; fresh host-copy handles relink through source paths. Reverse B's
  output endpoints and require the dimension stay on the original geometric end.
- [ ] Write unsupported-anchor tests: intersection/extension/nearest and other
  unqualified attachments retain unresolved paths/last values with diagnostics;
  they do not get transferred by the entity-level match. Qualify endpoint and
  midpoint references only, including the actual OCS reference type fields.
- [ ] Write failure/undo tests: projection failure, corrupt packet and injected
  allocation/storage failure leave old geometry/map/tag/packet unchanged;
  undo/redo restores all of them. Two open documents with equal block handles
  cannot share continuity state. Retired handles never reassign, even when a
  later stroke occupies the same geometry; no implicit resurrection policy.
- [ ] Run the targeted reload tests and confirm missing behavior fails.
- [ ] Implement collision-checked fresh source handles, mutual-match reuse,
  old endpoint orientation, anchor decisions and a single undoable commit.
  Use the existing source-path machinery; do not make session host-copy handles
  the persisted identity or mutate geometry before staging succeeds.
- [ ] Run focused reload/association/undo tests; require pass, then commit
  `feat: reconcile unchanged IFC XREF lines without group hashes`.

### Task 6: Bootstrap existing v2 XREFs and qualify real consumer behavior

**Files:** Create OCS
`crates/ocs_io/src/io/xref/ifc_slice/continuity/{bootstrap.rs,bootstrap_tests.rs}`;
extend existing `ifc_slice/compatibility_tests.rs`, root IFC-XREF probes and the
actual reload summary/preview UI, locale entries and `docs/ifc-projection.md`.

**Consumes:** Frozen SharedV2 key generator, Tasks 3-5, one
`FrozenIfcReloadInput`. **Produces:** `stage_v2_upgrade` and the controlled UI path.

- [ ] Write fresh-session v2 fixtures with dimensions and no comparison packet.
  Bootstrap SharedV2 to unchanged SharedV2; assert old eligible keys transfer,
  packet/tag are saved, and the second reload invokes no bootstrap.
- [ ] Pin the old v2 generation recipe beyond the projector: preparation profile,
  f32 conversion/backend behavior needed by its fixtures, selection, CAD
  materialization and source-key calculation. For #1, prove one preparation can
  be shared; for later #19/backend changes, require explicit recipe selection
  from the same frozen IFC bytes before changing the supported route.
  Add a bootstrap contract test that supplies differently prepared coordinates
  and verifies they cannot masquerade as the old v2 recipe. Preserve existing
  large-extent precision fixtures as the future reproduction gate, without
  implementing the #19 precision fix here.
- [ ] Test an IFC already changed before first migration: an existing saved key
  absent from frozen-v2 output stays unresolved, never nearest-matched; the
  current input is not called the historical baseline. Changed/ambiguous IDs,
  snapshot-local fallback keys and digest/key collisions never gain persistence.
  Include reordered old-v2 endpoints: if saved anchor data cannot resolve the
  historical end under qualified v2 semantics, require unresolved status.
- [ ] Test zero-unresolved automatic transition; newly unresolved preview
  accept/cancel; cancel keeps v2 byte-for-byte metadata and geometry. Test v1 is
  never upgraded. Existing non-migrated v1/v2 moved-wall and original-OCS golden
  tests remain green; tracked-mode moved-wall becomes explicitly unresolved.
- [ ] Implement bootstrap and concise counts/diagnostics. Unknown profile/tag or
  missing tracked packet fails closed. Preserve the frozen key generator in a
  small compatibility module, with no projection algorithm copied into OCS.
- [ ] Run real attach/reload/DWG+DXF save/reopen/reload with dimensions and caches
  cleared, multiple inserts, warnings and undo. Add/update the root command-driver
  probe for the actual XREF workflow. Check IFC2PLAN independently for no change.
- [ ] Review tracked-mode movement and old-OCS forward-read limitations explicitly
  in the consumer PR. Run a candidate browser flow through the actual integrated
  app before switching served output; a DXF embed alone does not qualify this.
- [ ] Record new snapshot bytes (active lines plus reserved handles), comparison
  wall time, candidate pairs and peak memory for a small fixture and real model.
  Prepare compilation outside any exclusive timed run; use the runner benchmark
  route only for an actual isolated performance claim. Record ordinary timings
  as indicative. Do not invent a performance threshold from previous builds.
- [ ] Run core final tests/Clippy/fmt and relevant OCS component/root/profile
  gates, plus native/WASM compile checks for changed shared paths. Preserve the
  selected profiles/features/target caches, use the installed web-step adapter
  only if this baseline matches its qualified route, and disclose unrelated CI.
- [ ] Apply those expensive final consumer/profile/browser gates after Task 7's
  authorized #1 code is included, not once per intermediate core change.
- [ ] Obtain one fresh whole-change review, fix important findings, integrate
  reviewed core commits to main, then pin their immutable SHA in OCS and verify
  the final pins in both `crates/ocs_ifc/Cargo.toml` (two drawing crates) and
  `crates/ocs_io/Cargo.toml` (direct core dependency), plus Cargo.lock. Avoid
  accidentally resolving two core revisions. Submit the OCS upstream PR; no
  maintainer merge is assumed.

### Task 7: Implement the authorized #1 follow-up and qualify the combined PR

**Files:** Update issues #7/#1 and add a bounded #1 implementation plan after
the transition's focused tests are qualified. Code anchors:
`crates/bim-drawing/src/{input.rs,lib.rs,engine/}` and profile/continuity tests;
OCS view/profile tags, bootstrap target and immutable pins.

**Consumes:** Passing comparison/adapter/persistence/bootstrap tests from Tasks
1-6. Final expensive Task 6 gates are deferred until this task's code is ready.
**Produces:** Separately tested #1 implementation plus one combined OCS PR.

- [ ] Preserve source-scoped coincidence, batch-partition and contributor
  fixtures from the direct-silhouette probe; keep silhouettes/#2 out of #1.
- [ ] In the separate #1 change introduce proposed `ObjectScopedV3` semantics
  `downward-plan/3`; do not silently modify persisted SharedV2 or OcsLegacyV1.
  Qualify v2-to-v3 and v3-to-v3 comparison explicitly before adding those pairs.
- [ ] Show unchanged lines retaining handles while corrected additional edges
  receive fresh handles; changed contributor sets and split/merged strokes stay
  unresolved. Test old v2 bootstrap to v3 on one frozen IFC input, and v3 snapshot
  reload after save/reopen with no v2 recomputation.
- [ ] Run one actual OCS integration round for #1, report intended geometry and
  reference changes, and submit the combined transition/#1 upstream PR. Do not claim
  automatic preservation of every dimension or removal of v2 support.
- [ ] Audit own worktrees/refs/pins/cache needs after each integration; remove
  only own obsolete integrated branches. Preserve other tasks' unique material.
- [ ] Require each subsequent issue's change to record its supported unchanged
  subset, new entity/evidence kinds, segmentation/anchor effects, schema-reader
  needs and tested generation pairs. #9/#12 may require interval/anchor rules;
  #11/#16/#18 need optional payload contracts; #14 needs separate local-edit
  state. No blanket promise that this is the last compatibility work ever needed.

## Verification commands and execution notes

From the core worktree, use the existing target cache and no new profile:

```powershell
python C:/Users/bjorn/.codex/tools/build-slot/build_slot.py run --wait-seconds 3600 --label "bim-drawing: comparison contract" -- cargo test --locked -p bim-drawing --test comparison_contract
python C:/Users/bjorn/.codex/tools/build-slot/build_slot.py run --wait-seconds 3600 --label "bim-drawing: visible comparison" -- cargo test --locked -p bim-drawing --test visible_line_comparison
python C:/Users/bjorn/.codex/tools/build-slot/build_slot.py run --wait-seconds 3600 --label "bim-drawing: final continuity tests" -- cargo test --workspace --locked
python C:/Users/bjorn/.codex/tools/build-slot/build_slot.py run --wait-seconds 3600 --label "bim-drawing: strict continuity Clippy" -- cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
git diff --check
```

The examples use the runner's conservative planning, not the earlier test-only
probe's memory measurements as an estimate for new consumer builds. At execution,
read current runner policy; preserve compiler settings and specify an honest
estimate only with matching context/evidence. Every required check waits 3600s
from its first request. Never cancel/requeue just to adopt a different estimate.

Use these staged OCS entry points from the frozen consumer checkout. Hakan
confirmed the split in [#4147](https://github.com/HakanSeven12/OpenCADStudio/issues/4147#issuecomment-7480388940),
and the manifest/lib were inspected at `ba49050506fbde8f362162253dbe315afa4fde71`:

```powershell
python C:/Users/bjorn/.codex/tools/build-slot/build_slot.py run --wait-seconds 3600 --label "OCS: headless IFC adapter" -- cargo test -p ocs_ifc --locked
python C:/Users/bjorn/.codex/tools/build-slot/build_slot.py run --wait-seconds 3600 --label "OCS: IFC continuity" -- cargo test --locked -p ocs_io --lib ifc_slice
```

Task 3 must record the baseline's runnable selector for the app-level
`io_tests::xref_ifc_probe` family and its native/WASM checks before implementation;
module paths and feature gates can change upstream. Other existing XREF selectors
from the maintainer response are `cargo test -p ocs_io ifc_` and
`compatibility_tests`; the new continuity tests must be included explicitly.
Do not assume a targeted `ocs_io` build has a small cold dependency graph. The
new headless adapter command reduces the earlier loop; it does not qualify
handles, saved snapshots, reload or undo. No local speed measurement was made
while writing this plan, and the broader XREF/XCLIP split is not a prerequisite.

## Plan self-review and publication

Spec coverage, interface names, all five Review Focus cases, profile separation,
same-input bootstrap limits, endpoint semantics and persistence failure behavior
were checked against the spec. The OCS codec and current-path gates are explicit
implementation prerequisites, not capabilities claimed by this plan.

The user authorized inline execution and then the combined #1 follow-up on
7 December. No approval is implied for merging the OCS PR into upstream; that
remains the maintainer's decision.

Planning-only source audit, 7 December: core main and the reused task worktree
started at `3d71b50`; remote core had only main. The task worktree's untracked
`outputs/` contains unique explainers and remains untouched. The OCS consumer is
clean/detached at `0e7faabcd`; its `codex/shared-projection-preview` ref retains
unique historical prototype material. The Suite consumer at `50bae3d` retains
dirty `src/drawing.rs` and untracked `src/drawing/`; preserve both. No consumer
pins, compiler caches, served runtimes or build outputs were changed/created by
writing this plan. The OCS fork cleanup candidates recorded in the previous
silhouette audit still require their owners' active-work/pin checks and explicit
authority; this documentation task does not delete another task's refs.
