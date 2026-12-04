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

- [x] Run `cargo test --workspace --locked` and `cargo clippy --workspace --all-targets --locked -- -D warnings` through the runner; reuse unchanged earlier external SampleHouse/browser qualification.
- [x] Publish the current core implementation on its task branch and create the corresponding core PR against main. Record the immutable Git SHA used by OCS.
- [x] Preserve this branch while the OCS manifest pins its commit, including after any squash/rebase merge until the consumer pin is updated.

## Task2: Replace the OCS preview switch with the shared default

- [x] Create codex/use-open-bim-drawing from freshly fetched main in the existing consumer checkout. Preserve the prototype ref/runtime and local generated-output exclusions.
- [x] In `crates/ocs_io/Cargo.toml` add mandatory Git-pinned `bim-drawing` and `bim-drawing-ifc`; update only the required lock graph.
- [x] In `crates/ocs_io/src/ifc_plan/mod.rs`, retain `PlanModel`, `Storey`, `PlanLine`, `load_model`, `load_model_for_source`, `source_basename`, and `entities`; make the prepared model and diagnostic list unconditional. Remove old direct IFC preparation and `section.rs` geometry code, keeping CAD conversion/XDATA.
- [x] Port qualified `prepared_loader.rs` and `shared_projection.rs`, removing preview naming and local-only helpers. Retain the frozen nine IFC before-loader cases plus CAD/source/range/selection tests; adapt the coincident-source regression to a real IFC fixture rather than constructing private legacy meshes.
- [x] Route both root `src/app/commands/ifc_plan.rs` and `crates/ocs_io/src/io/xref/ifc_slice.rs` through source-labelled preparation. Port the bounded warning UI and retained-warning regression in `crates/ocs_ui/src/ui/window/ifc_plan.rs` and its test module.
- [x] Add the warning attribute to every existing locale catalog, with reviewed English/Dutch and English fallback entries elsewhere, preserving key parity.
- [x] Run focused native ocs_io IFC/XREF tests, the explicit local SampleHouse CAD test, warning/readiness UI tests, and current-main app/worker WebAssembly compilation checks. Preserve profiles/targets/cache directories. Document any unrelated upstream failure without calling it a pass.

## Task3: Review and open the OCS PR

- [x] Request one independent review of the production migration; fix important findings with focused verification.
- [x] Confirm the public dependency resolves without local paths, audit the final diff, retain only the necessary adapter/tests/docs, and commit on the OCS task branch.
- [x] Push to the user's existing OCS fork and create the upstream PR, linking the core PR/revision, relevant original IFC2PLAN work, actual checks and remaining limits. Follow CI to a concrete reviewable state.
- [x] Audit retained task refs/worktrees and report exact dependency pins, source/runtime locations and cache reasons. No merge or production rollout is implied by opening the PR.

## Approved compatibility extension

The user explicitly chose the complete IFC2PLAN/XREF migration, including
version-bound compatibility in this repository. No projection implementation
remains in OCS. This extends Task2; it does not implement a general continuity
matcher or silently migrate old references.

- [x] Add `ProjectionProfile::{SharedV2,OcsLegacyV1}` and `project_with_profile`
  without adding required fields to existing requests. Keep `project` as SharedV2.
- [x] Freeze the original OCS f32 algorithm in the geometry crate. Accept only
  its supported evaluated f32/identity-placement/downward-plan/options contract;
  preserve raw subdivision, exact-endpoint cut precedence and contributor union.
  Return the same attributed ProjectedView with explicit legacy semantics and
  actual raster metadata. Reuse shared validation/report construction.
- [x] Add `PreparedPlan::project_with_profile`; legacy requires unfiltered All
  geometry. Keep IFC preparation in bim-drawing-ifc and geometry in bim-drawing.
- [x] Pin exact subdivision/source comparisons to the existing genuine OCS
  export, beyond the earlier physical-coverage tests. Fail unsupported settings.
- [x] OCS imports new plans with SharedV2. IFC-XREF v1 tags select OcsLegacyV1;
  newly created references persist a v2 tag with an explicit SharedV2 profile.
  Preserve old v1 tags when saving legacy references; reject unknown profiles.
- [x] Preserve the legacy XREF hash namespace and normalized-BOM source digest.
  Freeze genuine old geometry/handle data from the old OCS source and test
  legacy read/regenerate, DWG/DXF save/reopen, unchanged handles, and associative
  dimensions including a moved-wall reload. Test new profile persistence too.
- [x] Publish the verified new core revision and update only the two Git pins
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


## Publication checkpoint

The [OCS draft PR #4146](https://github.com/HakanSeven12/OpenCADStudio/pull/4146)
is open. The requested [incremental-build follow-up #4147](https://github.com/HakanSeven12/OpenCADStudio/issues/4147)
was filed afterwards and references that migration.

Focused OCS tests: 17 passed. The explicitly run local SampleHouse test also
passed, producing 2664 CAD lines. Core source ebd7900 passed 93 tests and strict
Clippy; documentation head 62db60d does not change that Rust source. The CI
dev-profile WASM app/worker check passed on merge commit 65fa3923, so its app
qualification is reused. Native host/UI and the separate release-profile worker
gate remain open. The PR is mergeable against observed upstream 85a65f8cc;
the baseline is kept fixed while these gates run.


## 4 December verification update

OCS head 0e7faabcd contains two UI-test-only corrections; production code and
the ebd7900 Git pins are unchanged. The native test targets pass local
cargo check --locked -p OpenCADStudio -p ocs_ui --lib --tests (15m52s).
Run a targeted test-target check early for adapter/UI edits before expensive
native code generation/linking. The original release worker check passed
separately (3m12s), and current-head dev WASM CI passed. Full Windows/Linux
runtime CI remains open. The interrupted local native check is not counted as
a pass or needlessly duplicated; fresh actual PR CI supplies that qualification.

The own obsolete feat/first-floor-plan and OCS reference-alias refs were removed
after replacement/pin/worktree/PR/script checks; their commits remain reachable.
Other tasks unique or active work and all needed caches/viewer assets remain.

## Final relevant-gate qualification

All eight root IFC-XREF probes passed on both Linux and Windows. Windows root
tests report4162passed/0failed/16ignored; Linux4162passed/1failed/16ignored,
with the unchanged offscreen GPU GLSL test as the sole failure. Windows later
stopped at the upstream Taiwanese-catalog duplicate-key test: its real merge
parent539a3319e already contains all117duplicate keys. The candidate adds only
one unique warning attribute. These full-workspace failures are disclosed,
not treated as passes. Focused local IFC UI runtime passed2tests, exit0/draintrue.
Core integrated independently on main via8d8dea3, preserving the ebd7900 pin.
No additional OCS source changes or full build are needed for this qualification.
