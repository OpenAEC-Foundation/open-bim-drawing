# OCS shared-projection development preview

## Scope

User requested a real OCS development viewer using this repository's current kernel, before improving its known edge policies. This is an opt-in evaluation prototype, not an upstream production migration. Core implementation baseline: `fba669cfff05674284f1716b58c224353bbede38`. OCS source baseline: `f50150bf4bda58d18b9e7376ae480d23ede67721`.

The task-owned OCS checkout at `C:/Users/bjorn/.codex/worktrees/first-floor-plan-consumers/ocs` is now on `codex/shared-projection-preview`, reusing the existing default `target/`. Its earlier reference helper is unchanged and remains archived in this repository. Historical reference freezes are not re-described as current checkout freezes.

## Integration boundary

`scripts/prepare_ocs_projection_preview.py --ocs <checkout>` installs `integrations/ocs/shared_projection.rs` and adds an optional path dependency and feature. The root feature `shared-projection` forwards to `ocs_io/shared-projection`. Only the geometry call inside existing `ifc_plan::entities` changes when enabled; the default route retains `section::plan_at`.

The adapter borrows OCS `PlanModel` meshes and maps all mesh batches with the same express ID to the same object. IFC GlobalIds are persistent object identities; missing IDs use explicit snapshot-local identities and the core's corresponding diagnostics. The input file label identifies the preview source, with the original content digest as revision. This file-label identity is adequate for this single-input preview, not a future federation/source identity contract.

Metre/local placement remains unchanged. Scene origin is the existing OCS anchor; cut height becomes local cut Z. Returned f64 XY values are converted directly to external CAD millimetres. Existing entity generation still owns terrain layers, IFC-CUT/IFC-PROJECTION, XDATA including STEP IDs/GlobalIds, and the empty-result command error. No silent fallback occurs if the shared kernel rejects the request. Diagnostics are logged grouped by code to avoid flooding the browser.

The original OCS CAD endpoint rule gives cuts precedence over projected lines with exactly the same snapped endpoints. Consolidation changes subdivision, so a consolidated cut can now remove a projected duplicate that survived the old raw-segment endpoint check. Tests permit a cut to cover a legacy projected stroke, never a projected stroke to replace a required cut; source sets and full collinear interval coverage remain checked at the original 0.1 mm comparison scale. Line/entity counts and subdivision are not asserted identical.

## Observed tests

- Initial adapter RED: 3 expected missing-adapter failures, one invalid-depth check passed.
- Connected adapter: all 7 selected IFC-plan tests passed; the explicit utility exporter remained intentionally ignored.
- Real-file comparison initially exposed the endpoint/cut-precedence difference above; no geometry tolerance was widened and no kernel implementation was changed to conceal it.
- Final focused gate: 8 passed, 1 intentionally ignored exporter, 0 failures. Includes three original IFC fixtures (`two-walls.ifc`, `wall-moved.ifc`, `wall-with-opening.ifc`) at heights 0.8, 1.2 and 2.4 m, compared in both directions against original OCS line/source coverage. Also checks one object split over two meshes, absence of the triangulation diagonal, external anchors of a million metres, missing GlobalId provenance and invalid depth.

Command: `cargo test -p ocs_io --locked --features shared-projection --lib ifc_plan:: -- --nocapture`, through the shared runner with explicit 3600 second admission wait. Receipts are retained in task-local `compat-runs/`; selected terminal evidence will be retained with the completed preview.

The previously verified core 42-test suite, Python integrity checks and seven-case genuine OCS/Suite comparison remain valid for the unchanged kernel. These fixtures do not prove parity for arbitrary large IFC models.

## Viewer build and serving

Finite build: run `scripts/build_ocs_projection_preview.ps1` through the shared runner. It uses existing Trunk 0.22.1, wasm-bindgen 0.2.108 matching the lockfile, and Git's sh, with command-local PATH only. It preserves OCS's dev profile/configuration/default cache and existing post-build release worker pipeline. No indefinite compiler watcher is started.

After a successful build, `scripts/serve_ocs_projection_preview.py --root <ocs>/dist --port 8791` serves only finished artifacts at loopback `/app/`, with cross-origin-isolation headers. The server is lightweight and runs outside the build slot. It must not be presented as ready before actual app startup verification. The browser remains hidden; the user opens the supplied link in their own browser.

