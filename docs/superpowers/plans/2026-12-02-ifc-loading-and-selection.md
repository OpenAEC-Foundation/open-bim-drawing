# IFC preparation and depth-range selection implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans for sequential inline execution. Steps use checkbox (`- [ ]`) syntax for tracking. Preserve the user's earlier inline execution preference; one fresh whole-change review at the end, not reviewers per task.

**Goal:** Deliver `bim-drawing-ifc` with reusable prepared IFC geometry, safe object-level depth filtering and an updated actual OCS evaluation viewer.

**Architecture:** A sibling reader owns geometry and metadata; each `PreparedPlan` borrows it and binds selection to its view. The existing dependency-free core handles projection. OCS keeps UI and CAD output.

**Tech Stack:** Rust edition 2021, existing core, IFClite `=30.0.0`, `sha2 = "=0.11.1"`, existing Python/PowerShell preview tooling and OCS web pipeline.

**Spec:** [Approved-scope design proposal](../specs/2026-12-02-ifc-loading-and-selection-design.md). User review of these documents precedes implementation.

## Global constraints

- Implement optimization A only. No selective tessellation B, IFCX, new edge policies, general BIM model, geometry repair, disk cache or new UI workflow.
- Keep `bim-drawing` free of runtime dependencies and independently testable. New reader profile: `OcsCompatibleV1`; existing numeric defaults unchanged, comparison tolerance `1e-4` m, caller boundary margin `1e-4` m.
- All heavy commands use `python C:\Users\bjorn\.codex\tools\build-slot\build_slot.py run --wait-seconds 3600 --label "..." -- <command>` in the original working directory. Examples below show payloads; use the full wrapper every time. BUSY leaves gates OPEN; administrative blockers go to the coordinator. No nesting, live Job slicing, arbitrary cache/profile/feature variants, process stops or global compiler settings.
- Reuse core and existing task-owned OCS checkout/caches after confirming no conflicting active work. Keep live viewer PID 18384/dist until verified replacement. Choose a separate staging output only for the concrete replacement need, not another compiler target directory. Preserve native/WASM configuration and the dev-main/release-worker web pipeline.
- Verify function-level source license coverage before adapting loader code. User's existing LGPL choice/own-author grant stands; preserve third-party notices. Do not reopen a blanket bespoke-agreement requirement.
- No production migration/default feature change, push, merge, PR or Suite build. Audit own/other task refs and worktrees at resumption and handoff; report unresolved blockers and runtime versus compiler-cache retention separately.

## Review focus

1. Local/absolute coordinates, millimetre units and large anchors must not reject relevant geometry: Task 1/2 tests.
2. Cross-storey columns/stairs and occluder-only effects must survive filtering: Task 2/3 tests.
3. Boundary contact, unknown bounds and invalid geometry outside the requested slab must not become silent loss: Task 1/2 tests.
4. Compact lookup remapping must preserve one object's multiple batches and stable source/object keys: Task 2/3 tests.
5. Repeated settings must reuse geometry without reloading and receive distinct result IDs; full versus filtered comparisons must prove actual exclusion, not only equality: Task 2/4 tests.

## Task 0: Freeze sources and usable comparison inputs

**Files:** create `docs/provenance/ifc-preparation.md`, `crates/bim-drawing-ifc/tests/fixtures/README.md`, `docs/verification/ifc-preparation.md`.

**Interfaces:** pinned OCS loader/helpers and current shared adapter are the extraction reference; existing genuine seven-case core baselines are immutable.

- [ ] Inspect relevant OCS loader, storey/identity helpers and upstream result failure counters; record pin/hash/authorship/notices and dependency versions. Record any uncovered third-party changes rather than assuming ownership of the whole module.
- [ ] Retain licensed copies or deterministic source references for the three tiny OCS IFC fixtures. Author additional small IFC fixtures for millimetres, nonzero placements/georeferencing and a crossing-storey column/stair. Record hashes; no customer models.
- [ ] Capture current preview geometry/source coverage on the three existing fixtures at cuts 0.8, 1.2 and 2.4 m with depth 3 m using the current successful adapter test path. Reuse its passing result if source/config/dependencies are unchanged. Expected: same verified nine combinations; no fabricated golden files or unqualified record-count parity.
- [ ] Record existing core/consumer branches, live viewer path and pending old application gates. Commit provenance/fixtures/docs only after source coverage is established; no builds needed solely for plan preparation.

