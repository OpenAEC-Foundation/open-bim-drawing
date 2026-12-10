# Bounded Visibility and Direct Silhouettes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans
> to implement this plan task-by-task in the existing chat. Steps use checkbox
> (`- [ ]`) syntax for tracking. Execution authorized 10 December 2026; implement sequentially.

**Goal:** Correct the demonstrated visibility/depth defect in #12, then add
source-attributed mesh silhouettes from #2, before one OCS integration.

**Architecture:** Add a same-point triangle-depth query behind a compact tile
index. Add object-scoped facing-transition candidates and publish both together
through an explicit current route, retaining the existing legacy routes.

**Tech Stack:** Rust, existing evaluated-triangle API, existing IFC adapter,
existing Rust fixtures/serde_json test tooling, SVG/DXF verification artifacts.
No new production dependency.

**Spec:** [Design and acceptance rules](../specs/2026-12-10-visibility-and-silhouettes-design.md).

**Status:** Execution authorized 10 December 2026, #12 then #2. The user requires
no unnecessary frozen V3 generator; stored V3 results remain comparable. Reuse an
appropriate repository-local task worktree; preserve the unrelated dirty
`2026-12-08-source-feature-reload.md` plan and unique `outputs/` files.

## Execution status (10 December 2026)

Core Tasks 1-5 are implemented and qualified: final workspace 250 passed/5 ignored,
strict all-target Clippy and formatting passed. One fresh branch review's important
findings were corrected with failing-then-passing regressions and expanded real IFC
and captured V3 evidence. See [the report](../../verification/visibility-silhouettes/report.md).
The geometric visual comparison is ready for user review. Task 6 remains pending
that planned review; no OCS/Suite application build or integration is claimed.

## Global Constraints

- Downward line projection only; preserve cuts, depth bands, source/occurrence
  scope, adjacency groups and all span contributors. No topology repair or caps.
- Preserve V1/V2 and the SharedV2 default. Replace the production V3 generator
  with Current; retain V3 snapshot readers and historical fixture expectations. Publish A+B together
  as downward-plan/4 with output contract 2; no intermediate public generation.
- Use `Current` as the current algorithm selector, not a forever-frozen version.
- Sampling remains 1.5 intervals/pixel; depth bias keeps its existing formula.
  Transition refinement is at most 8 bisections, stopping at pixel/256.
- Tile width is 16 pixels. The design's exact resource ceilings apply; budget
  exhaustion is a failure with no replacement view.
- Unsupported silhouette topology yields scoped incomplete projection/partial
  output. Partial output must not automatically replace an accepted XREF.
- Snapshot/output contract pairs are exactly (1,1) and (2,2). OCS writes packet
  schema 4 for the new route and retains readers for 1/2/3.
- Source inspection and old probe results are not fresh verification. Freeze
  source/config/dependencies and record actual results before making claims.
- Every compiling Cargo command below is a **payload**, executed through
  `python C:/Users/bjorn/.codex/tools/build-slot/build_slot.py run --wait-seconds 3600 --label "bim-drawing: <gate>" -- <payload>`.
  Read the installed runner policy at execution. Prefer at most two compiler
  jobs only with the corresponding honest forecast; otherwise retain supported
  serial policy. Do not invent a lower budget or new target/profile/cache.
- Choose CI artifact versus local application build at the OCS milestone. Do
  not run application builds for each core task. Suite qualification is deferred.

## Review Focus

1. Grid/triangle boundary samples must not expose rear lines or erase valid
   front boundaries: pinned by Task 1 boundary and slope tests.
2. Same-object occlusion, holes and narrow gaps must survive a new visibility
   backend: pinned by Task 1 self-occlusion/gap and Task 5 integration fixtures.
3. Multiple declarations, occurrences and inconsistent winding must not lose
   contributors or masquerade as complete silhouettes: pinned by Tasks 2/3.
4. Old files, unknown versions and new lines must not silently acquire unrelated
   dimensions: pinned by Task 4 contracts and Task 6 storage/handle tests.
5. Budget exhaustion and partial results must preserve accepted consumer state:
   pinned by Task 1 injected limits and Tasks 3/6 atomicity tests.

## File map

