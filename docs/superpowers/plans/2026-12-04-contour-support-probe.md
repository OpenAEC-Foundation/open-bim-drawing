# IFClite Contour Support and Depth Probe Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. This plan is not authorization to start implementation.

**Goal:** Determine whether the existing IFClite contours can be reliably lifted to source-surface intervals/depths and passed through the current core visibility stage.

**Architecture:** Extend the test-only IFC harness with a frozen triangle catalogue and interval recovery, then hand bounded packets to a private core unit test calling the real visibility function. Compare independently specified depth/support/visibility expectations; do not enable a production contour backend.

**Tech Stack:** Rust, pinned IFClite30.0.0, existing borrowed ProjectionScene, test-only serde_json1.0.154, stdlib Python integrity checks and selected SVG evidence.

**Spec:** [Contour support and depth integration probe](../specs/2026-12-04-contour-support-probe-design.md).

## Global Constraints

- Production input/output types, defaults, OcsLegacyV1, pins and application code stay unchanged. No public visibility hook or fake contour derivation kind.
- Call the existing dependency; do not copy/fork its implementation. No OCS/Suite/browser/GPU build or new target/profile/cache variant.
- The sole permitted manifest extension is test-only serde_json="=1.0.154" in bim-drawing-ifc, already locked. Update only its dependency list in Cargo.lock; no version churn.
- Catalogue scope/coordinates, the two outline modes, error limits, numeric/unsupported statuses and resource budgets are exactly those in the spec. Geometric support is not proof of opaque overlay causation.
- Keep original declarations and all support alternatives; local triangle/support/packet indices are never persistent feature IDs.
- All compilation/tests use the shared runner with --wait-seconds3600, compiler1 and a conservative explicit4GiB for this new context. Preserve existing caches/features/profiles. No automatic replay or queue cancellation for a new estimate.
- Reuse this project-local worktree on a task branch without codex/. Keep main checked out in the repository root. Preserve unique outputs/ and consumer sources.

## Review Focus

- Identical UV, different or crossing depths: split support intervals before visibility, including an interior switch invisible from whole-line endpoint depths (Task2).
- Edge-on and ill-conditioned faces: represent a depth interval or explicit uncertainty, without division by zero or arbitrary nearest surface (Task2).
- Equal IDs in different sources and repeated meshes/placements: preserve exact source/frame/occurrence and original batch declarations (Task1).
- Source mesh already distorted before this helper: separate recovery accuracy from independent IFC fidelity; do not claim to detect unavailable original precision (Task4).
- Missing/stale packets or refused work: no fabricated geometric measurements, qualified visibility, successful report or source deletion (Task3/4).

## File map and shared experiment records

Modify only cfg(test) registration in the existing
`crates/bim-drawing-ifc/src/contour_evaluation/mod.rs` to add `mod support_probe;`.
Expose its existing `baseline::Scene` and `baseline::scene` to their parent
test module for borrowing simple fixture scenes; do not alter original delivery.

Create `crates/bim-drawing-ifc/src/contour_evaluation/support_probe/`:

- `mod.rs`: records, fixed policies/budgets, test orchestration.
- `catalogue.rs`: borrowed-scene validation, evaluated original/helper geometry,
  group scope, placement-aware delivery deduplication and clipping parent data.
- `lift.rs`: triangle interval intersections, edge-on depth ranges, certified
  source points, depth ordering/envelope and explicit ambiguity/refusal.
- `fixtures.rs`: owned multi-source test scene and independent analytic oracles;
  adapt existing #10/IFC fixtures without another production model loader.
- `packet.rs`: bounded versioned JSON producer and exact manifest hashes.
- `report.rs`: opt-in report with UV/depth plots and decision data.

Create `crates/bim-drawing/src/engine/contour_visibility_probe.rs`, registered
only under cfg(test) in `engine/mod.rs`. It parses packets, implements a borrowed
fixture scene and calls the existing private visibility function. Add a tiny
committed analytic packet under `crates/bim-drawing/tests/fixtures/contour-support/`.

