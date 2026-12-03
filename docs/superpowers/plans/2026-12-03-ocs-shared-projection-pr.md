# OCS shared IFC projection upstream PR plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to execute this continuation inline. One fresh whole-change review before publication of the OCS PR.

**Goal:** Submit an OCS PR that uses open-bim-drawing by default for IFC2PLAN and IFC XREF preparation/projection.

**Architecture:** Carry the already approved and browser-qualified prepared-model integration into current OCS main. OCS owns dialogs, CAD conversion, layers, XDATA and XREF updates; `bim-drawing-ifc` owns IFC preparation and selection, and `bim-drawing` owns projection. Use immutable, publicly fetchable Git dependencies rather than local paths or an optional preview backend.

**Tech stack:** Rust/Cargo, IFClite30, existing OCS native and WebAssembly targets.

**Spec:** Existing approved `../specs/2026-12-02-ifc-loading-and-selection-design.md`, input/output designs, and qualified implementation at396735e. The user accepted the working viewer and requested the upstream PR; this is its delivery continuation, not a new projection algorithm or UI redesign.

## Constraints and review focus

- Preserve the existing live dist-warnings viewer, caches, source identity, millimetre output, layers, XDATA and XREF handle/reload behavior.
- Keep explicit CSG warning mode in OCS, fatal malformed inputs, warning visibility and readiness; the library default remains strict.
- Preserve all current-main dependency revisions except the new pinned shared crates. No local absolute dependency/test paths in the OCS PR.
- Reuse the current consumer checkout; its qualified prototype is saved on codex/shared-projection-preview atb81c9602d. Do not copy caches/checkouts into archives.
- Use the shared runner with3600s admission waits for every compilation. Future complete web builds use the installed OCS chain; a changed default-feature pipeline needs explicit adaptation, not a bypass.
- Verify missing GlobalIds, coincident contributors, directory basenames, invalid ranges, normal fixture warnings, CSG fallback, and stable XREF reload/DWG-DXF source metadata.
- Keep the unrelated ribbon layout issue#4122 separate.

## Task1: Publish a fetchable core revision

- [ ] Run `cargo test --workspace --locked` and `cargo clippy --workspace --all-targets --locked -- -D warnings` through the runner; reuse unchanged earlier external SampleHouse/browser qualification.
- [ ] Publish the current core implementation on its task branch and create the corresponding core PR against main. Record the immutable Git SHA used by OCS.
- [ ] Preserve this branch while the OCS manifest pins its commit, including after any squash/rebase merge until the consumer pin is updated.

## Task2: Replace the OCS preview switch with the shared default

- [ ] Create codex/use-open-bim-drawing from freshly fetched main in the existing consumer checkout. Preserve the prototype ref/runtime and local generated-output exclusions.
- [ ] In `crates/ocs_io/Cargo.toml` add mandatory Git-pinned `bim-drawing` and `bim-drawing-ifc`; update only the required lock graph.
- [ ] In `crates/ocs_io/src/ifc_plan/mod.rs`, retain `PlanModel`, `Storey`, `PlanLine`, `load_model`, `load_model_for_source`, `source_basename`, and `entities`; make the prepared model and diagnostic list unconditional. Remove old direct IFC preparation and `section.rs` geometry code, keeping CAD conversion/XDATA.
- [ ] Port qualified `prepared_loader.rs` and `shared_projection.rs`, removing preview naming and local-only helpers. Retain the frozen nine IFC before-loader cases plus CAD/source/range/selection tests; adapt the coincident-source regression to a real IFC fixture rather than constructing private legacy meshes.
- [ ] Route both root `src/app/commands/ifc_plan.rs` and `crates/ocs_io/src/io/xref/ifc_slice.rs` through source-labelled preparation. Port the bounded warning UI and retained-warning regression in `crates/ocs_ui/src/ui/window/ifc_plan.rs` and its test module.
- [ ] Add the warning attribute to every existing locale catalog, with reviewed English/Dutch and English fallback entries elsewhere, preserving key parity.
- [ ] Run focused native ocs_io IFC/XREF tests, the explicit local SampleHouse CAD test, warning/readiness UI tests, and current-main app/worker WebAssembly compilation checks. Preserve profiles/targets/cache directories. Document any unrelated upstream failure without calling it a pass.