| Files | Responsibility |
| --- | --- |
| New `crates/bim-drawing/src/engine/visibility_current/{mod.rs,grid.rs,tests.rs}` | Same-point visibility, compact index, numerical and cost tests |
| New `crates/bim-drawing/src/engine/edges_current.rs` | Reliable scoped adjacency and boundary/crease/silhouette classification |
| Existing `engine/{mod.rs,source.rs}`, `input.rs`, `output.rs`, `validate.rs`, `lib.rs` | Explicit current route, metadata, scoped completion and contracts |
| Existing `crates/bim-drawing/src/compare/{types.rs,validate.rs}` | Known snapshot contracts and strict supported comparisons |
| New `crates/bim-drawing/tests/{current_projection.rs,current_generation_comparison.rs}` | Public-route geometry, versions and comparison qualification |
| New `crates/bim-drawing/tests/support/current_cases.rs` | Shared independently authored geometry/coverage expectations |
| Existing core legacy/parity tests | Prevent old-profile drift |
| New `crates/bim-drawing-ifc/tests/current_projection.rs` | Existing IFC preparation/selection feeding the new route |
| New `crates/bim-drawing/examples/current_projection_review.rs` | Small reproducible SVG/DXF review export from selected test fixtures |
| New `docs/verification/visibility-silhouettes/{report.md,evidence/}` | Frozen inputs, receipts, coverage/depth metrics and selected figures |

The example may share authored fixtures through a path module, following the
repository's existing test-only tooling practice. It does not import an OCS/CAD
application dependency or introduce a production serialization format.

### Task 1: Correct visibility behind a private route (#12)

**Files:** Create `engine/visibility_current/{mod.rs,grid.rs,tests.rs}`; modify
`engine/mod.rs` only to register the private module; add `TriangleGridRecord` and
`VisibilityEvaluation::TriangleGrid` in `output.rs`.

**Interfaces:**

- `visibility_current::visible(r: &ProjectionRequest<'_>, edges: Vec<RawSegment>)
  -> Result<visibility::VisibilityOutput, ProjectionFailure>`.
- Private `TriangleGrid::build(r: &ProjectionRequest<'_>, edges: &[RawSegment],
  limits: VisibilityLimits) -> Result<TriangleGrid, ProjectionFailure>`.
- Private `TriangleGrid::nearest_depth(&mut self, r: &ProjectionRequest<'_>,
  uv: [f64; 2]) -> Result<Option<f64>, ProjectionFailure>` and
  `TriangleGrid::record(&self) -> TriangleGridRecord`.
- `VisibilityLimits` contains the exact five existing/new resource guards from
  the design plus the clipped-triangle guard; small test values are private.
  Frozen V1/V2 `visibility::visible` and its result stay unchanged.

- [ ] Write `outer_boundary_hides_rear`, `sloped_surface_uses_query_depth`,
  `same_object_front_hides_rear`, `supporting_surface_keeps_edge`,
  `tile_corner_and_outer_max_are_covered`, and `gap_is_not_dilated` tests.
  Author a front rectangle at depth 1 and coincident rear candidates at depth 3;
  assert no rear interval survives outside fixed transition bands. Query a
  sloped triangle at two UV points with analytically different depths. Keep a
  0.001 m geometric gap open; do not make a larger bias the fix.
- [ ] Run `cargo test -p bim-drawing --lib engine::visibility_current --locked`
  through the runner. Confirm the new tests fail for the intended missing or
  old same-cell-centre behavior, not an unrelated environment failure.
- [ ] Implement clipping/index/query, using conservative closed tile coverage
  and actual-UV depth. Count construction/query/refinement work, preserve both
  endpoint depths and contributors, and implement bounded transition bisection.
- [ ] Add `detected_transition_is_refined`, `subpixel_shadow_is_not_promised`,
  `occluder_only_batch_hides`, `out_of_band_and_edge_on_do_not_occlude`, and
  F32/F64/negative-coordinate/reorder/reversed-winding variants. Assert the
  broad 0.5 m shadow is detected and the refined detected bracket is at most
  pixel/256. Do not require detection of the 0.0001 m unsampled shadow.
