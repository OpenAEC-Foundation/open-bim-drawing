# First shared floor-plan slice Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build one headless floor-plan projection crate that produces sourced straight cut/projected segments and compare it with the existing OCS and Suite generators on the same small frozen fixtures.

**Architecture:** Keep application BIM models/readers outside `bim-drawing`; borrow meshes and attribution ranges through `ProjectionScene`. Implement default visible output with direct attribution and preserve scene-level geometric edge aggregation. Compare through test-only exporters in the consumers, without replacing Suite's production Cut or OCS's CAD/XREF pipeline.

**Tech Stack:** Rust edition 2021; standard library only at runtime; `serde_json = "1"` as a development dependency for fixtures/reference files; Python standard library for freezing and checking comparison inputs; existing consumer Rust toolchains and caches.

**Spec:** [Input](../specs/2026-12-01-projection-input-design.md), [output](../specs/2026-12-01-projected-view-design.md), [consumer audit](../specs/2026-12-01-projection-consumer-compatibility.md), and [manual continuity examples](../specs/2026-12-01-projected-view-continuity-examples.md). The Scope section records the user's approved first-slice boundary; broader future capabilities in those documents are not automatically part of this implementation.

## Execution status — 2 December 2026

Tasks 0–5 and 8 are verified; the six Important findings from the single final review have failing regressions and passing corrections. Tasks 6/7 produced genuine seven-case reference exports with frozen original kernels, and their minimal patches are retained here. Consumer commits and broader application checks remain open. Task 9 core checks passed (42 Rust tests, 10 Python tests, Clippy, WASM library, executed example and formatting); complete application verification and integration/cleanup remain open. A lighter kernel harness is proposed, not implemented. See [verification](../../verification/first-floor-plan-slice.md) for precise evidence and deferred Minor findings. Checked steps use the recorded execution rulings where implementation test grouping differs from the original plan.

## Global Constraints

- Borrow existing buffers; do not introduce a comprehensive IFC/IFCX model, IFC parser, renderer or CAD dependency in the core.
- Straight segments, cut/projected roles and direct source/part/material/presentation attribution are the concrete output. No analytic curve API or automatic reconstruction from triangles.
- `EvidenceMode::None` is implemented first. `Derivations` returns an explicit unsupported-mode failure; no retained support archive or matching algorithm is required.
- Persistent source/object identity and source revision are distinct. Snapshot-local identity requires the explicit permissive policy and a diagnostic.
- Source attribution covers each entire output segment; partial overlaps must be split at contributor changes. Keep cut/projected roles separate in the core.
- First use scene-level geometric edge aggregation. Per-object contours, revised coincident-facet policy and hidden-line output are separate improvements.
- Proposed numeric values: edge snap `1e-4` m; minimum geometric/visible run length `1e-4` m; crease angle 20 degrees in radians; depth raster long side 2048 pixels, minimum pixel `1e-4` m, slack `0.02 + 4 * pixel_size` m. f64 reading/transforms/calculation require numerical comparison with the f32 source baseline; equivalence is not assumed.
- Preserve existing compiler/cache/feature/profile/target/test-thread settings. Every finite compile/test/check/Clippy command runs through `C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600`. Never nest it. A BUSY result leaves the check OPEN; administrative recovery is escalated immediately to the designated coordinator.
- Before the first heavy command, inspect registered build status and existing unwrapped heavy work. Restricted visibility does not prove that none exists. Do not stop other work.
- New library checks use its one resolved Cargo target/cache location. Consumer checks reuse their established locations; do not create duplicate review/build variants to evade locks.
- No production viewer, release build, Trunk bundle or performance benchmark is needed. A library-only WASM check has a concrete purpose: both consumers have web targets. It is not a GUI build or a claim of tested browser runtime behavior.
- No lower MSRV is claimed, and no new `rust-version` is invented. Use an existing toolchain compatible with the consumers; the audited Suite manifest declares Rust 1.96 and both consumers use edition 2021. Publication/MSRV qualification is a separate decision.
- The license/provenance gate in Task 0 precedes copying or adapting source. Do not assume either source header licenses all adaptations alike.
- Read applicable AGENTS.md in each actual checkout at execution. Upstream CI/required project checks remain requirements for changes there; this plan does not waive them.

## Review Focus

1. Uncovered Suite triangle ranges: preserve anonymous geometry with explicit local attribution or reject it under strict identity; never drop it (Tasks 1-2).
2. Same borrowed mesh used by different objects/placements: preserve distinct occurrences, while duplicate attribution of one exact occurrence does not inflate incidence (Task 3).
3. Geometry outside the view/slab and faces crossing its boundary: clip correctly, avoid invalid raster indexing and preserve occlusion behavior (Task 4).
4. An attribution atom shorter than the minimum run length: keep its source distinction inside an otherwise valid visible line (Task 5).
5. Reference files missing, stale or produced from changed source: fail the comparison, never skip it or bless hand-authored goldens (Tasks 6-8).

