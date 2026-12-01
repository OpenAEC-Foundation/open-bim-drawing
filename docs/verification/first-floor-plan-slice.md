# First floor-plan slice execution record

Plan: [approved plan](../superpowers/plans/2026-12-01-first-floor-plan-slice.md).
Status: execution in progress. Do not treat the slice as complete until both real consumer exports and parity checks pass.

## Checkouts and caches

- Core: `C:/Users/bjorn/.codex/worktrees/first-floor-plan/Open BIM Drawing`, branch `feat/first-floor-plan`, base `ea024af4a4d901897fef46a61a380b5856932787`. One Cargo cache: `target/` in this worktree.
- OCS reference: `C:/Users/bjorn/.codex/worktrees/first-floor-plan-consumers/ocs`, branch `codex/shared-floor-plan-reference`, pinned base `f50150bf4bda58d18b9e7376ae480d23ede67721`; its own default `target/` and original `.cargo/config.toml` retained.
- Suite reference: `C:/Users/bjorn/.codex/worktrees/first-floor-plan-consumers/suite`, same task branch name in that repository, pinned base `50bae3d24f4df55fe47ed739ac4cf4d2c826fa96`; default `target/` and original config/features retained.

The user confirmed Suite had no local checkout and that OCS checkouts exist under IFCCAD/.worktrees. The older `ocs-ifc2plan` checkout has substantial uncommitted changes, on `ifc2plan` at `d550d12cc8dd1193938b10a209b792d0d6607b3e`; it was left intact. Its dependent worktrees are also retained for their owners. No existing cache was moved or compiler configuration changed.

## Checks observed so far

All finite compiler/test work uses the installed shared runner with `--wait-seconds 3600`. Before the first compile, status was idle and an elevated process inspection found no unwrapped Cargo/rustc/Clippy/CMake/Ninja/Trunk work.

- Contract tests: observed six expected RED failures, then 6/6 passed.
- Sourced cuts: observed five unsupported-stage failures, then 5/5 passed.
- Feature edges: observed four unsupported-stage failures, then floor-plan suite 9/9 passed. The planned edge assertions run through the public integration API rather than a duplicate private test group.
- Visibility: observed six unsupported-stage failures, then floor-plan suite 15/15 passed.
- Consolidation: observed missing interval-operation failure, then full core tests 28/28 passed (21 public geometry, 6 contract, 1 short attribution atom).
- Hidden attribution retention: observed the expected assertion failure before pruning; the focused green run passed and the full suite passed.
- Python freeze tests: observed six missing-implementation errors, then 6/6 passed. Added reference-integrity coverage then observed the intended missing-operation failure; all 8 Python tests passed.
- Consumer parity: all four tests executed and failed explicitly for missing actual exports. No handmade golden or skip path is supplied.
- OCS/Suite utility export builds have started with their exact planned `--locked --lib ... -- --ignored --exact` commands, without the required environment variables for their first RED run. Compilation is ongoing. Their production kernels have only a test-child declaration addition.

A small explicit memory estimate (0.5 GiB) is used for stdlib Python/Git fixture tests; a 1 GiB estimate for the dependency-free core parity build follows the observed sub-GiB fresh core compilations. Consumer cold builds retain the runner's conservative defaults. No queue cancellation, resource-limit increase or process termination is used.

## Numerical profile and deliberate boundaries

Runtime f64 arithmetic, edge snap/min geometric-visible run 1e-4 m, crease angle 20 degrees, depth raster long side 2048/min pixel 1e-4 m, bias 0.02 + 4 pixels, sampling 1.5 samples/pixel. Additional inherited thresholds: normal magnitude 1e-12, constant-depth edge denominator 1e-9, raster triangle area 1e-9 pixels squared and barycentric tolerance -1e-4. Consolidation bins normalized directions at 1e-10 and line offsets at the requested edge snap, retaining exact interval endpoints for attribution atomization. Minimum length is applied before atomization.

Depth polygons are clipped at both slab ends; raster extent still includes the original intersecting face vertices, preserving the source extent policy. Checked raster and per-edge sampling limits are 16,777,216 cells/steps. A source fingerprint identifies unreleased core builds; it is a generation label, not a cryptographic integrity guarantee.

Scene-level adjacency preserves the legacy coincident-face limitation. Equal-normal separately attributed coincident facets can suppress each other's contours; ambiguous incidence is diagnosed. Per-object contours are future work. Same exact object/mesh/triangle/placement occurrence is counted once while retaining all contributions.

Core roles stay separate; OCS CAD endpoint-role precedence is outside comparison. Valid empty core output is Complete even where an OCS command may reject no lines. Suite's original output is coordinate-only and is never assigned invented source keys. Comparison is same-input regression, not continuity matching. Full Suite Cut regions/hatching and production CAD/XREF integration remain later work.

## Open gates

Actual OCS and Suite exports, post-export frozen-input verification, full parity, final native tests/Clippy/WASM/example checks, applicable consumer CI checks, final independent review and cleanup audit remain OPEN. No final parity/completion claim is made here.
Inherited raw cut intersections in both consumer kernels reject only zero-length lines; the shared core applies its approved 1e-4 m geometric minimum. Reference metadata records cut_min_segment_metres=0 separately from the visible-run minimum. The common parity fixtures stay above that cutoff; no all-input bitwise/kernel-equivalence claim is made.
Observed upstream build warning (unmodified OCS): crates/ocs_model/src/entities/table.rs:304, whole_text_inline_height is dead code. This is not a shared-core Clippy result and the frozen consumer source is left intact.

## Actual frozen comparison

Both consumer utility tests completed successfully with exactly one executed test and seven exported cases. Post-export source/helper/fixture verification succeeded. The two genuine baseline files and source-only exporter artifacts are checked in; original manifests and authoritative runner receipts are retained under `docs/verification/references/`.

OCS export request `bdf65cffce184bef9744ab5d2263dc9e` and Suite export request `f2851d5c10024379a60161bc3a3d5804` both have admitted=true, exit_code=0 and drain_confirmed=true. OCS export peak commit was158826496 bytes; its static small-scene bound and unchanged fully compiled context supported the explicit1GiB estimate.

`cargo test --workspace --locked` through the runner passed37 tests: 1 short-attribution-atom unit test,4 genuine consumer-parity tests,24 floor-plan tests and8 input tests. The three added robustness tests were each observed RED before correction: view-space key overflow incorrectly returned Complete; extreme finite coordinates timed out in NaN interval processing; signed-zero placements caused zero edges instead of four. View-relative key/extent validation, finite interval checks and canonical signed-zero placement keys resolve those cases. The full suite is green after those changes.

The required OCS workspace check is now running, with the original LC_ALL=C and original command/features/cache. It uses an honest12GiB estimate based on the heavy initial consumer compilation and additional application test targets; the runner chose solo admission/compiler jobs1. This is a required workspace feature-union check, not an extra cache location. Core Clippy/WASM/example and Suite release/web gates remain pending.