- [ ] Add independent injected-limit tests for clipped triangles, tile
  references, total point queries, triangle tests, grid size and per-line steps;
  test checked-overflow/allocation error mapping without enormous allocations.
  Assert `Err` carries the request ID and no replacement view. Test uncertain
  numerical predicates produce `visibility.numerical_failure`.
- [ ] Rerun the focused command; require all new tests to pass. Commit only
  Task 1 files as `fix: query occluder depth at candidate sample points`.

### Task 2: Generate direct scoped silhouettes (#2)

**Files:** Create `engine/edges_current.rs`; register it in `engine/mod.rs`;
extend `DerivationKind` with `SilhouetteEdge` in `output.rs`. Reuse scoped
delivery/clip helpers from `edges.rs` where behavior is unchanged.

**Interfaces:**

- `edges_current::feature_edges(r: &ProjectionRequest<'_>,
  tables: &mut source::SourceTables) -> Result<CurrentEdgeOutput, ProjectionFailure>`.
- `CurrentEdgeOutput { stage: StageOutput,
  incomplete_objects: std::collections::BTreeSet<usize> }` uses snapshot-local
  object indices internally, never persistent line IDs.
- `source::SourceTables::attribution` retains its existing interface and applies
  projected presentation to the new kind.

- [ ] Write candidate tests for a horizontal 24-sided cylinder at a 20-degree
  crease threshold, a planar triangulated rectangle, a ring/hole and a roof
  ridge. Assert full cylinder perimeter coverage within 0.0001 m, two newly
  selected side silhouettes, no planar diagonal, unchanged ridge classification
  and original-edge endpoint depth. Test candidate coverage before visibility.
- [ ] Run `cargo test -p bim-drawing --lib engine::edges_current --locked` through
  the runner; observe the intended failure before implementation.
- [ ] Implement occurrence/group-scoped incidence with original face normals
  and all delivery declarations. Apply boundary, crease, then silhouette
  precedence; use normalized-facing thresholds +/-1e-10. Preserve the existing
  depth-band clipping, minimum length and source table behavior.
- [ ] Test separate sources with equal object IDs, repeated delivery across
  material/part batches, adjacency partitions, and face ordering. Assert every
  applicable attribution survives without multiplying logical incident faces.
- [ ] Test grazing/grazing, opposite-facing, facing/grazing and whole-shell
  reversal. Test three-face edges, local winding conflict, snap collisions and
  degenerate geometry: no invented silhouette; exact affected object index is
  in `incomplete_objects`; justified V3 fallback features remain available.
- [ ] Rerun focused tests and legacy `object_scoped_adjacency` integration tests;
  require no legacy regression. Commit `feat: derive scoped mesh silhouette candidates`.

### Task 3: Expose one complete current projection route

**Files:** Modify `input.rs`, `lib.rs`, `validate.rs`, `engine/mod.rs`, `output.rs`;
create `tests/current_projection.rs` and `tests/support/current_cases.rs`.

**Interfaces:** Existing `project_with_profile(request, ProjectionProfile::Current)`
and `validate_request_with_profile` accept the current downward route. Private
`engine::project_current(r: &ProjectionRequest<'_>) -> ProjectionResult` composes
existing cut, Task 2 candidates, Task 1 visibility and existing consolidation.
Propagate incomplete object indices to final coverage without altering frozen V1/V2
profiles' `finish` behavior or stamps. Remove the V3 production dispatcher and
selector; move object-scoped tests to Current, retaining historical V3 snapshot
fixtures for comparison rather than retaining a generator.

- [ ] Write public-route tests requiring generation `downward-plan/4`, output
  contract 2, TriangleGrid metadata/counters, correct complete/partial coverage,
  and `NotNeeded` with the same contract for empty candidates.
- [ ] Run `cargo test -p bim-drawing --test current_projection --locked` through
  the runner and confirm the absent route fails as expected.
- [ ] Add Current validation with V3 adjacency-group support and the existing
  unsupported crop/seam/evidence restrictions. Compose the stages and record
  their actual algorithm/parameters. Keep retained derivations unsupported.
- [ ] Test ambiguous topology in one of two objects: only that object's
  projection is Incomplete; view is Partial; cuts/other coverage remain truthful.
  Resource/numerical errors still return no view. Test all contributors through
  visibility splitting and final consolidation, not just candidate creation.