---

## Scope and completion boundary

This slice includes the crate, neutral scene access, validation, cut/feature/visibility stages, final attribution, six fixture families and actual reference exports from both consumers. It does not include production consumer adoption, IFC/IFCX readers, cut regions/hatches, dimensions, symbols, continuity matching or optional evidence implementation.

The first supported view is the world-aligned downward plan: right `[1,0,0]`, up `[0,1,0]`, forward `[0,0,-1]`; finite scene-local view origin and positive finite depth. Support arbitrary valid input batch affine placement and metre scale, and both F32/F64 position buffers. Requesting oblique/upward/rotated-view modes, a nonempty crop or seam groups fails explicitly in this first profile. Consumers can continue their existing crop/join behavior outside the compared slice. These are declared capability limits, not silent approximations.

Preserve material/style metadata without computing fills or choosing drawing standards. Honor independent cut/project/occlude flags. The default comparison mapping is the old shown-geometry behavior: participating physical geometry supplies all applicable roles; excluded geometry supplies none. Occluder-only behavior is independently tested, not described as an existing consumer feature.

The first implementation returns Complete for fully processed valid requests, including empty results, or ProjectionFailure for unsupported/invalid/checked-resource-failed work. No cancellation API is introduced; an interrupted process yields no accepted replacement result. Do not introduce partial-computation recovery just to exercise Completion::Partial. Keep the public representation reserved for a later explicitly qualified partial-output path.

The source-comparison exporters are adapters for a test interchange, not installed runtime ProjectionScene implementations. They construct the consumers' existing models from common prepared fixtures and call their original private projection functions. This checks mathematical output on the same data without adding an unpublished shared-crate dependency to either consumer. A real production model adapter, exact dependency pin and CAD/XREF migration follow in separate consumer contributions.

Core completion requires both reference exports and the comparison gate. A missing license decision or unavailable consumer build remains an open dependency; it must not be reported as a successful complete slice.

## File map

Paths below are relative to the named repository. Execution uses an isolated checkout via the worktree skill; planning does not create one. Resolve authorized consumer checkout paths before editing. Do not clone large repositories into this project or relocate their caches merely for convenience.

| Repository | File | Responsibility |
| --- | --- | --- |
| Open BIM Drawing | `Cargo.toml`, `Cargo.lock`, `.gitignore` | Workspace containing `crates/bim-drawing`; one default cache, ignored transient comparison receipts. |
| Open BIM Drawing | `crates/bim-drawing/Cargo.toml` | Crate metadata, edition 2021, approved license, dev-only serde_json. |
| Open BIM Drawing | `crates/bim-drawing/src/lib.rs` | Public modules and `project` entry point. |
| Open BIM Drawing | `crates/bim-drawing/src/input.rs`, `output.rs` | Contract types from the reviewed designs; no invented persistent geometry IDs. |
| Open BIM Drawing | `crates/bim-drawing/src/validate.rs` | Referential, layout, identity, transform and supported-profile validation. |
| Open BIM Drawing | `crates/bim-drawing/src/engine/mod.rs`, `source.rs` | Stage orchestration, owned source tables, attribution interning, metadata/coverage. |
| Open BIM Drawing | `crates/bim-drawing/src/engine/cut.rs`, `edges.rs`, `visibility.rs`, `consolidate.rs` | Focused geometry stages with tagged transient segments. |
| Open BIM Drawing | `crates/bim-drawing/tests/input_contract.rs`, `floor_plan.rs`, `consumer_parity.rs` | Input failures, meaningful public behavior and same-input source comparisons. |
| Open BIM Drawing | `crates/bim-drawing/tests/support/mod.rs`, `fixtures/cases.json`, `baselines/*.json` | Fixture scene adapter and small, versioned interchange data. |
| Open BIM Drawing | `scripts/compat_manifest.py` | Freeze/verify source and fixture hashes; never launches Cargo or a background process. |
| Open BIM Drawing | `scripts/tests/test_compat_manifest.py` | Small isolated filesystem/hash tests for rejecting changed reference inputs. |
| Open BIM Drawing | `docs/provenance/first-floor-plan-slice.md` | Approved source/license map and imported-source notices. |
| Open BIM Drawing | `docs/verification/first-floor-plan-slice.md` | Exact refs, commands, results, intended differences and unresolved gates. |
| OCS | `crates/ocs_io/src/ifc_plan/mod.rs` | Test-only child-module declaration. |
| OCS | `crates/ocs_io/src/ifc_plan/shared_floor_plan_compat.rs` | Test-only fixture-to-Mesh adapter and original-generator reference export. |
| Suite | `src/drawing.rs` | Test-only child-module declaration. |
| Suite | `src/drawing/shared_floor_plan_compat.rs` | Test-only fixture-to-Model adapter and original-generator reference export. |