Web build/startup verification: PASSED. The complete Trunk pipeline exited 0 with admitted=true and drain_confirmed=true. Main dev compilation completed in 29m51s; original release worker compilation completed in 5m39s. The hidden in-app browser showed the complete Dutch OCS home screen, created a new drawing and accepted IFC2PLAN command text; captured startup error/warning logs were empty. The optional automatic file-chooser attempt lost its browser-control continuation; no successful browser IFC import/projection is claimed. Native real-IFC projection tests remain the demonstrated geometry integration gate. The temporary verification tab was closed, and no viewer was shown in the side panel. Prior broad OCS workspace and Suite release gates remain OPEN; this preview does not claim their success.

## Structured follow-up

- [Object/skin adjacency boundaries, #1](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/1)
- [View-dependent silhouettes, #2](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/2)
- [Ambiguous mesh-edge policy, #3](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/3)

None of these proposed kernel improvements is included in this preview, preserving a comparison baseline.

## Retention

Keep the core worktree, OCS preview checkout, adapter source, focused-test evidence, native default cache, and the single required WASM dev target plus OCS's existing release worker target for this active viewer evaluation. The Suite reference checkout/cache remains retained for the earlier unintegrated reference work; no Suite build is requested here. Other tasks' IFCCAD worktrees and shared web tools remain untouched. No merge, push or publication is authorized by starting this local viewer.

## Independent preview review

One fresh read-only review traced the application command through the adapter to CAD materialization. Important finding: preparation initially omitted Cargo.lock, so a pristine checkout could not use the documented --locked commands. Corrected in one fix pass: pure lock transformation with observed REDs then GREEN; all 14 Python preparation/reference tests pass, and the original pinned lock transforms byte for byte into Cargo's actual resolved lock. No compiled input was changed during the running web build.

Deferred Minor: the preview currently reuses source revision as result_id, contrary to the per-invocation identity contract. Results are consumed immediately; no observed CAD effect and no persistent result matching. Track before persistent integration in [issue #4](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/4). No second review was requested. Browser startup remains an executor check, not a reviewer certification.

Local server plumbing was exercised with a temporary loopback fixture: root redirects to /app/, HTTP returns 200, and both isolation headers are present. This checks serving only, not the still-building application. Free C: measured 357.9 GiB; no storage threshold crossed. The unused downloaded Trunk copy was removed from the verified task-local compat-runs/tools path; the existing shared web tools remain the ones used by the build.

Preparation idempotence was checked against the actual task-owned checkout twice: source, adapter, both manifests and Cargo.lock retained identical SHA256 values and modification times. The independent review fix does not invalidate the active compiled-input snapshot.

## Running viewer

Loopback server PID 18384 serves [the preview](http://127.0.0.1:8791/app/?embed=1). The embed query disables the existing service-worker registration for this test URL; the application UI is unchanged. The server window is hidden and performs no compilation. Its lifecycle record/logs are in task-local compat-runs/ocs-preview-server.*. The complete main app, release worker and source-input manifest are present under the existing OCS dist/app directory. Selected terminal receipts and build inputs are in ocs-preview/ beside this report. Browser file loading is left for manual evaluation; no takeover or user action in the internal browser is pending.

Final branch audit: core continuation uses codex/ocs-projection-preview, based on the retained feat/first-floor-plan baseline; the original design checkout remains on docs/projection-input-design. Both base refs remain needed for review. OCS retains its pinned source branch and the earlier reference alias, with the test-only exporter and new optional adapter uncommitted in that consumer checkout. Their minimal regeneration sources are recorded in core. Live remote head queries found neither new preview branch published. Earlier other-owner OCS worktrees listed in first-floor-plan-slice.md remain preserved for their unresolved ownership/integration checks. No branches, worktrees, active target caches or shared tools were removed.

## Runtime versus compiler-cache retention clarification

PID 18384 serves exactly C:/Users/bjorn/.codex/worktrees/first-floor-plan-consumers/ocs/dist; the running app uses dist/app and dist/app/worker_pkg, not Cargo target directories. Preserve those runtime artifacts and the serving source. Separately, OCS native target/debug relates to the original still-OPEN workspace qualification, and Suite native target/debug to the original still-OPEN consumer-helper qualification; neither is currently queued and no pass is inferred. The successful OCS WASM debug/release compiler output and associated host build output have no concrete next WASM rebuild scheduled: the next user step is visual evaluation, and issues are backlog only. Classify them for task-owned cleanup review after exact path/process/cache-lock/content checks, rather than claiming the static server needs them. Core target is likewise not a server dependency; all current core checks are complete. No new scan, build or deletion was performed for this clarification. Selected evidence, source, shared tools and finished dist remain retained.
