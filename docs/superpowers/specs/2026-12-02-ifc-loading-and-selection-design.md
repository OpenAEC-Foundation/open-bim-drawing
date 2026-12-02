# IFC preparation and depth-range selection

Status: proposed design for user review, 2 December 2026. Documentation only; no new loader or filter implemented by this document.

## Intent and agreed scope

Deliver a reusable `bim-drawing-ifc` crate in this workspace and an updated OCS evaluation viewer. Read and prepare all supported IFC geometry once with IFClite, retain it for subsequent view requests, and skip whole objects provably outside a requested downward-plan depth interval. A filtered request must reproduce full-scene line geometry and contributor identities. OCS continues to own file selection, UI, CAD entities, layers and XDATA.

The user approved this scope and deliverable, including optimization A (selection after geometry preparation). Selective tessellation B is parked: do not implement ID-filtered meshing, lazy geometry, a persistent database or a second IFC parser. Also exclude IFCX, new projection orientations, crop, silhouettes, object-specific adjacency, ambiguous-edge repair, curves, fill regions, hatches and continuity matching. Issues #1â€“#4 remain separate work except that the OCS caller must supply distinct invocation IDs when its adapter is migrated.

## Approaches and decisions

| Approach | Consequence | Decision |
| --- | --- | --- |
| Put IFC parsing into the existing kernel | Every consumer inherits the reader dependency boundary | Rejected; preserve the neutral `ProjectionScene` contract |
| Add a sibling IFC preparation crate | Standalone file-to-scene route; existing app models can still bypass it | Selected by user |
| Select by storey ownership before tessellation | Can omit crossing columns, stairs, walls and occluders | Rejected for this slice |
| Prepare everything, then conservatively select by evaluated bounds | Initial meshing cost unchanged; less repeated projection work | Selected by user |

## Evidence and boundaries

Baseline core `fba669c`; preview tooling `bee0f5f`, retention clarification `81a8ccc`. OCS source pin `f50150bf4bda58d18b9e7376ae480d23ede67721`, task-owned checkout `C:/Users/bjorn/.codex/worktrees/first-floor-plan-consumers/ocs`. Existing `ifc_plan::load_model` uses IFClite 30.0.0, full-pass processing with instancing disabled, world mapping and local f32 meshes around a f64 anchor. It excludes spaces, spatial zones, opening/voiding and virtual-element meshes, and extracts storeys, IFC types, GlobalIds and source revision.

Reuse this behavior on valid inputs; do not copy the OCS UI or document dependency into the new crate. Verify selected loader/helper authorship before adapting source under LGPL-3.0-or-later; the earlier grant covers the user's own work, not unrelated contributors. Preserve IFClite's published dependency license/notices. This is a source-specific administrative check, not a demand for a new agreement where existing rights suffice.

Current `bim-drawing` has no runtime dependencies. That remains unchanged. `bim-drawing-ifc` depends on it and pins `ifc-lite-core`, `ifc-lite-geometry`, `ifc-lite-processing` to `=30.0.0`, plus `sha2 = "=0.11.1"` matching the inspected ecosystem. Use edition 2021; no new MSRV claim. Native geometry work uses IFClite's existing geometry pool; WASM uses the current synchronous route. No new thread pool or global compiler settings.

## Data flow and lifetime

1. Caller supplies file bytes and a source descriptor.
2. `load_ifc` processes the complete file once, prepares metre-local mesh buffers and metadata, validates buffers and computes bounds. Returned data owns its buffers; it does not borrow the input file.
3. OCS retains the resulting `Arc<PreparedIfc>` in its existing previous-import/dialog state. No global or disk cache is introduced.
4. UI resolves a storey elevation plus offset into an absolute cut elevation. Storeys are metadata/defaults, not an inclusion test.
5. `prepare_plan` builds a lightweight borrowed selection for that cut/depth; no remeshing or copying of geometry buffers.
6. `PreparedPlan::project` runs the existing kernel with the view tied to that selection.
7. OCS converts result lines into its existing millimetre CAD entities and source XDATA.

Dropping `PreparedIfc` releases its geometry when the caller's last Arc is dropped. Preparing a second view allocates only selection/remapping/context metadata. Reader options or file bytes changing require a new preparation; changing cut/depth does not.

## Proposed public Rust boundary

Types below are declarations to implement, not an existing API. Reuse core types rather than introducing a complete shared BIM model.

