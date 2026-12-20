# IFC spaces, properties and explicit relationships — implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans
> to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give a room tag and an automation query the same traceable IFC values, then expose the explicit links from spaces to elements and from hosts to openings and fillings.

**Architecture:** Add an optional, owned, read-only index in `bim-drawing-ifc` built from a caller's immutable source bytes. One index serves all storeys and views of that revision. Ordinary loading, the transient sketch and final projection keep their existing inputs and outputs.

**Tech Stack:** Rust 2021, existing IFClite core, processing and geometry 30.0.0, existing Rust tests and dev-only serde_json.

**Spec:** [Room tags #27](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/27), [OCS automation #4839](https://github.com/HakanSeven12/OpenCADStudio/issues/4839), [view scope #15](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/15) and [IFC preparation](../../verification/ifc-preparation.md).

**Status:** Proposal, 20 December 2026. Two independently reviewable Open BIM Drawing milestones. No OCS, Suite, UI or persistence changes in either milestone.

## Global constraints

- Baseline [2d6137e](https://github.com/OpenAEC-Foundation/open-bim-drawing/commit/2d6137eb4d01f9679ce70edbd9f550edef52a2ad). Recheck the live preview API and pins before starting and before each integration. Keep the active preview branch and its caches available to its owner.
- No new production dependencies, required load options, saved fields or changes to `bim-drawing`. Preserve SharedV2, frozen OcsLegacyV1 and Current downward-plan/4, output contract 2. Continue reading existing V3 snapshots.
- Keep space volumes, virtual elements and opening cutters out of linework and occlusion. Preserve every contributor. A building-storey relationship and geometric inclusion in a cut are independent.
- Source facts stay in IFC world metres, Z up, with the original units retained for values. Per-insert transforms, CAD units, tags, rounding, layers, selection, overrides and undo belong to consumers.
- Scope all reads to source identity, coordinate system and revision. STEP numbers are local to those bytes. Never use a preview ticket, stroke, result ID, object index or room name as a persistent attachment key.
- Respect [AGENTS.md](../../../AGENTS.md) for all builds, branches, checks and integration. Keep private IFC models and machine-specific paths out of Git.

## Review focus

| Failure a user would notice | Check |
|---|---|
| A room on another storey with the same name receives the label | T1, T2 use scoped records and preserve ambiguous membership |
| A declared 12.5 m² appears as 12,500,000 m² | T4 reads explicit quantity units before project units |
| A wall instance override is lost or an absent flag becomes “internal” | T3 preserves type and occurrence evidence |
| A missing boundary becomes a guessed wall or every opening becomes a door | T6, T7 test optional geometry, virtual boundaries and empty openings |
| Slider changes trigger parsing, block insertion or show old room data | T5, T8 isolate jobs and reject mismatched revisions |

## Integration with the live IFC2PLAN work

The local OCS preview under review at `c7577ad7b` uses the above core pin.
Its Windows drag handling and side guide are being revised. Treat that build as
context only. Recheck the accepted OCS commit before any consumer test.

| State | Owner and lifetime | When the user changes something |
|---|---|---|
| Prepared model | OCS `PlanModel` wrapping `PreparedIfc`, per source load | Keep the current preparation across cuts. Source replacement invalidates the association with old query results. |
| Sketch and height guide | Native `PreparedIfc::preview_index`, `PlanIndex::sketch` and `side_edges` in [preview.rs](../../../crates/bim-drawing/src/preview.rs) | A slider move updates the sketch. Guide zoom, crop and depth remain UI choices. Never query spaces on this path. Index failure still permits full projection. |
| Exact view | OCS `ocs_ifc::preview::Full`, bound to the model instance and exact cut/depth | On settling, reuse the unrounded Current result for insertion. Leave matching, warnings and the final source check intact. A semantic query must never hold an extra strong reference to `Full` because insertion consumes it. |
| Source index proposed here | Explicitly requested by a consumer, immutable, scoped by source, frame, revision and selected fields | Build on first request, outside the UI thread. A change of storey filters the same index and may change the absolute cut for the preview. Cut, depth, camera, scale, placement, rotation, layer and output changes cause zero source reads. |

For a future OCS bridge, start only on a user or MCP request with the matching
source bytes. If only a stored projection is available, require verified bytes
or report unavailable. Coalesce identical requests. Bound outstanding work per
session and discard superseded responses. Check tab, document generation,
session, model instance, revision and current field request before publication.
Reapply the **current** storey filter after a late success. Never let a query
advance the preview ticket, recursively post a window message, retain a closed
dialog or mark a sketch insertable. A query failure leaves the drawing and
preview usable. Reject mismatched data even for a reopened session with the
same filename. Preserve OCS's existing line-based `ifc_elements` semantics.

No projected labels in these phases. A later overlay needs qualified room
geometry, a tested anchor, and the precise transform of the displayed view.
An IFC placement origin can be shared by multiple rooms. Keep [#15](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/15)
free to add sections, elevations and reflected plans without changing the source index.

For example, at a storey elevation of +3.32 m and a cut offset of 1.20 m,
the sketch receives +4.52 m absolute. Increasing depth from 1.50 m to 4.52 m
moves the lower limit from +3.02 m to 0.00 m. The drawing may gain objects
from below. The storey's room list and its declared areas stay identical.
A storey without reliable elevation can still have rooms. Use explicit
selection or report unresolved membership if the preview uses an origin fallback.

## Execution and file map

All paths below are relative to [crates/bim-drawing-ifc](../../../crates/bim-drawing-ifc/)
unless explicitly rooted at the repository. Add one `pub mod semantics;` in
`src/lib.rs`. Put the public contract in `src/semantics/mod.rs` and implementation
in the named private modules. Use original synthetic STEP fixtures in
`tests/fixtures/semantics/` with provenance and expected facts in its README.
Leave `load.rs`, `plan.rs`, preview code and the restoration helper unchanged.

Run each T1–T8 cycle from the workspace root. In the commands below,
`Test-IfcSemantics rooms` is a concrete PowerShell invocation of this helper.
Use the known core cache when available, preserving any explicit target setting.

```powershell
$runner = Join-Path $HOME '.codex/tools/build-slot/build_slot.py'
function Test-IfcSemantics([string]$suite) {
    python $runner run --wait-seconds 3600 --label "OBD IFC $suite" -- cargo test --locked -p bim-drawing-ifc --test $suite
    if ($LASTEXITCODE -ne 0) { throw "IFC test exit $LASTEXITCODE" }
}
```

Check active work before the first build. Use the runner's qualified compiler
policy. For each red run require the named missing API or failing assertion.
A queue wait, unrelated build failure or zero selected tests is not a red test.
For green require the listed cases executed with zero failures. Commit only
the named files after review. Keep each milestone usable on its own. Use `git add -- <task files>` with the actual paths and `git commit -m` with the task's stated subject.

## Phase 1 — source facts for #27

### T1. Bind an optional query to the correct bytes

**Files:** `src/lib.rs`, `src/semantics/{mod,source}.rs`, `tests/semantic_source.rs`, fixture README and `rooms.ifc`.

**Interfaces:** Consume `admission::check_step_envelope`, `ifc_source_revision`, `IfcSourceDescriptor` and the existing schema-aware identity rules. Produce the following public API in `semantics/mod.rs`.

```rust
pub fn read_semantics(bytes: &[u8], source: &IfcSourceDescriptor,
                      request: &SemanticRequest) -> Result<SemanticIndex, IfcLoadError>;
impl SemanticIndex {
    pub fn source_revision(&self) -> &str;
    pub fn matches(&self, model: &PreparedIfc) -> bool;
    pub fn diagnostics(&self) -> &[IfcDiagnostic];
    pub fn storeys(&self) -> &[StoreyRecord];
}
```

- [ ] Write `source_scope` with `assert_eq!(idx.source_revision(), ifc_source_revision(bytes))`. Use the existing two-walls model for the match with prepared geometry. Assert matching source, rejection of changed bytes, another source and another frame. Include duplicate STEP IDs, truncated input, malformed and repeated GlobalIds, including a non-drawable duplicate.
- [ ] Run `Test-IfcSemantics semantic_source` red.
- [ ] Implement the entry point. Use a single temporary IFClite entity index over the admitted slice for this read, with a scanner for relationship spans and a decoder for requested records. Do not retain a second full data model. Hash original bytes including any BOM. Validate nonempty source and frame. Detect ambiguous IDs across all IfcRoot records using the declared schema. Keep ambiguous records queryable with a diagnostic and no persistent key. Reject invalid STEP admission. Return an owned index, dropping decoder, source spans and temporary maps before return.
- [ ] Add `SemanticRequest::default()` for space and storey facts with room quantities. Add builder methods for explicitly selected properties in T3 and relationships in T6. Use private fields to allow additive requests. Return stable STEP order within a revision.
- [ ] Add a module test using the existing test-only `BACKEND_PASSES` counter in `src/lib.rs`. Assert zero geometry passes for the standalone read. Run the integration suite green and wrapped `cargo test --locked -p bim-drawing-ifc --lib semantics::`.
- [ ] Commit `Scope optional IFC queries to admitted source revisions`.

### T2. Resolve building storeys and room identity

**Files:** `src/semantics/{mod,spatial}.rs`, `tests/rooms.rs`, `rooms.ifc` and fixture variants.

**Interfaces:** T1 index → `SemanticIndex::spaces(&self, scope: StoreyScope) -> Result<Vec<&SpaceRecord>, QueryError>`. Define `StoreyScope::{All, One(RecordKey), Unresolved}`. A `RecordKey` carries a scoped source/frame/revision and STEP ID. Check kind and scope before lookup. Expose storey and room keys, original GlobalId, identity status and names.

- [ ] Write `repeated_office` with two storeys, distinct IDs, repeated LongName “Office”, a space without representation, and a room nested in an aggregate. Assert `assert_eq!(ground_ids, [15, 16])` and `assert_eq!(upper_ids, [25])`. Add unassigned, cyclic and multiple-parent cases and wrong-scope lookups.
- [ ] Run `Test-IfcSemantics rooms` red.
- [ ] Traverse explicit aggregation to a unique storey. Handle explicit spatial containment as a documented fallback, preserve conflicts, and guard cycles. Keep storeys even if they lack usable elevation. Precompute membership. Never assign by nearest elevation, list position or name.
- [ ] Decode Name and LongName separately. Resolve placement chains with explicit validity checks before accepting a matrix. Preserve Name and LongName in the returned record even if placement fails. Test missing placement, cyclic chain, a rotated parent and millimetre translation. Assert `assert_eq!(translation_m, [1.0, 2.0, 3.0])` for the valid case. A broken chain must not masquerade as an origin.
- [ ] Run `Test-IfcSemantics rooms` green. Commit `Query IFC spaces by explicit storey membership`.

### T3. Resolve selected properties and wall classification

**Files:** `src/semantics/{mod,properties}.rs`, `tests/semantic_properties.rs`, `rooms.ifc`.

**Interfaces:** T2 keys → `SemanticRequest::with_property(self, set: &str, name: &str) -> Self`, `SemanticIndex::elements(&self, scope: StoreyScope) -> Result<Vec<&ElementRecord>, QueryError>` and `SemanticIndex::property(&self, key: &RecordKey, set: &str, name: &str) -> Result<Resolution<PropertyValue>, QueryError>`. Return elements including their IFC class even without plan lines. Scope queries to occurrences.

- [ ] Write `wall_override` with two walls sharing a type. Assert `assert_eq!(flags, [Some(false), Some(true), None])` for override, inherited and missing cases. Also test conflicting assignments, multiple sets, an unsupported complex value and a literal text “false”.
- [ ] Run `Test-IfcSemantics semantic_properties` red.
- [ ] Follow `IfcRelDefinesByProperties`, including grouped definitions, and `IfcRelDefinesByType` → `HasPropertySets`. Use IFClite 30's [PropertyDecoder](https://github.com/LTplus-AG/ifc-lite/blob/d97f72e06de7c2fa8e061f609fb1d5c1a25b5966/rust/processing/src/data_model/property.rs) and typed nominal values. Decode only selected sets and memoize shared definitions. Preserve set/leaf IDs, IFC value type, original value, units and direct/type origin. Keep conflicting candidates. Resolve a unique occurrence override before a unique type value. Never coerce unknown logical or text to Boolean.
- [ ] Define `Resolution<T>` with missing, resolved (value plus evidence), ambiguous and invalid/unsupported outcomes. An unrequested field returns a distinct query error. Use `Pset_WallCommon.IsExternal` for the explicit flag only. Verify `Identity Data.Number` can contain the entire “1 - Living room” string.
- [ ] Run `Test-IfcSemantics semantic_properties` green. Commit `Preserve IFC property sources and occurrence overrides`.

### T4. Return traceable room values for both consumers

**Files:** `src/semantics/{mod,quantities,rooms}.rs`, `tests/room_values.rs`, `rooms.ifc`, `rooms-revised.ifc` and fixture README.

**Interfaces:** T2–T3 → `SemanticIndex::room_values(&self, key: &RecordKey, mapping: &RoomMapping) -> Result<RoomValues, QueryError>`. Return raw name fields, mapped number, display name, independent net and gross resolutions and an explicit preferred field. The default prefers LongName for display, then Name, uses no inferred number and requests net area. A caller may map Name or a selected property to number and choose gross explicitly.

- [ ] Write `area_units` for space #15 with 12,500,000 mm² net and 15 m² gross, #16 with gross only and #25 with no area. Assert `assert!((net_m2 - 12.5).abs() < 1e-9)`, `assert_eq!(gross_m2, 15.0)` and missing net for both other spaces. Test ambiguous quantities, invalid unit reference and a millimetre project with square-metre areas.
- [ ] Run `Test-IfcSemantics room_values` red.
- [ ] Support `BaseQuantities` and `Qto_SpaceBaseQuantities` with `NetFloorArea` and `GrossFloorArea`. Read [`decode_quantity_records`](https://github.com/LTplus-AG/ifc-lite/blob/d97f72e06de7c2fa8e061f609fb1d5c1a25b5966/rust/processing/src/data_model/quantity.rs) with `QuantityDecodeMode::AuthoredAnalysis`. Resolve an explicit valid AREAUNIT via `resolve_unit_by_ref`, otherwise the declared project AREAUNIT only when the override is absent. If the applicable project cannot be uniquely identified, report the ambiguity. Reject incompatible, unresolved and nonfinite values. Keep raw value, unit, SI factor, set and quantity IDs, source level and revision. Never square the project length scale to convert an authored area by default.
- [ ] Test separate exporter mappings, including no number mapping, whole Name, and `Identity Data.Number`. Verify renumbered STEP IDs with a stable unique GlobalId, changed area and renamed room. Old keys fail on the new revision. Changed or ambiguous identity provides no automatic tag match.
- [ ] Run `Test-IfcSemantics room_values` green. Commit `Expose room fields and declared areas with IFC units`.

### T5. Qualify phase 1 independently of the preview

**Files:** `tests/semantic_parity.rs`, `tests/fixtures/semantics/room-solid.ifc`, `examples/inspect_semantics.rs`, repository `docs/verification/ifc-semantics.md`.

**Interfaces:** Consume T1–T4 with the existing `PreparedIfc::prepare_plan`, `PreparedPlan::project_with_profile`, native `PreparedIfc::preview_index` and `tests/support::equivalent`. Produce a fixture comparison and a local inspection example.

- [ ] Write `space_does_not_occlude` first. Compare a synthetic wall with and without a covering space volume and independently specify the expected wall interval and contributors. For identical input compare before/after querying. Use fresh result IDs. Require `support::equivalent(&before, &after).unwrap()` plus equal completion, warnings and selected objects. Explicitly select Current, since `support::run` defaults to SharedV2. Cover both selections for Current and SharedV2, and All for OcsLegacyV1.
- [ ] Write `queries_do_not_change_sketch` on native only. Reuse one index, compare bounds, origin, side edges and the multiset of strokes with cut roles at 1.20 m and 1.21 m and depths 1.50 m and 4.52 m, with queries interleaved. Check `Unavailable::InvalidInput` for zero depth followed by a successful valid full view.
- [ ] Run `Test-IfcSemantics semantic_parity`. Record any baseline failures before edits. For an already passing invariant use a test-only negative control (alter the expected contributor or cut role and confirm rejection), then restore it.
- [ ] Add `inspect_semantics <path>` using T1–T4, including diagnostic counts, aggregate room and wall results and repeated storey filters on one index. Keep private values out of the committed report. Test IFC2X3, IFC4 and IFC4X3 fixture variants. Verify no retained source bytes or second mesh preparation. Check that the ordinary loader never invokes the semantic reader by adding a test-only thread-local call count alongside the existing backend counter.
- [ ] Run parity green and the milestone checks below. Record the source, compiler, extra read time and peak memory. Commit `Qualify IFC source queries alongside sketch and final plans`. Phase 1 can now ship as an opt-in adapter API.

## Phase 2 — explicit IFC relationships

### T6. Expose supplied space boundaries

**Files:** `src/semantics/{mod,boundaries}.rs`, `tests/space_boundaries.rs`, `tests/fixtures/semantics/boundaries.ifc` and README.

**Interfaces:** T1–T2 → `SemanticRequest::with_relationships(self) -> Self`, `SemanticIndex::boundaries(&self, space: &RecordKey) -> Result<&[BoundaryRecord], QueryError>` and `SemanticIndex::boundaries_for_element(&self, element: &RecordKey) -> Result<&[BoundaryRecord], QueryError>`. Expose relation ID, space, optional element, physical/virtual and internal/external flags, optional connection geometry reference, level, parent and corresponding boundary when supported by the schema.

- [ ] Write `two_sides_one_wall` with two explicit relationships from #15 and #16 to wall #20. Assert `assert_eq!(wall_boundary_ids, [23, 24])` and missing geometry on both. Include physical, virtual, first- and second-level examples, an external spatial element, dangling target, invalid parent cycle and no boundaries.
- [ ] Run `Test-IfcSemantics space_boundaries` red.
- [ ] Read the declared schema's `IfcRelSpaceBoundary` variants via IFClite entity/slot access. Keep relationship identity even when endpoints repeat. Distinguish a valid optional omission from malformed data according to schema. Preserve unsupported endpoint kinds as diagnostics. Build forward and reverse lookup tables from the same records.
- [ ] Test three outcomes separately. A skipped relationship request yields `QueryError::NotRequested`, a complete read with no links yields an empty slice, and a damaged group yields `QueryError::Incomplete` with source diagnostics. No geometric inference, wall classification or closed polygon follows from a relation.
- [ ] Run `Test-IfcSemantics space_boundaries` green. Commit `Expose authored IFC space boundary evidence`.

### T7. Link hosts to openings and fillings

**Files:** `src/semantics/{mod,openings}.rs`, `tests/host_openings.rs`, `tests/fixtures/semantics/openings.ifc` and README.

**Interfaces:** T3 elements and T6 request → `SemanticIndex::openings(&self, host: &RecordKey) -> Result<&[OpeningRecord], QueryError>`. Expose the opening key, void relationship, all filling relation IDs and target keys with class. Preserve ambiguous hosts and fillings in diagnostics and evidence. Keep valid but conflicting links as candidates. Apply T6's incomplete-group error to dangling or undecodable links.

- [ ] Write `opening_chains` for one wall with a door, a window and an unfilled opening. Assert `assert_eq!(filling_counts, [1, 1, 0])`. Include two candidate hosts, multiple fills, an orphan, missing geometry and an element outside the selected storey. Require distinct evidence for repeated relationships.
- [ ] Run `Test-IfcSemantics host_openings` red.
- [ ] Join `IfcRelVoidsElement` → `IfcOpeningElement` → `IfcRelFillsElement` by scoped keys. Validate endpoint classes. Keep non-window and non-door fillings. Preserve incomplete links and flags. Do not infer traversability, swing, clear size, adjacency or physical position from a bounding box. Door representation stays with [#28](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/28).
- [ ] Run `Test-IfcSemantics host_openings` green. Commit `Trace IFC openings and fillings without guessing missing links`.

### T8. Verify the combined read and record the handoff

**Files:** extend `tests/semantic_source.rs`, `tests/semantic_parity.rs`, `examples/inspect_semantics.rs`, fixture README and repository `docs/verification/ifc-semantics.md`.

**Interfaces:** Same public API as T1–T7. Keep request selection in the consumer's cache key. Never reuse a phase 1 subset as a complete phase 2 answer.

- [ ] Write `combined_read` for an identical source requested first without, then with relationships. Require identical room fields and projection coverage. Verify independent source scopes for identical bytes. Add a large fan-out fixture generated in memory and inject a small test traversal budget. Require a reported limit, never an apparently complete empty list.
- [ ] Run both affected suites before implementation. Confirm the inspection example lacks the required counts.
- [ ] Extend the example to report explicit boundary, void and fill counts independently. Bound traversal by admitted records and list members, deduplicate visited edges, check arithmetic, and report any decoder cut, refused table or exceeded resource limit. Avoid Cartesian expansion of all opening paths. Test malformed data without replacing the last good result.
- [ ] Run both suites green, then repeat milestone checks with relationships enabled. Commit `Verify combined IFC queries and document consumer limits`.

## Milestone checks and handoff

- [ ] Run `cargo fmt --all -- --check` and `git diff --check`. Through the shared runner use `cargo test --workspace --locked` once per release candidate, reusing valid runs, and `cargo check --locked -p bim-drawing-ifc --target wasm32-unknown-unknown` for the portable reader. Check that native preview tests stay gated. Record failures separately. Do not build OCS to verify adapter-only steps.
- [ ] Through the runner use `cargo run --locked -p bim-drawing-ifc --example inspect_semantics -- <path>` on consented local SampleHouse and Beatrix inputs. Compare original source records. The exploratory IFClite 30 read found 4 spaces split 3+1 and 5 classified walls in SampleHouse, 0 spaces and 470 classified walls in the tested Beatrix export. Both had zero explicit boundaries. Use a separate positive export with authored boundaries before claiming real-model boundary coverage. Keep the synthetic positive regression mandatory.
- [ ] Record first read, repeated storey filtering, retained memory and peak memory separately from preparation, sketch and full projection. Verify zero semantic work on the default route and on repeated slider changes. For timed comparisons prepare executables first and use the exclusive runner benchmark mode. Avoid numerical performance promises based on another build.
- [ ] At each milestone review, integrate the qualified adapter change through its own descriptive task branch. Record the tested immutable main commit. Coordinate any OCS dependency update after preview review on its actual base. Keep that adoption in a separate upstream PR.

### Consumer acceptance still required for #27

| #27 acceptance | Covered here | Remaining consumer proof |
|---|---|---|
| Two storeys, repeated names, quantities and drawing agreement | T2–T4 verify source data | Compare the actual tag and MCP output using the same mapping, preferred area and units |
| Ordinary visibility and reliable label placement | T5, T8 verify unchanged sketch and projection | Test concavity, holes and adjacent rooms before automatic positioning. Allow manual placement when uncertain |
| Rename, area revision, manual offset, reopen and second revision | T4 verifies new facts and rejects stale keys | Preserve offsets, formatting, overrides, undo and [layer policy #26](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/26). Check no duplicate tags |
| Splits, merges and ambiguous or missing identities | T1, T4, T8 expose uncertainty | Require review, keep the last accepted drawing on failure and test two placements of the same XREF |

Before OCS adoption, repeat a **real Windows drag and release** through both sliders and the side guide while queries finish. Include rapid successive changes, a depth-dependent guide crop, switching storeys, closing and reopening, and replacing the source before OK. Verify no hang, stack overflow, stale publication or extra projection, and that only the matching full result is inserted. Exercise lines, block, XREF, placement, rotation, legacy reload and dimension bindings. Record the actual OCS and adapter pins. These are future integration checks. Keep #27 open through its consumer acceptance.