Create `tools/verify_contour_support_probe.py`: light, stdlib-only freeze/packet/
runner-receipt verifier. It never starts a build itself or bypasses the runner.
Generated packets/results live in a fresh `compat-runs/contour-support-<run>/`;
selected evidence later goes to `docs/verification/contour-support/`.

The following are proposed **test-only interfaces**, not a public Rust API:

```rust
fn build_catalogue(
    request: &ProjectionRequest<'_>, scope: GroupScope,
    mode: OutlineInputMode, limits: &ProbeLimits,
) -> Result<SurfaceCatalogue, ProbeFailure>;

fn recover_support(
    catalogue: &SurfaceCatalogue, rings: &[Vec<[f64; 2]>],
    policy: &RecoveryPolicy,
) -> RecoveryReport;

fn emit_packets(directory: &Path, probes: &[ProbeOutcome]) -> io::Result<()>;
```

OccurrenceScope holds frozen SourceHandle/ObjectHandle plus retained identities;
GroupScope selects explicit compatible BatchHandle declarations within that
occurrence, while other groups/occluders remain in the complete scene.
TriangleRef identifies the original mesh/triangle/placement with all declaring
batches. SurfaceCatalogue owns original f64 view triangles, prepared helper
input with parent/barycentric data, frame/scope and conversion measurements.
RecoveryReport contains per-contour-t intervals, all SurfaceSupport alternatives,
their affine depths or edge-on depth ranges, certified nearest LiftedSpans,
endpoint source points/barycentrics, tie/switch events, residuals and explicit
unresolved intervals/reasons. Keep helper/recovery/footprint/fidelity/visibility
statuses separate. ProbeOutcome combines these with the independently authored
fixture oracle and actual work counts. No ProjectedView is fabricated.

## Task 1: Frozen surface catalogue and independent fixtures

**Files:** test registration, baseline visibility adjustment, support_probe/mod.rs,
catalogue.rs, fixtures.rs. No production source changes.

**Interfaces:** Consumes ProjectionRequest and existing #10 fixture scenes;
produces build_catalogue, SurfaceCatalogue, TriangleRef and fixture oracles
for Task2. Decide all test-only record fields here and reuse them later.

- [ ] Write `catalogue_preserves_frame_source_and_occurrence`,
  `delivery_dedup_includes_placement_and_attribution`,
  `clipped_vertices_retain_original_triangle_barycentrics`, and
  `invalid_or_mixed_scope_is_explicit`. Assert different sources with the same
  GlobalId remain separate; exact repeat delivery deduplicates while different
  placements do not; original batch ranges survive in the recorded baseline.
  Observe a real failed assertion against a stub.
- [ ] Implement build_catalogue, using whole-request preflight before grouping.
  Preserve original geometry and clipped-parent evidence separately. Test
  source-point reconstruction, barycentric sum1 and depth sign zcut-z.
  Respect the spec's fixed limits; no group-wide material guess.
- [ ] Add independent ramp definitions and expected depth functions. Reuse the
  cylinder/ring/box and IFC inputs; multi-source/occluder scenes belong only to
  private fixture ownership. Do not copy production geometry algorithms into
  an oracle.
- [ ] Run through the runner:
  `cargo test --locked -p bim-drawing-ifc --lib contour_evaluation::support_probe -- --test-threads=1`.
  Require catalogue/oracle invariants pass; commit this independently testable
  task before interval recovery.

## Task 2: Certified interval lifting and depth envelope

**Files:** support_probe/lift.rs, mod.rs, fixtures.rs.

**Interfaces:** Consumes Task1 catalogue/oracles; produces recover_support and
RecoveryReport/LiftedSpan records, using the same view coordinates for Task3.

- [ ] Write failing tests `ramp_keeps_both_endpoint_depths`,
  `nearest_support_switches_inside_one_contour_edge`,
  `equal_depth_surfaces_remain_a_set`,
  `collinear_outline_spans_multiple_triangles`, and
  `edge_on_face_has_depth_range_not_fabricated_plane_depth`.
  Pin ramp endpoints to1 and3, and two-ramp depths to1,2,1 at t=0,0.5,1;
  require a split at0.5 and the correct fixture-labelled nearest support set.
