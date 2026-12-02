# IFC preparation verification

Local evaluation, 2 December 2026. No production feature switch, push or merge.

`bim-drawing-ifc` owns one full IFClite 30 geometry pass. `PreparedPlan` borrows
buffers and binds selected batches to its private view. The optional OCS route
owns this prepared model, keeps UI metadata and converts core output to existing
millimetre CAD lines/XDATA. Both IFC import and XREF pass a source label at load
time. It identifies one input in this preview, not a universal model registry.
Every OCS projection obtains a fresh random result identity.

Storey elevation plus offset gives an absolute cut. Object bounds are tested in
the prepared local metre frame against the closed padded depth range. All batches
of retained objects survive. Unknown bounds are retained. The complete scene
still undergoes core request validation before filtered projection: filtering
cannot conceal numeric or strict identity errors. Participation warnings can
differ when an object no longer participates. Only post-meshing selection is
optimized; full tessellation cost and existing edge/visibility policies remain.

## Compatibility evidence

The frozen pre-migration CAD output is
[ocs-before-loader.json](ifc-preparation/ocs-before-loader.json), SHA256
`d07900763d83b864a84991dfca501b1ab1d5db53378f3697f563ad6a52503070`.
The actual pinned OCS checkout `f50150bf4bda58d18b9e7376ae480d23ede67721` produced
it using this repo's old shared adapter at `50e9b4d`, before replacing its loader.
The capture utility is retained in `integrations/ocs/capture_before_loader.rs`;
its temporary consumer module was removed after capture. Nine cases: three
original fixtures at 0.8, 1.2 and 2.4 m, depth 3 m. Its wrapped execution exited
successfully with confirmed Job drain. No hand-filled golden output.

The migrated native OCS test compares both `All` and `DepthRange` against all nine
frozen cases using bidirectional collinear interval coverage, exact line roles
and STEP source sets, tolerance 0.1 mm. It also checks actual CAD XDATA, missing
GlobalId fallback, reuse across changed settings and fresh result identifiers.
The original seven-case OCS/Suite producer baselines remain unchanged.

Reader: 38 passing tests (17 private invariants, 12 loading, five selection,
four parity). Parity covers nine original views plus nine unit/placement/crossing
storey views. Real filtering removes triangles; empty selection is checked.
Comparator fault injection rejects geometry/source/role changes. Actual borrowed
buffer addresses and an instrumented backend-pass counter verify reuse.
Core: 44 passing tests, including genuine consumer comparisons and request
preflight regressions. OCS enabled IFC-plan group: six passed, one explicit
exporter ignored. Disabled legacy group: three passed, one exporter ignored.
The existing registered IFC XREF reload/cache test also passes separately.
These are focused groups, not full application CI.

## Deliberate admission changes

SHA256 covers original bytes before BOM/whitespace normalization. Bounded STEP
admission rejects incomplete/malformed records and duplicate STEP identifiers
before valid-empty success; it is not complete EXPRESS validation. Reported unit
refusals, malformed buffers and CSG/product/input failures now fail explicitly.
Aggregate prepass refusals alone are warnings, not proof of missing products.
OCS logs preparation warnings and shows them in its command history. A successful
load concerns supported geometry and does not certify every IFC representation.
The reader accepts valid empty models; OCS retains its no-lines drawing error.

## Reproduction and remaining gates

Use `scripts/prepare_ocs_projection_preview.py --ocs <own pinned checkout>`.
It adds optional path dependencies/features and the complete two-package lock
delta originally produced by Cargo. Pristine-pin bootstrap reproduces that actual
resolved lock byte-for-byte; the installer checks the original graph fingerprint,
rejects conflicting/incomplete reader entries, and leaves repeat bytes/mtimes
unchanged. Existing IFClite/SHA versions are reused. Checks use `--locked`.
Default OCS retains its legacy path. Compile through the shared Windows runner.
The example accepts filename, caller source key, absolute cut and depth and
compares full and filtered output from one load. Web output stages to
`dist-prepared/app`, preserving served `dist/app` until replacement is verified.

The single fresh review and its one fix pass are complete; see
[review record](ifc-preparation/review.md). The actual web build passed with
confirmed admission and Job drain: main dev build 3m09, original release worker
11.64 seconds. These are observational warm-build times, not a benchmark.
All 32 frozen source/configuration files still matched the completed build.

Hidden browser qualification passed: opened the new app, made a drawing, selected
the real `two-walls.ifc`, saw Ground floor at 0 m with cut offset 1.2 m and depth
1.5 m, and generated the plan. Both wall outlines rendered. Selecting a line showed
`IFC-CUT`, coordinates (-100,-2000,0) to (-100,2000,0) mm, source `two-walls.ifc`
and `IFCWALL`. Captured browser console errors were empty. The upload/observation
tool call took 74.6 seconds; automation latency and application work were not
separated, so this is not an IFC loading-time measurement. The former chooser
automation limitation did not recur. The test tab was closed, never shown in the
side panel. Worker artifacts were built and checked for HTTP reachability; this
does not claim every separate worker operation was exercised.

Live viewer: <http://127.0.0.1:8792/app/?embed=1>. Task server PID 50904 serves
`C:/Users/bjorn/.codex/worktrees/first-floor-plan-consumers/ocs/dist-prepared`.
After browser qualification, old task server 18384 was identified by exact command
and creation time and stopped. The new index, main WASM, worker JS and worker WASM
all returned HTTP 200 after cleanup. Runtime uses completed files, no compiler or
watcher. Browser/build/assets evidence is adjacent.

Earlier broad OCS workspace and Suite qualification gates remain OPEN. They are
distinct from these successful focused tests. See [retention and cleanup](ifc-preparation/retention.md)
for the cache-cleanup mistake affecting the next broad OCS build. Local commits
remain for joint review; no push, merge, production switch or Suite build.