The upstream helpers use their existing serde_json dependency. They need no bim-drawing dependency, no Cargo patch, no new production feature and no temporary absolute-path manifest edit. Each exporter is a deliberately ignored utility test in ordinary consumer test runs; the separately required export command explicitly executes it with `--ignored --exact` and must run one test. Ordinary parser/adapter tests remain unignored. Their selected source patches/commits are part of reproducible comparison evidence; retain no whole build/cache archive.

## Fixture interchange fixed by this plan

Define the schema in Task 1 before either exporter is written. `cases.json` has
`schema: 1` and a `cases` array. Each case contains:

- `id`: unique nonempty string.
- `sources`: records `{id, revision}`; `objects`: `{source, id, persistent}`;
  `materials`: `{source, id, persistent}`. References are zero-based indices;
  persistent IDs use scheme `fixture`, and test source/object keys print as `S:A`.
- `meshes`: `{positions, indices}` with flat prepared metre/Z-up f32 coordinates
  and u32 triangle indices. Test exporters consume exactly these values.
- `batches`: `{mesh, triangles, object, part, material, cut, project, occlude,
  tone, cut_style, projected_style}`; `triangles` is `[start,end]` in triangle
  ordinals, nullable part/material/styles follow the contract, tone is `normal`
  or `faint`. The common legacy parity cases use participation expressible by
  the old generators; flag-specific extensions are core-only tests.
- `view`: `{origin_metres, depth_metres}` with the fixed downward basis;
  `compare_roles`: an array containing `cut`, `projected` or both.

The core test fixture adapter exposes these prepared arrays with identity batch
placement. Unit tests separately construct transformed/F64 scenes, unsupported
requests and metadata edge cases. They are not falsely treated as reference
loader/evaluation tests. A reference file contains schema, consumer/base SHA,
source/helper/fixture SHA256 hashes, profile values, source-attribution capability,
and per-case cut/projected lines `{ends_metres, sources}`. `sources` is an exact
sorted full-key list for OCS and null for Suite's coordinate-only reference.
No generated reference is hand-filled from expected new-core output.

## Shared test and stage interfaces

The public entry point is `pub fn project(request: ProjectionRequest<'_>) -> ProjectionResult`.
All public input/output field names follow the reviewed specs. Derive Clone/Copy/Eq/Hash only where valid; validators enforce invariants instead of relying on public-field construction.

Test support exposes `FixtureScene::case(id: &str) -> FixtureScene` and
`FixtureScene::request<'a>(&'a self, result_id: &'a str) -> ProjectionRequest<'a>`.
It owns fixture buffers/metadata while implementing ProjectionScene with borrowed views. Result IDs supplied by different calls are distinct; they are not matching keys. It also exposes `lines(&ProjectedView, ProjectionRole) -> Vec<[[f64;2];2]>` and `sources_at(&ProjectedView, [f64;2]) -> Vec<String>` for fixture assertions. `sources_at` resolves all covering segment contributions to full source/object keys; it never consults optional derivations.

Internal shared types in `engine/mod.rs`:

```rust
pub(crate) struct RawSegment {
    pub ends: [[f64; 3]; 2], // u, v, depth
    pub contributors: Vec<crate::output::AttributionIndex>,
}

pub(crate) struct StageOutput {
    pub segments: Vec<RawSegment>,
    pub diagnostics: Vec<crate::output::Diagnostic>,
}

pub(crate) struct VisibilityOutput {
    pub stage: StageOutput,
    pub evaluation: crate::output::VisibilityEvaluation,
}

pub(crate) struct ConsolidationOutput {
    pub segments: Vec<crate::output::DrawingSegment>,
    pub diagnostics: Vec<crate::output::Diagnostic>,
}
```

`engine::source::SourceTables` owns sources, objects, materials and interned attributions with the field types in ProjectedView. `build_tables(scene: &dyn ProjectionScene) -> SourceTables` runs only after validation. It maps dense input handles to result indices consistently; it does not retain mesh buffers. Stages below receive `&mut SourceTables` when creating attribution records. Exact internal numeric containers/allocation strategies are left to the implementer; bulk geometry access remains inside batches, not virtual per-point calls.

### Task 0: Freeze provenance, source baseline and execution context

**Files:** Create `docs/provenance/first-floor-plan-slice.md`; initialize `docs/verification/first-floor-plan-slice.md`.

**Interfaces:** Produces the approved license/source map and explicit frozen baseline required by every source-import task.