- [ ] Implement line/projected-triangle interval intersection and certified
  barycentric reconstruction for nondegenerate triangles. Implement the
  separate rank-one triangle calculation from the spec; rank-zero is an event.
  Partition at support entry/exit, band limits and depth-function crossings.
  Use numerically stable intersections and report unresolved ordering when the
  error budget cannot establish it; no endpoint-only matching.
- [ ] Keep direct segment-lifting unit cases separate from actual helper
  output. If an edge-on/filtered face yields no rings, that route remains
  NoContour and is not reported as successful end-to-end reconstruction.
- [ ] Before declaring coverage complete, require union coverage of every
  intended contour-t interval, source membership over each affine span,
  epsilon_uv<=1e-4m and epsilon_depth<=1e-5m against independent fixtures.
  Record any helper-to-source correction and seam residual, retaining all
  alternatives. Reject nearest-looking unrelated geometry/other occurrences.
- [ ] Add RED→GREEN tests `nearby_support_does_not_win_by_tolerance`,
  `near_edge_on_refuses_uncertifiable_depth`, `work_budget_is_not_empty`,
  `depth_modes_expose_caps_and_missing_boundaries`,
  `reordered_and_retessellated_inputs_preserve_qualified_depth`, and
  `rebasing_and_mm_units_preserve_world_support`. Include the real1mm gap,
  projected source-coincident ties, mixed material refusal and sliver loss.
- [ ] Run the focused Task1 command; all declared supported invariants and
  expected refusal/limitation assertions must pass. Commit.

## Task 3: Packet handoff into actual core visibility

**Files:** IFC Cargo.toml test dependency/local Cargo.lock entry; support_probe/
packet.rs and report.rs; core engine cfg(test) registration plus
contour_visibility_probe.rs and small analytic packet; integrity verifier.

**Interfaces:** Consumes Task2 certified spans/catalogue and independent
occluder expectations; produces bounded probe packets and core visibility
results, without changing public engine interfaces or AttributionKind.

- [ ] Add serde_json="=1.0.154" under IFC dev-dependencies only. Resolve its
  existing locked dependency with the first necessary offline focused Cargo
  test through the runner: `cargo test --offline -p bim-drawing-ifc --lib
  contour_evaluation::support_probe -- --test-threads=1` (temporarily omit
  --locked only to update the local package dependency list). Inspect Cargo.lock: revert/resolve any unrelated
  package/version churn before continuing; then use --locked for every gate.
- [ ] Define packet schema `contour-support-probe-v1`: source/version/freeze
  metadata, original mesh coordinates/placements/batches/occluders and view/options,
  certified candidate spans with parallel support slots, separate statuses,
  analytic visibility expectations and measurements. Writer/parser enforce the
  spec's8MiB/24-case and geometric budgets, exact indices, finite values and
  strict supported version. View-coordinate catalogue/candidates are labelled
  separately from the original scene mesh coordinates. Do not serialize a fake production result.
- [ ] Write failing parser/visibility tests `rejects_invalid_or_stale_packet`,
  `ramp_depth_changes_real_visibility`,
  `self_occluder_is_not_ignored`,
  `packet_preserves_nonzero_view_origin_and_applies_placement_once`,
  `original_scene_occluders_and_support_slots_survive`, and
  `subpixel_occluder_is_a_recorded_raster_limit`. Use the x=0.75..1.25,
  depth1.5 broad occluder with the depth/sampling qualification in the spec.
- [ ] The core unit test calls visibility::visible on all recovered candidates
  together, preserving the original scene's occlude flags and one common
  raster frame. Private contributor indices index the parallel test support
  slots; no public Attribution records or derivation kinds are invented.
  Compare visible coverage with the independent oracle at the prespecified
  raster tolerance; never apply that tolerance to surface recovery.
- [ ] Add ignored producer test
  `contour_evaluation::support_probe::report::emit_support_probe` and ignored
  core test `engine::contour_visibility_probe::run_generated_packets`.
  Both require BIM_DRAWING_CONTOUR_SUPPORT_RUN_DIR. Producer creates a fresh
  run directory/manifest; consumer appends only its own results in a distinct
  subdirectory after hash/freeze verification. Unknown/partial/stale packets
  fail; refused producer cases are not silently presented as empty visibility.