```rust
// bim-drawing-ifc
pub struct IfcSourceDescriptor {
    pub identity: bim_drawing::output::PersistentId,
    pub coordinate_system: bim_drawing::output::PersistentId,
}
pub enum IfcPreparationProfile { OcsCompatibleV1 }
pub struct IfcLoadOptions {
    pub source: IfcSourceDescriptor,
    pub profile: IfcPreparationProfile,
}
pub struct PreparedIfc { /* private owned geometry, metadata and bounds */ }
pub struct IfcLoadReport {
    pub model: PreparedIfc,
    pub diagnostics: Vec<IfcDiagnostic>,
}
pub fn load_ifc(bytes: &[u8], options: &IfcLoadOptions)
    -> Result<IfcLoadReport, IfcLoadError>;

pub struct IfcStorey {
    pub step_id: u32,
    pub global_id: Option<String>,
    pub name: String,
    pub elevation_metres: f64,
}
pub struct Bounds3 {
    pub min_metres: [f64; 3],
    pub max_metres: [f64; 3],
}
pub struct IfcObjectMetadata {
    pub step_id: u32,
    pub global_id: Option<String>,
    pub ifc_type: String,
    pub bounds_local_metres: Option<Bounds3>,
}
pub enum GeometrySelection { All, DepthRange }
pub struct PlanPreparation {
    pub cut_elevation_metres: f64, // absolute in the supplied scene frame
    pub depth_metres: f64,
    pub boundary_margin_metres: f64, // default supplied by caller: 1e-4 m
    pub selection: GeometrySelection,
}
pub struct SelectionReport {
    pub total_objects: usize,
    pub selected_objects: usize,
    pub selected_batches: usize,
    pub selected_triangles: usize,
    pub excluded_outside_depth: Vec<bim_drawing::input::ObjectHandle>,
    pub retained_unknown_bounds: Vec<bim_drawing::input::ObjectHandle>,
}
pub struct PreparedPlan<'a> { /* borrowed model + private view/selection */ }
impl PreparedIfc {
    pub fn storeys(&self) -> &[IfcStorey];
    pub fn objects(&self) -> &[IfcObjectMetadata];
    pub fn source_revision(&self) -> &str;
    pub fn project_global_id(&self) -> Option<&str>;
    pub fn frame_origin_metres(&self) -> [f64; 3];
    pub fn prepare_plan(&self, request: &PlanPreparation)
        -> Result<PreparedPlan<'_>, PlanPreparationError>;
}
impl PreparedPlan<'_> {
    pub fn selection_report(&self) -> &SelectionReport;
    pub fn project(
        &self,
        result_id: bim_drawing::input::PersistentIdRef<'_>,
        view_id: Option<bim_drawing::input::PersistentIdRef<'_>>,
        options: &bim_drawing::input::ProjectionOptions,
    ) -> bim_drawing::output::ProjectionResult;
}
```

`PreparedPlan` internally owns a scene adapter implementing `ProjectionScene`. It does not expose a separately reusable filtered scene that can accidentally be paired with another view. It creates the exact downward `OrthographicView`, preparation identity/revision and `EvidenceMode::None`. It returns the existing owned `ProjectionReport`; no CAD types occur here. Source/object metadata is queryable through the immutable model; callers map output object indices back to that stable table.

Typed errors expose stable codes and structured messages (no string matching in tests): load codes `ifc.invalid_source`, `ifc.invalid_step`, `ifc.invalid_geometry`, `ifc.invalid_units`, `ifc.geometry_failed`; preparation code `ifc.invalid_view`. `IfcLoadError` and `PlanPreparationError` have `pub code: &'static str`, `pub message: String`; `IfcDiagnostic` has `pub code: &'static str`, `pub message: String`, `pub object_step_id: Option<u32>`. Do not invent complete-file certification: successful projection is relative to the prepared supported geometry. Map `length_unit_refused` to `ifc.invalid_units`; malformed buffers to `ifc.invalid_geometry`; nonzero `refused_input_elements`, `total_csg_failures` or `products_with_failures` to `ifc.geometry_failed`. This conservative admission rejects reported CSG failures rather than guessing whether fallback geometry is faithful; it intentionally strengthens the old loader on problematic input and must be stated in the migration report. Nonzero `refused_prepass_records` alone emits `ifc.prepass_refused`: its aggregate can include styles, so it is not proof of missing product geometry. Preserve all available diagnostic counts; OCS surfaces preparation warnings in its command history. A successful report is not complete-file certification. No cancellation API is added in this slice.

## Input admission before empty-model success