## Task 1: Own the prepared IFC geometry and expose immutable metadata

**Files:** modify root `Cargo.toml`/`Cargo.lock`; create `crates/bim-drawing-ifc/Cargo.toml`, `src/{lib,types,load,admission,storeys,scene}.rs`, `tests/loading.rs` and private `src/test_support.rs`.

**Interfaces:** implement the design's `IfcSourceDescriptor`, load/report/error/metadata types and `load_ifc`; `PreparedIfc` privately owns buffers, object/mesh mappings, anchor, source digest, storeys and per-object AABBs.

- [ ] Write `loading.rs` RED tests: `invalid_step_is_error` checks `ifc.invalid_step`; `raw_bytes_determine_revision` compares BOM/non-BOM inputs' SHA256 while geometry agrees; `metres_and_millimetres_preserve_world_geometry` checks the same reconstructed metre bounds; `placed_model_preserves_anchor_and_storeys` checks actual fixture coordinates/elevations; `opening_cutters_survive_output_exclusions` checks the wall's hole remains; `header_only_and_truncated_data_are_errors` and `malformed_record_is_error` assert `ifc.invalid_step`; `empty_model_is_valid` checks a supported IFC with no drawable products returns an empty model, not an invalid-file success.
- [ ] Add private conversion RED tests `invalid_index_is_rejected_before_selection`, `nonfinite_geometry_is_rejected`, `refused_units_are_not_defaulted`, `reported_geometry_failures_are_errors`, `missing_globalid_remains_snapshot_local`, `duplicate_globalid_is_error`. Assert the stable spec error codes and affected STEP identity where available. Feed constructed backend conversion inputs for failure counters; don't rely on an accidental tessellator failure.
- [ ] Run `cargo test -p bim-drawing-ifc --test loading` and the private unit group, initially with only enough crate scaffolding to compile the tests. Expected RED: missing loader/conversion behavior, not tool/network errors.
- [ ] Implement `check_step_envelope` and the load APIs with the exact envelope/schema/project rules in the spec. Map the named upstream refusal/failure counters as specified, including aggregate prepass warnings rather than inventing a missing-product classification. Preserve the valid-input compatibility profile and metadata only; move/consume backend buffers where possible and perform only the existing required frame conversion. Validate all prepared buffers before computing trustworthy bounds. Do not use product containment as geometric selection. Generate/update the workspace lock deliberately once; later commands use `--locked`.
- [ ] Run `cargo test -p bim-drawing-ifc --locked` through the runner. Expected GREEN: every named test runs and passes; no UI/app crates enter the graph. Commit `feat: add reusable IFC geometry preparation`.

## Task 2: Bind full/filtered borrowed scenes to a plan view

**Files:** modify `crates/bim-drawing/src/lib.rs` to expose `validate_request` without changing ordinary projection; add `crates/bim-drawing/tests/request_validation.rs`; create `src/{bounds,plan}.rs`, `tests/selection.rs`; extend private scene/test support from Task 1.

**Interfaces:** implement `GeometrySelection`, `PlanPreparation`, `SelectionReport`, `PreparedPlan`, model getters and `prepare_plan`/`project` exactly as the design specifies. `PreparedPlan` keeps its view and scene private.

