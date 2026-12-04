# IFClite Rust Contour Evaluation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. This plan is not authorization to start implementation.

**Goal:** Establish where the existing IFClite 30.0.0 projected-area contour helper improves or limits our projection, without changing production behavior.

**Architecture:** Add a test-only harness under bim-drawing-ifc, which already depends on the helper and can inspect prepared meshes internally. Compare independent expected footprints, helper rings and current SharedV2 output. Treat depth recovery and a production candidate interface as adoption decisions after the experiment.

**Tech Stack:** Rust, existing IFClite 30.0.0 and bim-drawing dependencies, standard-library report/SVG writing.

**Spec:** [Contour evaluation and kernel boundary](../specs/2026-12-04-ifclite-contour-evaluation-design.md).

Executed with user authorization on 4 December 2026. See the
[qualified fixture report](../../verification/ifclite-contour/qualification.md)
and [measurements](../../verification/ifclite-contour/report.md). This remains
a test-only experiment; no production contour provider was enabled.

## Global Constraints

- Change no production public API, profile, manifest, lockfile, CAD adapter or default.
- Keep SharedV2 and OcsLegacyV1 behavior unchanged. No OCS or IfcSheet build.
- Do not copy external source. Call the pinned dependency's public helper.
- All compilation/tests use the shared runner with --wait-seconds 3600.
- Reuse this project-local worktree and existing target/cache paths; no duplicate checkout/cache/profile.
- First qualification uses compiler1 and a conservative explicit 4 GiB estimate for the new context; do not lower it from a different measured context. No jobs2 estimate inferred from jobs1 evidence.
- Initial timings are indicative, not a benchmark. Request an exclusive prepared benchmark separately only if a performance decision requires it.

## Review Focus

- Large external coordinates: rebase in f64 before f32 conversion; preserve external frame identity (Task 2).
- An edge-on or cap-less clipped shell: no area does not establish no solid footprint or deleted source (Tasks 1–2).
- Split batches/repeated input and distinct coincident objects: preserve correct occurrence scope (Task 2).
- Thin details and sliver filtering: record loss against independent geometry rather than bless helper output (Task 2).
- Invalid coordinates/indices and OverBudget: explicit status, no partial-success claim or silent fallback (Task 1).

## Files and experiment interfaces

Modify only `crates/bim-drawing-ifc/src/lib.rs` to register
`#[cfg(test)] mod contour_evaluation;`.

Create under `crates/bim-drawing-ifc/src/contour_evaluation/`:

- `mod.rs`: test-only records, validation, invocation and fixture-driven tests.
- `fixtures.rs`: owned synthetic meshes and their independent expected boundaries.
- `compare.rs`: normalized boundary coverage/distance and topology checks.
- `ifc_cases.rs`: use private PreparedIfc data and existing small IFC fixtures.
- `report.rs`: opt-in Markdown/SVG report and explicit ignored report test.

Use the existing public ProjectionScene interface to expose the synthetic
meshes to the current core. Do not copy its projection math. IFC tests can read
private prepared geometry through this unit-test module; add no public loader
escape hatch.

Proposed test-only signatures (not a public API commitment):

```rust
fn probe(case: &ProbeCase) -> ProbeResult;
fn compare(case: &ProbeCase, probe: &ProbeResult) -> Comparison;
fn write_report(directory: &std::path::Path, rows: &[Comparison]) -> std::io::Result<()>;
```

`ProbeCase` owns a fixture ID, source PersistentId, object Identity, f32 positions,
u32 indices, Placement, f64 external frame origin, cut/depth and independently
specified expected boundary spans. First-slice cases are homogeneous in
part/material/presentation; mixed cases receive Unsupported explicitly.

`ProbeResult` holds `ProbeStatus`, f64 copies of the helper's f32 rings,
axis_min/max, input triangle/output ring and vertex counts, and indicative elapsed time.
`ProbeStatus` is `Contours | EmptyProjectedArea | InvalidInput | OverBudget |
Unsupported`. Preserve NoOutline's reason; never manufacture contour depth.
`Comparison` holds source/fixture keys, normalized expected/candidate/baseline
boundary metrics, topology checks, known non-comparable interior features,
status/reasons and timings. It is not a ProjectedView or a continuity claim.

## Task 1: Validated helper adapter and independent basic expectations

**Files:** lib.rs, contour_evaluation/mod.rs, fixtures.rs, compare.rs.

**Interfaces:** Consumes the exact helper signature in the spec. Produces
`probe`, `compare` and source-scoped experiment records for Tasks 2–3.

- [ ] Add independent box/L-shape expected boundaries and tests
  `xy_axis_and_ring_closure`, `reversed_winding_same_footprint`,
  `invalid_input_is_not_silently_skipped`, `empty_is_not_over_budget`, and
  `overlay_budget_is_reported`. Start with a stub; observe a real failed
  expected-boundary assertion before the implementation.
- [ ] Validate nonempty coordinate triplets, triangle triplets, finite values,
  valid indices and finite placement/frame values before the helper call.
  Use the helper's exported triangle cap in the over-budget fixture; repeated
  valid projected triangles above the cap exercise refusal before union.