Implement `check_step_envelope(bytes: &[u8]) -> Result<(), IfcLoadError>` using existing IFClite token/decoder facilities where applicable, with a bounded string/comment-aware envelope check where needed. Require the physical STEP opening and terminal markers, complete HEADER and DATA sections with ENDSEC, a FILE_SCHEMA recognized as IFC2X3, IFC4 or IFC4X3, and complete DATA record termination/balanced delimiters. Ignore marker text inside quoted strings/comments; support the syntax accepted by the inspected reader rather than adding a second IFC semantic parser. Require a decodable IfcProject for this building-model loader. Header-only, absent terminal marker, truncated DATA and an unterminated record fail `ifc.invalid_step`; unsupported schema also fails that code. A minimal well-formed project with units/context and no drawable products is the valid-empty fixture. Do not equate zero returned meshes with valid input. Full EXPRESS/schema validation is outside scope.

## Geometry, identity and preparation policy

- Preserve existing IFClite processing quality/default flags, excluded output types and world-to-local conversion for the compatibility profile. Excluding an opening output mesh never removes the cutters needed to compute its host wall.
- Source identity and coordinate-system identity come from the caller, not from content hash or a manufactured universal IFC project ID. The loader computes source revision as SHA256 of the original bytes, before BOM/whitespace normalization. Test and document this deliberate normalization-boundary correction.
- Missing or invalid IFC GlobalIds become explicit snapshot-local object identities based on STEP IDs and are subject to core identity policy. Duplicate persistent object identities fail with `ifc.invalid_source` rather than silently merging STEP entities.
- One source; object table sorted by STEP ID. Several meshes for one STEP entity map to one object. Keep STEP IDs, IFC types and GlobalIds available to OCS.
- Meshes retain local f32 XYZ/index buffers like the current route; anchors and arithmetic are f64. Compute local-metre AABBs from the actual evaluated geometry, unioning all batches of an object. Do not compare local bounds to absolute cut elevations.
- Keep finite source/anchor/unit/index validation before selection, so malformed geometry cannot be hidden merely by requesting another floor. Empty valid geometry is a valid prepared model; OCS may retain its existing no-lines command error. Invalid/non-STEP input is never treated as an empty success.
- Unknown bounds mean uncertainty, not empty extent. Include that object's entire geometry and report it. Invalid geometry remains an error; do not disguise invalid coordinates as unknown bounds.
- The loader does not retain an IFC parser/complete property database. Preserve only data needed for scene projection, storey choice, diagnostics and CAD source lookup.

## Optimization A: exact selection rule

For local cut `h = cut_elevation_metres - anchor_z`, positive depth `d`, finite nonnegative margin `m`, retain an object with known bounds when:

`bounds.max_z >= (h - d) - m && bounds.min_z <= h + m`.

Check every derived endpoint for overflow/non-finite values. Include equality on both boundaries. `All` bypasses spatial exclusion but uses the same prepared geometry/profile. `DepthRange` excludes only provably disjoint objects; no selected-storey membership filter, no horizontal crop, no triangle clipping or topology repair during preparation. Retain all batches of every included object, including portions outside the slab; the kernel keeps its existing clipping and raster-extent policy.

Keep full source and object tables in both modes. Compact only selected mesh/batch lookup tables, remapping mesh handles densely; borrowed buffers remain in `PreparedIfc`. Object indices and source keys remain stable. This reduces cut/edge/occlusion geometry loops without re-tessellation; it does not eliminate the full-scene request preflight described below. Work coverage for absent batches remains core `NotRequested`; `SelectionReport` explicitly explains spatial exclusions. Do not label spatially excluded objects as failed or permanently hidden.

Before a `DepthRange` projection, run full-scene request validation with the same view/options/context through a new thin public core entry point `bim_drawing::validate_request(&ProjectionRequest<'_>) -> Result<(), ProjectionFailure>`. It delegates to the existing validator; ordinary `project` behavior is unchanged. This catches view-dependent edge-key/numeric limits and strict identity failures even for excluded objects. It performs no cutting, edge extraction or rasterization. Then project the selected scene normally. `All` calls the ordinary project once. The additional validation is O(total input vertices); no cached validation framework is added. Test both modes fail for a finite extreme out-of-range object and a snapshot-local excluded object under strict identity.

Preparation metadata binds source revision, compatibility profile/adapter revision, mode, exact cut/depth/margin and selection to the result. Result/view IDs are caller supplied; OCS generates a fresh result ID per invocation using its already available native/WASM randomness. Repeated view requests reuse buffers, not result IDs.

## OCS migration