- [ ] Write pure bounds tests: `touching_near_and_far_planes_are_included`, `beyond_margin_is_excluded`, `unknown_bounds_are_included`, `invalid_range_and_overflow_fail`. Test h=2.8,d=1.8,m=1e-4, equality contacts, objects farther than m outside either end, NaN/infinite/negative/zero depth and overflowing subtraction. Expected: closed conservative interval, errors `ifc.invalid_view` for invalid requests.
- [ ] Write selection tests `cross_storey_object_is_selected`, `all_batches_of_selected_object_survive`, `selected_mesh_handles_are_dense`, `source_object_indices_remain_stable`, `empty_selection_is_complete`, `new_view_reuses_buffers`. For reuse, compare mesh buffer pointers through private test support across two prepared views and assert one backend preparation call; no timing threshold. Add `out_of_view_extreme_coordinates_still_fail` and `out_of_view_local_identity_still_fails_strict`: full and filtered calls must return the same core failure code. Add `excluded_local_warning_is_participation_dependent` under permissive policy. Core validator tests assert direct preflight and ordinary projection agree on error codes and preflight accepts a valid request without producing geometry. For effectiveness, include one in-range object and two disjoint objects; assert excluded IDs and actual selected batch/triangle counts.
- [ ] Run `cargo test -p bim-drawing-ifc --locked --test selection` and bounds unit group. Expected RED for missing selection; validate fixture intent separately from implementation.
- [ ] Expose and test the thin existing-validator wrapper. In DepthRange projection validate the full borrowed scene with the same request before projecting the subset; All projects once. Then implement one linear object-AABB scan and lightweight selected lookup maps; no BVH or geometry copies. Keep full object/source tables, all included-object batches and geometry extents, even portions outside the slab. Bind exact view/profile/selection metadata to `PreparedPlan::project`. Do not expose a filtered scene reusable with arbitrary different views.
- [ ] Run `cargo test -p bim-drawing-ifc --locked`. Expected GREEN including Task 1; commit `feat: select prepared IFC objects by plan depth range`.

## Task 3: Prove filtered/full output equivalence

**Files:** create `tests/filter_parity.rs`, `tests/support/mod.rs`; update verification report.

**Interfaces:** shared comparison helper resolves source/object identities from each owned `ProjectionReport`, compares role-separated collinear interval coverage and exact contributor/presentation sets. Never compare unstable local attribution indices or demand matching segment subdivisions.

- [ ] Add tests `filtered_matches_full_for_real_ifc_views`, `cross_storey_and_occluding_objects_keep_output`, `different_anchors_and_units_keep_selection`, `all_outside_and_unknown_cases_are_accounted_for`. Cover the nine captured original fixture views plus generated boundary/cross-storey/anchor/unit cases. Compare geometry at `1e-4` m, source/object sets exactly, output bounds, and raster dimensions/origin/pixel/bias when evaluated. Allow only documented selection/result/preparation/coverage differences and participation-only warning differences; source-load warnings are preserved.
- [ ] Test the comparator itself by altering one line's geometry, source set and role in temporary in-memory reports: each must be rejected. Prove the fixture actually excludes geometry by asserting selection counts are smaller than `All`; do not let an identity/no-op filter satisfy the suite.
- [ ] Run `cargo test -p bim-drawing-ifc --locked --test filter_parity`; investigate every mismatch. No tolerance widening or regeneration of genuine consumer reference outputs to conceal a difference.
- [ ] Compare the new full-scene loader route with Task 0's current shared-adapter output before enabling filtering. Retain the already documented CAD cut-precedence distinction when comparing to raw legacy OCS output; full/filtered comparisons themselves stay role-exact.
- [ ] Run `cargo test -p bim-drawing-ifc --locked` and `cargo test -p bim-drawing --locked` separately. Expected: new reader suite and core suite green (the existing 42 tests plus new preflight regressions), including four genuine consumer parity tests. Record results; commit `test: prove IFC depth filtering preserves projected output`.

## Task 4: Move the OCS preview onto the shared loader

**Files:** update `integrations/ocs/shared_projection.rs`, `scripts/prepare_ocs_projection_preview.py`, `scripts/tests/test_ocs_preview_prepare.py`; in the existing OCS checkout change optional dependencies/features, lock, `crates/ocs_io/src/ifc_plan/{mod,shared_projection}.rs` and only necessary UI metadata glue.

**Interfaces:** OCS `load_model` under `shared-projection` owns one `PreparedIfc`; its existing PlanModel wrapper retains UI-compatible metadata. Shared projection takes absolute cut/depth, prepares `DepthRange` and converts result lines to the unchanged CAD/XDATA format. Default feature keeps legacy behavior.