- [x] Record Suite `50bae3d24f4df55fe47ed739ac4cf4d2c826fa96` and OCS `f50150bf4bda58d18b9e7376ae480d23ede67721`, their relevant source/header hashes, and the proposed extracted functions from drawing.rs/ifc_plan/section.rs.
- [x] Record the published license and user rightsholder grant (approved execution ruling supersedes a bespoke maintainers' agreement). Record evidence, chosen package license and required notices. Suite-origin LGPL and the OCS adaptation's GPL headers must not be silently blended or relicensed. This is a reviewable administrative gate, not a fabricated unit test. If evidence is absent, mark OPEN and do not import/adapt implementation code; planning itself can finish.
- [x] At execution, invoke the worktree skill and resolve one authorized core worktree plus existing/managed consumer worktrees. Read their instructions and record actual branches, heads, paths and resolved caches. If current source differs from the pins, refresh the comparison deliberately and record why; do not silently substitute main.
- [x] Inspect existing build/process coordination before the first heavy check. Use the same installed runner and wait policy for every compilation in this plan. No worktree/build is created during plan preparation.
- [x] Review/commit only the provenance and execution records; proceed to Task 1 only when the source-import gate is satisfied. No public issue message, PR or push is implied by this plan.

### Task 1: Validated public contract and a useful empty result

**Files:** Create root/crate manifests, Cargo.lock, `.gitignore`, `src/lib.rs`, `input.rs`, `output.rs`, `validate.rs`, `engine/mod.rs`, `engine/source.rs`, `tests/input_contract.rs`, `tests/support/mod.rs`, `tests/fixtures/cases.json`.

**Interfaces:** Produces the public `project` signature, spec types, SourceTables/test helpers, and
`validate(request: &ProjectionRequest<'_>) -> Result<(), ProjectionFailure>`.
Until geometry stages exist, nonempty supported work must fail explicitly rather than return falsely empty output.

- [x] Create only the minimal manifests and empty lib needed to compile a failing test, with edition 2021 and the Task 0 approved license. Add dev-only serde_json, not projection bodies. Define the schema above and the initial empty/invalid fixture support within this same tested task.
- [x] Add failing input tests named `invalid_index_is_failure`, `strict_identity_rejects_local`, `strict_identity_rejects_unattributed_range`, `unsupported_modes_fail_explicitly`, and `empty_view_is_complete`. Assert error codes, not English message strings: `input.invalid_reference`, `input.invalid_buffer`, `input.nonfinite_geometry`, `input.invalid_placement`, `input.local_identity_forbidden`, and `input.unsupported_request`. Include malformed lengths, NaN, zero/negative scale and singular placement. The unsupported test covers crop, noncanonical view basis, seam groups and Derivations mode. Positive geometry-preservation tests under permissive identity belong to Task 2.
- [x] Make `empty_view_is_complete` assert empty segments, bounds None, derivations None, Complete status, preserved source/object tables and coverage NotRequested for unrequested roles. Strict rejection must not be disguised as an empty successful result.
- [x] Run the focused red check; confirm the intended missing API/assertion fails, not a network/toolchain accident:

```powershell
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: input contract" -- cargo test -p bim-drawing --test input_contract
```

- [x] Implement the minimal contract/validation. No declared MSRV or runtime dependencies. Ignore `/target/` and `/outputs/compat/`, preserving any existing cache configuration. Capture full numerical options and generator semantic-profile identity in successful results. Emit the already specified `identity.snapshot_local` warning when an allowed participating local object is actually processed; that positive path is tested in Task 2.
- [x] Rerun the same check; require every named test to run and pass, with no silent skip. Generate/retain Cargo.lock once dependencies resolve; subsequent checks use `--locked`.
- [x] Commit: `feat: add validated projection input and owned output contracts`.

### Task 2: Sourced cut-plane intersections

**Files:** Create `src/engine/cut.rs`, `tests/floor_plan.rs`; modify engine orchestration, source tables and fixture helpers/data.

**Interfaces:** Consumes Task 1. Produces
`cut(request: &ProjectionRequest<'_>, tables: &mut SourceTables) -> Result<StageOutput, ProjectionFailure>`.

- [x] Write `box_cut_is_sourced`: use a unit box with corners x/y/z in `[0,1]`, view origin `[0,0,0.5]`, depth 1, cut enabled and projected/occlusion work disabled for this stage. Assert the cut-line union is exactly the square perimeter at x/y 0 and 1 within `1e-4` m; every span identifies source `S`, object `A`, CutIntersection and Cut role. Triangulation subdivision count is not the expected result.
- [x] Add `cut_material_and_style_survive`: two attributed ranges of one object retain their distinct material/style attribution; supplying a style requires the matching catalog context. Add coplanar/tangent/degenerate cases according to the input spec's stated cut policy.
- [x] Add `local_identity_is_diagnosed` and `unattributed_layer_range_is_preserved_when_allowed` using actual cut geometry and permissive identity mode. Assert the visible cut survives, its identity remains SnapshotLocal and `identity.snapshot_local` identifies the affected object. This completes Review Focus 1 without requiring an unimplemented geometry stage to return success in Task 1.
- [x] Run the red check:

```powershell
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: sourced cuts" -- cargo test -p bim-drawing --locked --test floor_plan box_cut_is_sourced -- --exact
```

- [x] Implement triangle reading, affine/unit/view conversion and the agreed plane intersection, carrying attribution with each transient segment. Read f32/f64 buffers without a second persistent BIM mesh. Do not create fill loops, hatch geometry or persistent line IDs. A projected request remains unsupported until Tasks 3-4 are complete.
- [x] Run `cargo test -p bim-drawing --locked --test floor_plan` through the same runner prefix and `--wait-seconds 3600`; require the cut/material/policy tests to pass.
- [x] Commit: `feat: generate source-attributed floor-plan cuts`.

### Task 3: Geometric feature edges with stable attribution under batching

**Files:** Create `src/engine/edges.rs`; modify fixtures/helpers and source tables only as required.

**Interfaces:** Consumes validated batches/SourceTables. Produces
`feature_edges(request: &ProjectionRequest<'_>, tables: &mut SourceTables) -> Result<StageOutput, ProjectionFailure>`.

- [x] Write unit tests `edges::tests::flat_quad_has_no_triangulation_diagonal`, `edges::tests::creased_faces_keep_the_crease`, `edges::tests::batch_partition_does_not_change_edges`, and `edges::tests::shared_mesh_preserves_distinct_occurrences`. Assert a planar two-triangle quad has its four outer edges and no diagonal; use a 90-degree face meeting for the crease test, well beyond the 20-degree threshold.
- [x] Use the quad `(0,0,-1),(1,0,-1),(1,1,-1),(0,1,-1)` with indices `[0,1,2,0,2,3]`, view origin zero and depth 2. For the crease use faces `[(0,0,-0.5),(1,0,-0.5),(0,1,-0.5)]` and `[(1,0,-0.5),(0,0,-0.5),(0,0,-1.5)]`; the shared horizontal edge must survive. This avoids accidentally testing a crease seen end-on as a point.
- [x] Make the occurrence test include two objects borrowing one mesh at different placements and one duplicated attribution range of the exact same object/mesh/placement. Different objects remain distinct; a duplicate range must not inflate incidence. Separately supplied coincident meshes follow the explicitly recorded baseline policy and retain source attribution.
- [x] Run red then green using this command:

```powershell
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: feature edges" -- cargo test -p bim-drawing --locked --lib engine::edges::tests
```

- [x] Implement scene-level welded edge collection, boundary/crease classification and slab clipping using the agreed source baseline. Keep per-edge contributor sets; do not infer them from flattened final lines. Record ambiguous-topology diagnostics rather than inventing stable features. Do not add a per-object contour switch.
- [x] Commit after the focused tests pass: `feat: extract attributed floor-plan feature edges`.

### Task 4: Depth-raster visibility and independent participation

**Files:** Create `src/engine/visibility.rs`; modify `tests/floor_plan.rs`, fixtures/helpers and engine orchestration.

**Interfaces:** Consumes Task 3 edges and reads occluding triangles from the same frozen request. Produces
`visible(request: &ProjectionRequest<'_>, edges: Vec<RawSegment>) -> Result<VisibilityOutput, ProjectionFailure>`.

- [x] Add `below_cut_projects`: a box wholly below the cut has no Cut-role geometry and has projected outer geometry with its source. Add `near_face_hides_back_edge`: an edge at depth 1 is covered over an interior interval by an occluder at depth 0.1, with separation well beyond the declared depth bias. Assert the middle is absent and both remaining visible spans retain only the edge's source, never the occluder's source.
- [x] Add `occluder_only_emits_no_own_lines`, `crossing_slab_faces_are_clipped`, `outside_faces_do_not_index_outside_raster`, and `empty_projection_is_complete`. The crossing test has a triangle crossing the near plane and another crossing the far depth plane; no illegal raster reads or invented cut/crop boundary lines are permitted.
- [x] Run the focused red/green check:

```powershell
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: visibility" -- cargo test -p bim-drawing --locked --test floor_plan
```

- [x] Implement the existing depth-raster approach with the pinned resolution/bias/sampling behavior and source tags on surviving fragments. Record actual raster dimensions/origin/pixel/bias/sampling values. Clamp/check indices, detect allocation overflow and return failure on invalid/resource-limited work. Do not implement hidden-line drawing or retained derivation evidence.
- [x] Commit after the named visibility tests pass: `feat: project visible edges with preserved source attribution`.

### Task 5: Final visible output, overlap attribution and placement invariance

**Files:** Create `src/engine/consolidate.rs`; finish `project` orchestration and extend `tests/floor_plan.rs`/fixtures.

**Interfaces:** Consumes cut/visible StageOutputs and SourceTables. Produces
`consolidate(request: &ProjectionRequest<'_>, cut: Vec<RawSegment>, projected: Vec<RawSegment>, tables: &SourceTables) -> Result<ConsolidationOutput, ProjectionFailure>`
and the complete supported `project` path.

- [x] Add `coincident_cut_collects_both_sources` and `partial_overlap_has_exact_sources`. Use vertical triangles yielding cut intervals A=`[0,6]` and B=`[4,10]` at y=0, z=0. One exact construction uses A vertices `(0,0,-1),(0,0,1),(12,0,1)` and B `(4,0,-1),(4,0,1),(16,0,1)`. Assert:

```rust
assert_eq!(sources_at(&view, [2.0, 0.0]), ["S:A"]);
assert_eq!(sources_at(&view, [5.0, 0.0]), ["S:A", "S:B"]);
assert_eq!(sources_at(&view, [8.0, 0.0]), ["S:B"]);
assert!(view.derivations.is_none());
```

- [x] Add `short_attribution_atom_is_not_erased` directly against consolidation, with valid long raw spans A=`[0,1]`, B=`[0.5,2]`, C=`[0.50005,2.5]`. The atom `[0.5,0.50005]` must exist with contributors A/B and not C, even though its length is below `1e-4` m. Inspect the atom endpoints/contributor set directly; do not make a boundary-tolerant point query that hides the distinction. All input spans exceed the minimum run length, so this test isolates post-threshold provenance atomization.
- [x] Add `cut_and_projected_roles_do_not_collapse`, `conflicting_styles_are_retained_and_diagnosed`, `reordered_input_handles_keep_source_keys` and `rebasing_and_units_preserve_world_lines`. For rebasing use external scene origin `[1000000,2000000,0]`; shift it by `[10,0,0]` while subtracting 10 from local positions and view-origin x. Compare reconstructed external cut endpoints. A millimetre input with scale `0.001` must equal the corresponding metre scene. Cover both position buffer precisions.
- [x] Run red/green with the Task 4 floor_plan command and the focused unit group `cargo test -p bim-drawing --locked --lib engine::consolidate::tests`, each through a separate runner admission with `--wait-seconds 3600`.
- [x] Implement role-separated overlap atomization, attribution interning/conflict diagnostics, bounds, complete object coverage and generation metadata. Do not retain source depths, pre-crop supports, link tables or maximal hidden-support normalization for None mode. All supported public fixture tests now pass.
- [x] Commit: `feat: assemble directly attributed visible projection output`.

### Task 6: Frozen OCS reference exporter

**Files:** In OCS, modify `crates/ocs_io/src/ifc_plan/mod.rs` only for a `#[cfg(test)] mod shared_floor_plan_compat;` declaration and create the named child file. In Open BIM Drawing, create `scripts/compat_manifest.py`, `scripts/tests/test_compat_manifest.py` and the small interchange/schema documentation under `docs/verification/first-floor-plan-slice.md`.

**Interfaces:** A utility test named `ifc_plan::shared_floor_plan_compat::export_reference` reads paths from `BIM_DRAWING_COMPAT_MANIFEST` and `BIM_DRAWING_COMPAT_OUTPUT`. It maps fixture objects to unique temporary Mesh.source numbers, calls the existing `section::plan_at`, then maps exported source numbers back to full fixture source/object keys. It does not call the shared generator. It is marked `#[ignore = "explicit frozen reference export; run with --ignored --exact"]` so ordinary consumer checks do not need export paths; the required slice command below executes it explicitly.

- [ ] First write isolated tests `test_changed_fixture_is_rejected`, `test_changed_kernel_is_rejected`, `test_changed_helper_is_rejected` and `test_unreviewed_source_change_is_rejected`. Use temporary files/synthetic repository metadata, never mutate an active consumer checkout for these tests. Verify a freeze followed by a byte change is rejected; a reviewed unchanged snapshot verifies successfully.
- [ ] Run those tests red, implement the standard-library manifest tool with commands `prepare` and `verify`, then rerun green. `prepare` records repo HEAD, exact hashes of original kernel/helper files and their allowed test-only patch, fixture bytes and run-specific output path. `verify` rechecks after export. The tool never launches a build, changes refs or assumes a queued job ran. Use:

```powershell
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: reference freeze checks" -- python -m unittest discover -s scripts/tests -p test_compat_manifest.py -v
```
- [ ] Write the exporter test to fail when either required environment path is absent, the fixture schema/version is wrong, a source number cannot be resolved, or the manifest does not describe the pinned base plus recorded test-only additions. The explicit `--ignored --exact` invocation must not silently return early; ordinary consumer test runs intentionally omit this utility. Add regular parser tests for bad schema/unresolved sources. A missing environment produces the expected first red export run; then prepare the manifest and rerun.
- [ ] Freeze the original projection file bodies before/after export. Verify the pinned original file bytes with only the exact reviewed test-child declaration addition removed; a broad filename allowlist is not proof that the original algorithm is unchanged. Record the exact helper patch hash too. Both consumers receive the same Task 1 prepared f32 snapshot. Placement/F64 invariants are core tests, not consumer-loader parity.
- [ ] Export schema 1 includes consumer/base SHA, kernel/helper/fixture SHA256 hashes, declared numeric profile, case/role line arrays and source sets where the original generator supplies them. The OCS raw cut/projected groups are exported before CAD exact-endpoint role precedence. Include that distinction in the manifest.
- [ ] From the authorized OCS checkout, export using:

```powershell
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "OCS: floor-plan reference" -- cargo test -p ocs_io --locked --lib ifc_plan::shared_floor_plan_compat::export_reference -- --ignored --exact
```

- [ ] Verify nonzero executed-test count, success, authoritative runner completion, post-export source/fixture hashes and expected case count. Copy the small actual export to `crates/bim-drawing/tests/baselines/ocs-f50150bf.json`. Retain the selected test-adapter patch/commit and manifest, never a full consumer checkout/cache archive. Commit OCS's test-only source/evidence under its project rules; no production dependency change or public push is implied.

### Task 7: Frozen Suite reference exporter

**Files:** In Suite, modify `src/drawing.rs` only for the test child declaration and create `src/drawing/shared_floor_plan_compat.rs`. Reuse the manifest/schema tool from Task 6; add no shared-crate dependency.

**Interfaces:** Utility test `drawing::shared_floor_plan_compat::export_reference` uses the same environment paths/schema and explicit-ignore policy as Task 6, builds existing Model/Layer objects with element ranges and calls original `drawing::plan_at` with Shown::all(). Source tables in inputs are preserved in the interchange; Suite's existing coordinate-only output must not be falsely labeled as independently sourced reference output.

- [ ] Add a red exporter test with the same fail-closed environment/schema/freeze checks as Task 6. Construct Layer buffers and convert index offsets correctly; include uncovered-layer-range input in a separate adapter test.
- [ ] Export the same geometry fixture family with source capability marked unavailable for Suite's original line lists. Compare cut and visible projected geometry/roles, not guessed per-line source attribution. Do not invoke CutJob hatching, replace Fill regions or claim material/join/view-mode integration from this test.
- [ ] Prepare the Suite freeze manifest and run from its checkout, preserving its original default features:

```powershell
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "Suite: floor-plan reference" -- cargo test -p open-3d-viewer --locked --lib drawing::shared_floor_plan_compat::export_reference -- --ignored --exact
```

- [ ] Verify actual completion/test count and post-export hashes. Copy the actual output to `crates/bim-drawing/tests/baselines/suite-50bae3d2.json`. Retain the minimal adapter source patch/commit and manifest; document that the full Suite Cut integration remains a later contribution.
- [ ] Complete applicable Suite checks for the test-only change. The inspected CI uses release tests and WASM checks; local project rules determine which are required for this bounded change. Do not change their profiles/features/targets or run only a lighter command and describe it as the required gate.
- [ ] Commit the test-only helper/evidence according to Suite's repository instructions, without publishing or migrating production drawing paths.

### Task 8: Same-input semantic comparison and explicit differences

**Files:** Create `crates/bim-drawing/tests/consumer_parity.rs`; finalize fixture/reference parsers in `tests/support/mod.rs`; update verification/provenance records.

**Interfaces:** Test `consumer_parity` reads both recorded schema-1 baselines, verifies their identities/hashes and compares the new core on those exact fixtures. This is same-input regression comparison, not old/new revision correspondence or a CAD continuity matcher.

- [x] Add failing tests `both_reference_exports_are_required`, `changed_fixture_hash_fails_closed`, `cut_geometry_matches_consumers`, `visible_geometry_matches_consumers` and `ocs_source_intervals_match`. A missing/stale export fails; there is no skip flag or fallback to hand-written output.
- [x] Canonicalize straight geometry for comparison by role and collinear interval coverage, removing only harmless endpoint direction/order/subdivision differences. For OCS also compare full source sets on each overlap interval. For Suite separately test new-core source attribution against authored fixture expectations, since the old line output lacks that information. Do not infer identity merely from numeric runtime handles.
- [x] Compare coordinates using the declared `1e-4` m edge-snap scale on these small prepared fixtures; material/style/source sets must match their exact expected records. If f32/f64 arithmetic or raster sampling causes a substantive mismatch, record/resolve the numeric policy before accepting it. Do not widen tolerances to hide missing or newly visible geometry. Check independent source-ID preservation even where geometry coverage is equal.
- [x] Run the red/green comparison gate:

```powershell
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: consumer parity" -- cargo test -p bim-drawing --locked --test consumer_parity
```

- [x] Document intended adapter-level differences: valid empty core results versus OCS command errors; role-separated core records versus OCS CAD precedence; and typed metadata versus coordinate-only Suite lines. No unexplained kernel difference is accepted as parity. Existing duplicate/coincident behavior can be recorded as a known baseline limitation rather than silently fixed here.
- [x] Commit generated small references, comparison tests and their provenance: `test: compare shared floor plans with frozen OCS and Suite references`.

### Task 9: Complete verification, usage example and handoff

**Files:** Modify README; create `crates/bim-drawing/examples/floor_plan.rs`; finalize `docs/verification/first-floor-plan-slice.md`, provenance notices and this plan's checkboxes.

**Interfaces:** Produces a usable crate and a self-contained example exercising `project` with an in-memory scene; no file loader, GUI or persistent drawing editor.

- [x] Add the example using one small box fixture expressed directly in Rust, print counts and source keys, and document supported/unsupported requests, strict/local identity policies, source-licensed provenance, None evidence default and remaining consumer boundaries. Do not claim optional evidence, curves, regions, browser runtime tests or stable CAD updates exist.
- [x] Run formatting once after final edits, then the required native checks separately so each heavy command releases the shared slot:

```powershell
cargo fmt --all -- --check
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: native tests" -- cargo test --workspace --locked
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: clippy" -- cargo clippy --workspace --all-targets --locked -- -D warnings
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: wasm library check" -- cargo check -p bim-drawing --lib --locked --target wasm32-unknown-unknown
python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "bim-drawing: floor-plan example" -- cargo run -p bim-drawing --locked --example floor_plan
```

- [x] The library-only WASM target is the one justified extra target. If unavailable, install/prepare it through the same coordinated finite-command policy; leave the check open if that cannot complete. Do not substitute a production web bundle. Verify the example actually runs, reports nonempty cut geometry and source `S:A`, and uses None evidence; successful compilation alone is not proof of its runtime output.
- [ ] Finish required checks for modified consumer helpers under their actual repository rules. Record the original command, source/ref/profile, real result, runner receipt and any blockers. The audited OCS CI command is `cargo test --workspace --locked`; Suite's includes `cargo test --release --locked` and web checks. Do not invent a universal reduced gate or mark an unrun required check passed.
- [x] Self-review fixture families against the scope: cut, below-cut projection, occlusion, overlap/provenance, units/origin and valid empty output. Confirm all default results have no retained derivation data, and unsupported evidence/crop/seams/view modes fail explicitly. Reuse unchanged verification results instead of generating extra profiles or full rebuilds.
- [ ] Audit own and other local/remote task branches and worktrees in all repositories used, including pins/open PRs and unique material. Retain active shared caches and exact regeneration evidence. Remove only own obsolete worktrees/refs after integration or verified source-only replacement; other tasks' leftovers require explicit authorization. Never archive whole caches or stop other jobs.
- [ ] Report exact commits, generated-reference provenance, checks that ran, unresolved gates, and retained worktrees/caches with their reason. No runtime-parity success is reported until both real consumer exports and Task 8 pass. Production adoption/publishing is a subsequent explicit task.

## Execution notes and self-review

- Task dependencies: 0 -> 1 -> 2 -> 3 -> 4 -> 5; exporter Tasks 6/7 use the frozen fixture schema from Task 1 and precede 8; all precede 9. Native sequential execution is recommended because tasks share source-table and geometry-stage invariants, and consumer builds are substantial. Subagent-driven implementation remains an explicit alternative chosen by the user, not an automatic parallel-build instruction.
- A license decision can block code extraction without blocking review of this plan. No source was imported, crate scaffolded, test compiled or consumer changed while writing it.
- Coverage mapping: public contract/identity/unsupported modes -> 1; cut/material metadata -> 2; adjacency/occurrences -> 3; visibility/slab/occluders -> 4; interval provenance/frames/output -> 5; source evidence -> 6/7; actual same-input comparison -> 8; build/portability/consumer checks/docs/cleanup -> 9.
- The manual continuity examples remain design inspections. This plan adds generator regression tests and same-input comparisons only, not a continuity test implementation.
- Before implementation, review this plan and select native or subagent-driven execution. Any unresolved license/checkout/project-check requirement remains explicit rather than being bypassed to claim the slice complete.