Plumb `IfcSourceDescriptor` at load time through both import and XREF callers: today `load_model(bytes)` has no filename while `entities` receives it later. Add an explicit enabled-feature load entry accepting the descriptor and update these call sites; do not generate identity after geometry preparation. Inventory direct legacy `PlanModel` constructors, including `mod.rs::tests::coincident_geometry_retains_both_ifc_sources`, and move/gate/update those tests as part of the feature migration so both builds compile.

Keep the opt-in `shared-projection` feature for the evaluation phase. Under that feature, OCS's `PlanModel` becomes a compatibility wrapper around `PreparedIfc`; cloning small storey/project/revision metadata to retain current UI fields is allowed, copying geometry is not. Legacy code remains behind the default route. Replace the private `Scene` and duplicate preparation in `integrations/ocs/shared_projection.rs` with calls to this crate. Move synthetic scene tests into the new crate's private unit tests; consumer tests use actual IFC fixtures and CAD XDATA.

The OCS caller supplies source descriptors. Preserve its existing single-input preview identity mapping explicitly for this migration; no claim that a filename is a federation-wide identity. A production/federated caller must supply a durable registry key. Existing CAD source/XDATA representation and terrain classification remain unchanged. Preserve exact-endpoint cut precedence and its already documented consolidation effect.

Extend the preview preparation script to install both optional path dependencies and regenerate/validate only the lock changes needed by those dependencies. The former one-package lock patch is not sufficient after adding IFClite/SHA dependencies to a sibling crate; reuse OCS's locked versions, verify the resolved dependency diff and require idempotence. A first deliberate lock resolution may run through the shared runner; subsequent tests/builds use `--locked`.

## Acceptance and verification

1. Small fixture coverage: existing OCS two walls, moved wall and wall with opening, plus authored metre/millimetre, nonzero placement/anchor and multi-storey crossing-object cases. Record fixture source/license/hash; never rewrite genuine consumer baselines by hand.
2. For each fixture/view, compare `All` versus `DepthRange`: cut/projected role, complete collinear interval coverage, exact logical source/object contributors and presentation. Tolerance `1e-4` m; never widen to pass. Metadata difference is intentional for result IDs, preparation selection and work coverage. Participation-only warnings (for example snapshot-local warnings for excluded batches under permissive identity) may disappear; test that distinction and do not require equal warning counts. Load diagnostics and full-scene rejection policy remain unchanged. Compare raster evaluation where present to detect changed sampling bounds.
3. Explicit boundaries: touch near plane, touch far plane, just outside beyond margin, tall column/stair with misleading storey ownership, no objects, unknown bounds and invalid geometry outside the view.
4. Reuse: two different view requests borrow the same buffer allocations; only one initial backend pass. Test through a private test counter/backend seam, not a timing assertion or public mock API.
5. Filtering effectiveness: disjoint valid objects are actually absent from selected mesh/batch counts; a no-op filter must not pass merely because output matches.
6. New IFC crate tests run without OCS/Suite; existing core checks remain separately runnable with `-p bim-drawing`. No universal `cargo test --workspace` for daily core-only edits once the reader is a member.
7. Native reader tests + Clippy, WASM library compilation, focused OCS CAD/source tests and one actual updated OCS web build. Verify browser startup hidden; attempt a small real IFC through the browser, reporting file-chooser automation limitations honestly. The current browser viewer stays running until its verified replacement is ready; compile finite jobs through the common runner, serve completed files outside it. No visible embedded viewer, no uncoordinated watcher.

Not a benchmark promise: report object/triangle exclusion counts and observational timings by loading/preparation/projection where practical; no threshold speedup is required. Initial IFClite geometry cost is unchanged. An exclusive benchmark, if later requested, is a separate prepared finite job.

## Delivery and open boundaries

Deliver source in local commits, a working updated OCS evaluation link, usage example, frozen small compatibility evidence and a verification report stating actual executed gates, remaining issues and retained runtime/cache paths. No merge, push, upstream PR or Suite build is included. Earlier broad OCS/Suite gates remain separately OPEN until completed or explicitly rescoped; do not call this extraction a passed old application CI gate.

Runtime needs only finished dist/app including worker_pkg and the static serving script. Compiler caches require their own next-check/source-work reason and task-owned cleanup review. Preserve other owners' worktrees, unique material and shared web tools; no full cache archives. Publication, general reader completeness, source-registry design and optimization B are subsequent decisions.

## Design check

A fresh read-only builder check found and this proposal resolves full-scene validation masking, valid-empty versus malformed STEP admission, source-descriptor plumbing, legacy constructor migration and participation-dependent warning differences. No new user preference is needed for these technical details. No implementation/build was performed.