## Task3: Review and open the OCS PR

- [ ] Request one independent review of the production migration; fix important findings with focused verification.
- [ ] Confirm the public dependency resolves without local paths, audit the final diff, retain only the necessary adapter/tests/docs, and commit on the OCS task branch.
- [ ] Push to the user's existing OCS fork and create the upstream PR, linking the core PR/revision, relevant original IFC2PLAN work, actual checks and remaining limits. Follow CI to a concrete reviewable state.
- [ ] Audit retained task refs/worktrees and report exact dependency pins, source/runtime locations and cache reasons. No merge or production rollout is implied by opening the PR.

## Approved compatibility extension

The user explicitly chose the complete IFC2PLAN/XREF migration, including
version-bound compatibility in this repository. No projection implementation
remains in OCS. This extends Task2; it does not implement a general continuity
matcher or silently migrate old references.

- [ ] Add `ProjectionProfile::{SharedV2,OcsLegacyV1}` and `project_with_profile`
  without adding required fields to existing requests. Keep `project` as SharedV2.
- [ ] Freeze the original OCS f32 algorithm in the geometry crate. Accept only
  its supported evaluated f32/identity-placement/downward-plan/options contract;
  preserve raw subdivision, exact-endpoint cut precedence and contributor union.
  Return the same attributed ProjectedView with explicit legacy semantics and
  actual raster metadata. Reuse shared validation/report construction.
- [ ] Add `PreparedPlan::project_with_profile`; legacy requires unfiltered All
  geometry. Keep IFC preparation in bim-drawing-ifc and geometry in bim-drawing.
- [ ] Pin exact subdivision/source comparisons to the existing genuine OCS
  export, beyond the earlier physical-coverage tests. Fail unsupported settings.
- [ ] OCS imports new plans with SharedV2. IFC-XREF v1 tags select OcsLegacyV1;
  newly created references persist a v2 tag with an explicit SharedV2 profile.
  Preserve old v1 tags when saving legacy references; reject unknown profiles.
- [ ] Preserve the legacy XREF hash namespace and normalized-BOM source digest.
  Freeze genuine old geometry/handle data from the old OCS source and test
  legacy read/regenerate, DWG/DXF save/reopen, unchanged handles, and associative
  dimensions including a moved-wall reload. Test new profile persistence too.
- [ ] Publish the verified new core revision and update only the two Git pins
  in OCS before final production checks/review/PR.

## Agreed development loop

The user confirmed that real IFC2PLAN/XREF integration still needs an OCS build
at each integration round. Catch geometry problems before that expensive gate:
core fixtures first, then an independent DXF result opened in a prebuilt OCS
viewer, and only then the actual pinned-library consumer checks. Keep one OCS
baseline per development round instead of continually following main.

OCS already provides the same-origin `?embed=1` / `ocs:open` ArrayBuffer bridge
for this DXF preview. Its host_bridge source is unchanged between the accepted
prototype b81c9602d and current e766db75 main. A standalone generator/preview
wrapper can use that public drawing boundary without recompiling OCS. This
preview does not qualify IFC import, XREF persistence/reload or associations.
The dedicated preview harness is a follow-up; do not interrupt the current
necessary component build or claim that harness has already been delivered.

## Follow-up issue after the OCS PR exists

The user requested an OCS issue about reducing incremental integration-build
cost, then explicitly deferred filing until the open-bim-drawing adoption PR
is open. File it only after that OCS PR, linking the concrete migration.
Check for an existing equivalent issue first. Investigate a small IFC/CAD
adapter build boundary and headless tests with minimal dependencies: current
ocs_io reaches ocs_base (full iced defaults) and ocs_model (ocs_solid), so even
its focused cold IFC tests compile GPU and solid-kernel dependencies. Do not
claim that every kernel edit rebuilds unchanged third-party crates or that
the observed cold build is a measured warm incremental regression. Request
separate cold/unchanged/core-body/core-API/OCS-update timing evidence and preserve
the real IFC2PLAN/XREF integration gate. DXF embed is an earlier visual check,
not a replacement for the host integration.