- [ ] Run the new test plus `ocs_legacy_profile`, `consumer_parity`,
  `object_scoped_adjacency` and `request_validation`. Assert frozen V1/V2 profiles, stamps/default, API restrictions and independent
  baselines are unchanged; Current reports /4 and V3 is snapshot input only.
  Commit `feat: expose the qualified current downward projection route`.

### Task 4: Qualify continuity across the new output contract

**Files:** Modify `src/compare/validate.rs` and type documentation in
`src/compare/types.rs`; create `tests/current_generation_comparison.rs`; extend
`tests/comparison_contract.rs` and `tests/feature_correspondence.rs` as needed.

**Interfaces:** Existing `validate_snapshot`, `compare_views`, feature evidence
and comparison entry points retain their signatures and strict matching policy.
Callers explicitly allow generation pairs; no wildcard/default-policy expansion.

- [ ] Write tests accepting exact snapshot/output pairs (1,1) and (2,2), rejecting
  crossed pairs, unknown versions and a silhouette kind disguised as contract 1.
- [ ] Run `cargo test -p bim-drawing --test current_generation_comparison --locked`
  through the runner; verify intended pre-extension rejection.
- [ ] Implement known-contract validation only. Add qualified fixture policies
  for (3,4), (4,4) and the bounded (2,4) legacy bootstrap scenario.
- [ ] Exercise old and current production geometry of the same scenes. Assert
  unchanged full strokes and already-qualified translations/box extensions can
  match with unchanged full contributor semantics. New silhouette, visibility
  split, removed rear contribution, changed kind and ambiguous endpoint cases
  stay fresh/unresolved. A Partial view refuses accepted-baseline replacement.
- [ ] Keep that replacement check explicit: `compare_views` refuses Partial;
  feature comparison may still describe matches for unaffected eligible objects
  for inspection. Such a report does not authorize accepting the Partial view.
  Task 6 enforces the consumer's no-replacement rule independently.
- [ ] Test omitted generation pairs still fail; keep existing 1e-6 m comparison
  tolerance and no nearest-neighbour fallback. Run `comparison_contract`,
  `feature_correspondence`, `visible_line_comparison` and the new tests. Commit
  `feat: qualify current projection snapshots for bounded comparison`.

### Task 5: IFC fixtures, visual review and core integration gate

**Files:** Create IFC `tests/current_projection.rs`, review example, and
`docs/verification/visibility-silhouettes/` report/evidence. Update core API docs
and the fixture documentation with remaining limitations.

**Interfaces:** Existing `PreparedIfc::prepare_plan` and
`PreparedPlan::project_with_profile` feed Current with no extra IFC preparation.
`current_projection_review` writes selected SVG/DXF line previews and measured
coverage/depth/index counters; it has no app build step.

- [ ] Add IFC tests using `two-walls.ifc`, `wall-with-opening.ifc` and existing
  placed/selection controls. Assert reused preparation, All/DepthRange parity
  for selected contributors, preserved warning attribution and no invented
  opening closure. Run `cargo test -p bim-drawing-ifc --test current_projection --locked`
  through the runner before implementing any necessary adapter/documentation
  wiring. A real failure is investigated rather than changing fixture expectations.
- [ ] Export the cylinder, hole, roof, broad occluder, crossing ramps and selected
  #8 wall/slab/opening junction controls with independently specified expected
  intervals. Use `cargo run -p bim-drawing --example current_projection_review --locked -- <fresh-output>`
  through the runner. Include depth and attribution checks; the DXF is a visual
  aid, not a format-fidelity oracle. Keep duplicate-line/junction-policy issues explicit.
- [ ] Inspect each figure and qualify the exact depth/coverage bounds from the
  design. Record sampling misses separately. Include representative prepared
  IFC inputs and index/query/runtime counts; if topology or resource limits make
  them unsuitable for adoption, keep OCS rollout blocked and document the cause.
- [ ] Run `cargo fmt --all -- --check` and final compiling gates through the
  runner: `cargo test --workspace --locked` and
  `cargo clippy --workspace --all-targets --locked -- -D warnings`.
  Reuse valid unchanged-source checks; explicitly run only necessary ignored
  probes, without assuming normal Cargo tests executed ignored experiments.