- [ ] Evaluate placement/metres/rebasing once. For the supported downward XY
  case call ProjectionAxis::Z, flipped=false. Close rings last-to-first for
  comparison without mutating their stored representation.
- [ ] Compare normalized boundary coverage in both directions with 1e-4 m
  positional tolerance for metre-scale fixtures; also report actual maximum
  deviation and do not snap away measured error. Hole/area expectations use
  independently specified fixture fill topology, not ring order.
- [ ] Through the runner run `cargo test --locked -p bim-drawing-ifc --lib
  contour_evaluation -- --test-threads=1`; require the named basic tests pass.
- [ ] Commit this independently testable test-only adapter.

## Task 2: Architectural, scope and clipping qualification

**Files:** fixtures.rs, compare.rs, ifc_cases.rs, mod.rs.

**Interfaces:** Uses Task 1 records and helper invocation. Produces a qualified
comparison matrix, explicitly including limitations rather than false parity.

- [ ] Write failing tests for a horizontal-axis 24-sided cylinder (seen across
  its axis), a ring with a hole, planar retessellation and an asymmetric L.
  Expected footprint boundaries must be specified independently. Record current
  core missing exterior runs separately from legitimate interior creases.
- [ ] Write attribution/scope tests: split/reordered homogeneous batches,
  repeated triangle occurrences, and coincident distinct objects. Reassemble
  only one source/object occurrence at a time; incompatible part/material/style
  cases must report Unsupported. No scene-wide union.
- [ ] Test a 1 mm real detail/gap and very slender projected faces around the
  helper's filters. Report any feature loss; do not widen our acceptance
  tolerance until helper and expected output appear equal.
- [ ] Test rigid placement, millimetre-to-metre conversion and a large external
  origin rebased before f32 conversion. Compare the same evaluated geometry in
  the current core; do not feed a world offset through f32 twice.
- [ ] Add bounded test-only triangle clipping to the two horizontal depth
  planes. Name cases `sloped_body_crosses_depth_limit`,
  `tall_box_loses_projected_area_without_caps` and `coplanar_limit_contact`.
  Keep the second as an expected limitation of projecting a clipped shell:
  no automatic cap repair, solid-volume claim or absent-object conclusion.
  Declared partial/open geometry remains explicitly distinct from closed solids.
- [ ] Load existing `placed-walls.ifc`, `millimetre-walls.ifc` and
  `wall-with-opening.ifc` once per relevant case. Keep one object's homogeneous
  meshes together and retain model source/identity/anchor metadata. The
  experiment uses private data through cfg(test), not a new public mesh getter.
- [ ] Run the focused command from Task 1 through the runner; require geometric
  invariants and explicit limitation/status assertions pass. Then commit.

## Task 3: Reviewable report and adoption decision

**Files:** report.rs; create docs/verification/ifclite-contour/report.md and
selected small SVG artifacts only after execution.

**Interfaces:** Consumes Comparison records. Produces a human-readable report
and a bounded artifact directory; no CAD document or fake generator stamp.

- [ ] Implement `write_report` with standard-library output, escaped text and
  bounded artifacts. Add a test of frame/orientation labels for an asymmetric
  case so a mirrored picture cannot pass unnoticed. Use safe fixture IDs for
  filenames. SVG uses a common scale/frame for expected/helper/core overlays.
- [ ] Add ignored `contour_evaluation::report::emit_report`, enabled explicitly
  with BIM_DRAWING_CONTOUR_REPORT_DIR pointing to a fresh directory outside
  source inputs. Run `cargo test --locked -p bim-drawing-ifc --lib
  contour_evaluation::report::emit_report -- --ignored --exact --test-threads=1`
  through the runner, not a second implicit run of external models. Limit the
  report to the fixture matrix.
- [ ] Record independent expected/candidate/current-core results, topology,
  source scope, skipped/unsupported cases, precision and indicative timing.
  State that raw footprints do not yet qualify visibility, all feature edges,
  section regions or persistent identity. Inspect every selected SVG.
- [ ] Run `cargo test --workspace --locked` and strict workspace/all-target
  Clippy through separate runner turns only after final code changes. Reuse
  unchanged valid results; no OCS or WASM bundle qualification is claimed.
- [ ] Write an adopt/limit/reject conclusion: supported shapes, clipping/cap
  problem, depth recovery, missing interior features, grouping/material limits,
  cost and the smallest needed production contract extension. Update #10 with
  actual evidence, and #2/#8/#11/#12 where results affect their scope.
- [ ] Commit selected evidence, audit retained branches/worktree/cache reasons,
  and hand the decision to the user. No automatic production switch.

## Self-review of this plan

The experiment intentionally does not implement a production candidate provider,
depth reconstruction, new output derivation kind, optional region schema,
extrusion-profile input, continuity matcher, dimension anchors or OCS embedding.
Each is a later decision supported by the report. The five Review Focus cases
have explicit tasks/tests. No new dependency or public geometry accessor is
needed. Verify exact helper version and signatures again before implementation.