- [ ] Implement verifier CLI `freeze RUN_DIR`, `check RUN_DIR`, and
  `accept RUN_DIR --producer-receipt PATH --consumer-receipt PATH`.
  Freeze explicit relevant tracked Rust/manifests/lock/fixtures/schema/verifier
  bytes and current code revision. Freeze metadata is stored beside the fresh
  payload directory, not inside a directory the producer must create. Check
  packet SHA256 before/after consumption. Record invocations/cwd/fresh receipt
  paths in the run manifest; require admitted, exit0, drain_confirmed, unique
  request_id, finished_utc after freeze and matching run IDs/input hashes in
  results. Receipts do not attest argv/cwd; do not infer unavailable fields.
  No build is
  launched by the verifier. Test altered packet/source, wrong receipt and
  missing final results with stdlib unittest.
- [ ] Execute sequentially, awaiting actual drain between commands:
  freeze; wrapped IFC `cargo test --locked -p bim-drawing-ifc --lib
  contour_evaluation::support_probe::report::emit_support_probe -- --ignored --exact --test-threads=1`;
  check; wrapped core `cargo test --locked -p bim-drawing --lib
  engine::contour_visibility_probe::run_generated_packets -- --ignored --exact --test-threads=1`;
  check and accept. Use distinct result-file receipts and the same frozen
  source/packet directory. Publish nothing on failure/BUSY/interruption.
  Commit the validated seam and selected small analytic packet.

## Task 4: Evidence, limits and adoption recommendation

**Files:** support_probe/report.rs; selected docs/verification/contour-support/
report.md, small SVGs and receipts. Other fixture updates only when a new
observed defect warrants a regression, not to make current output the oracle.

**Interfaces:** Consumes Task1/2 outcomes, Task3 accepted handoff and independent
oracles; produces the reviewable result and a separate production recommendation.

- [ ] Produce UV comparisons and depth-versus-t plots for the two ramps, support
  switch, occluder, edge-on case, holes and both depth modes. Show ambiguous/
  unsupported lengths, contributor alternatives, measured errors and work
  counts; no quality values for uncomputed cases. Inspect all selected figures.
- [ ] Separate prepared-geometry fidelity from successful recovery, including
  the large-extent IFC failure in #19. Test `faithful_mapping_does_not_claim_ifc_accuracy`:
  exact reconstruction of a deliberately distorted prepared mesh must not pass
  the independent original IFC dimensions. Keep negative outcomes explicit.
- [ ] After final source changes run wrapped `cargo test --workspace --locked`
  and wrapped `cargo clippy --workspace --all-targets --locked -- -D warnings`
  in separate turns; light format/diff/packet integrity checks as well. If a
  fix follows, rerun affected gates and regenerate the frozen two-stage evidence.
  Ordinary workspace success is not a substitute for the explicit ignored seam.
- [ ] Obtain one fresh whole-branch review and fix substantive findings with
  RED→GREEN plus the relevant final gates. Report exact versions/revisions,
  commands, receipts, retained artifacts/caches and actual limitations. Initial
  timings remain indicative; add no benchmark unless a decision requires one.
- [ ] State proceed-with-qualified-subset / upstream-extension-needed /
  research-only. Identify missing metadata if any and the smallest later
  optional contract proposal. No automatic upstream message, production switch
  or application rollout follows. Update relevant #2/#8/#11/#12 with actual
  evidence after execution; keep completed #10 as the first experiment's record.
- [ ] Review/merge locally into main in the repository root, push main and
  remove the obsolete own task branch after pin/worktree audit. Retain unique
  outputs/ and active consumer work. No new cache/checkouts are needed.

## Self-review of this plan

Task1's catalogue is the input to Task2; Task2's affine spans and support slots
are Task3 packet payload; Task3 frozen results qualify Task4 visibility claims.
All signatures refer to test-only records defined at their producing task.
The five Review Focus items have named tests. The core-private visibility
boundary has an explicit data handoff, not an assumed cross-crate call.
Support recovery, footprint completeness, source fidelity and opaque overlay
causation have separate meanings and decisions. No implementation is included
in the planning task.