- [ ] Preserve the frozen commit/config/lock/toolchain, argv/cwd, fresh receipts,
  accepted figures and actual outcomes. Ask the user to review the small visual
  comparison before an application build. After acceptance/review, integrate
  tested core work into main via the repository's normal workflow, and retain an
  immutable reachable commit for the consumer pin. Update #12/#2 with actual
  bounded delivery/evidence and remaining scope, without claiming full #12 solved.

### Task 6: One subsequent OCS integration and acceptance milestone

**Files in the consumer repository:** `Cargo.toml`/`Cargo.lock`,
`crates/ocs_ifc/src/{shared_projection.rs,comparison.rs,lib.rs}` and relevant
comparison tests; `crates/ocs_io/src/io/xref/ifc_slice/{view.rs,legacy.rs}`,
`continuity/{wire.rs,runtime.rs,reconcile.rs,bootstrap.rs}` and their existing
compatibility/continuity tests. Recheck actual upstream paths/baseline first;
the inspected local checkout is `0ce3c3b506bf6b3686ac0608a12ad85726c4e686`, not
a promise that future OCS main has the same adapter layout.

**Interfaces:** Preserve existing OCS project-capture/stage-reload/materialization
entry points. Switch current generation to `ProjectionProfile::Current`; store
the actual /4 stamp, new output/snapshot contract 2, and packet schema 4. Read
legacy schema 1/2/3 and new schema 4 explicitly; map `silhouette` only in the new
contract. Qualify explicit (3,4), (4,4) and validated V2-bootstrap (2,4) pairs.

- [ ] Freeze the chosen upstream baseline and tested core main pin. Inspect
  existing CI workflows/artifacts and warm cache before selecting app build
  route; record why that route serves the affected platform.
- [ ] First add focused failing tests for schema 1/2/3 reads, schema 4 roundtrip,
  malformed/unknown schema/kind rejection, exact actual generation tags, old V3
  reload without a new legacy prompt, and the unchanged V1/V2 choice workflow.
- [ ] Add tests for proven-line handle retention, new/split/reclassified strokes
  receiving unused handles, translation/box-extension associations, endpoint
  orientation, and unresolved dimensions retaining their last geometry/value.
  Test DWG/DXF save/reopen, host placement, and atomic undo/redo.
- [ ] Add tests proving topology-Partial/failure preserves the accepted source
  document, snapshot, selection choice, dimensions and undo history. Keep usable
  preparation-warning/fresh-generation behavior distinct. No automatic fallback
  to V3 and no silent deletion/retired-key reuse.
- [ ] Implement adapter/storage changes and run `cargo test -p ocs_ifc --locked`
  and the focused `ocs_io` IFC continuity/compatibility tests through the runner.
  Use the actual discovered test filters, then the required app integration gates;
  do not call focused success a full unrelated-upstream CI pass.
- [ ] Build/download **one matching application candidate** after the focused
  tests pass. Web acceptance needs a matching app/worker/assets bundle; desktop
  acceptance needs the exact executable. Reuse a suitable CI artifact or warm
  local route, following its existing qualified build adapter and source freeze.
- [ ] Run actual IFC2PLAN, current XRELOAD from saved V3, V2 choice/upgrade,
  warning, lost-dimension repair, persistence and undo flows on the affected
  platform. Preserve the last accepted viewer until the candidate qualifies.
  Let the user test before publishing the OCS PR for maintainer review. No Suite
  build and no automatic new legacy-method archive for /4.

## Completion and self-review

Core completion requires Tasks 1-5, the scoped limitations and reviewed figures.
OCS adoption requires Task 6 separately; it must not be reported complete because
the core gates passed. No implementation outcome is implied by these checkboxes.

Before implementation handoff, check this plan against each design section,
interfaces/version pairs, resource guard and Review Focus item. During execution,
commit only task-owned files. Audit branches/worktrees/pins at resumption,
integration and completion; remove only proven obsolete own refs. Keep the
accepted runtime, source pin, unique user files and only the compiler cache still
needed for a concrete next qualification, recording each retention reason.