- [ ] Add failing preparation tests for both sibling path dependencies, changed core location, legitimate multi-package lock diff and repeat preparation leaving bytes/mtimes unchanged. Compare against a pristine pinned manifest/lock snapshot. Do not hand-extend the old single dependency lock assumption. Controlled first Cargo lock resolution is wrapped and its full diff reviewed; every subsequent consumer command uses `--locked`.
- [ ] Move reader-specific synthetic tests from the old OCS adapter into the new crate's private test support. Add focused consumer tests `shared_loader_preserves_cad_sources_and_layers`, `settings_reuse_one_prepared_model`, `repeated_projection_has_fresh_result_id`, `no_lines_remains_command_error`, `legacy_feature_off_keeps_original_route`. Verify source sets, IFC types/GlobalIds, terrain classification, millimetres and cut precedence. Use OCS's existing native/WASM random support for invocation IDs; don't add randomness to geometry or identity tables.
- [ ] Observe RED with `cargo test -p ocs_io --features shared-projection --lib ifc_plan::` in the task-owned consumer checkout, through the runner. After resolving the new optional dependencies, all later invocations include `--locked`.
- [ ] Pass source descriptors through both import and XREF load call sites; gate/update all legacy direct PlanModel constructors, including the mod.rs coincident-source test. Replace duplicate IFC preparation and private scene mapping in the enabled preview route. Keep one owned mesh representation, no re-tessellation in dialog selection/import. Update caller identity/preparation revisions; document the single-input preview source-key limitation. Preserve asynchronous UI error propagation and both import/XREF callers. Don't invoke preparation merely to clone UI state.
- [ ] Run focused OCS tests enabled and the legacy IFC-plan test group disabled as separate wrapped jobs; run `python -m unittest discover -s scripts/tests -v` through a small honestly estimated runner request. Expected: every intended adapter test runs, utility reference exporter remains explicitly ignored, unrelated app tests are filtered honestly. Record tests/lock diff and commit core integration tooling; consumer commits remain subject to its own applicable checks.

## Task 5: Qualify and deliver the updated viewer

**Files:** create `crates/bim-drawing-ifc/examples/ifc_plan.rs`; update root README, `docs/verification/ifc-preparation.md`, preview build/serve tooling only if replacement staging needs it.

- [ ] Add example: accepts an IFC path, caller source key, cut and depth; loads once, projects `All` and `DepthRange`, reports source-aware segment/exclusion counts. Execute it against a known small fixture; do not add a GUI or fake benchmark.
- [ ] Run checks separately through the runner: `cargo fmt --all -- --check` (light); `cargo test -p bim-drawing-ifc --locked`; `cargo clippy -p bim-drawing-ifc --all-targets --locked -- -D warnings`; `cargo check -p bim-drawing-ifc --lib --locked --target wasm32-unknown-unknown`; the actual example. Reuse the Task 3 core result unless later core edits require rerunning it. No Suite or unrelated full application rebuild.
- [ ] Obtain one fresh whole-change review, resolve Important/Critical findings in one regression-tested fix pass, document deferred minors. Do not require per-task agents or a second review of the same fixes. Include source licensing, stale-selection misuse, error coverage, buffers, identity remapping and the exact filtered/full parity cases in review scope.
- [ ] After review corrections, rerun affected native/WASM gates, then build actual OCS using the existing finite PowerShell/Trunk route and explicit shared feature through the common runner; preserve the original worker hook and profiles. Stage completed replacement web output while retaining the currently served known-good bundle. Never serve live Trunk staging or infer authoritative drain from compiler log lines. Switch/restart only the task-owned lightweight server after successful terminal receipt and complete artifact checks.
- [ ] Verify updated browser UI hidden, attempt a real small IFC generation and inspect source-layer output. If file-chooser automation again fails, distinguish that from an application failure, retain native real-IFC evidence and explicitly leave the browser generation check open for manual user evaluation. Return the working link without opening a visible side panel.
- [ ] Audit refs/worktrees, active services and generated artifacts. Preserve finished viewer output; separately identify concrete next checks for any compiler caches, and assess own unneeded variants with exact path/process/lock checks. No full cache archives or other-owner deletions. Final report records local commits, executed tests, fixture/source evidence, remaining gates and viewer URL; no automatic production readiness or upstream publishing claim.

## Self-review and handoff

Task dependency chain: 0 -> 1 -> 2 -> 3 -> 4 -> 5. All share one scene/identity contract, so sequential inline execution is retained. The bounded source move is tested before filtering, then filtering before the consumer migration. Public API signatures in the spec govern all task interfaces. Every Review Focus class has an owning test above. The design and plan are for review now; no crate, dependency resolution, source mutation in OCS or heavy command is authorized merely by writing these documents.
