# OCS shared projection evaluation preview

**Goal:** Deliver the requested local Open CAD Studio viewer with the actual `bim-drawing` crate generating IFC2PLAN geometry. This is an evaluation prototype, not approval to migrate upstream production or repair geometry.

**Architecture:** Reuse the task-owned pinned OCS checkout and its default caches. An opt-in `shared-projection` feature calls an adapter over OCS's already loaded `PlanModel`. Keep IFC loading, dialog, CAD layers, terrain classification, units, XDATA provenance and exact-endpoint cut precedence. Borrow positions/indices, map express IDs to object handles, use IFC GlobalIds where available and explicitly diagnosed local identities otherwise. Preserve f64 output until CAD materialization. No silent fallback to the legacy generator on failure. The original kernel stays available in a default build and for reference tests.

**Validation boundary:** Existing seven-case original-kernel parity is evidence for small shared inputs, not arbitrary IFC integration. Add adapter tests for multiple mesh batches of one object, metre/local origin to external millimetres, coincident source provenance and real two-wall/opening IFC fixtures. Run focused `ocs_io` tests through the shared runner. Build the actual OCS web app and its existing worker pipeline through the runner. Serve finished artifacts with a lightweight loopback server, outside the slot; do not run a watcher that starts uncoordinated compiles. Inspect only in a hidden browser.

**Constraints:** Feature off retains upstream behavior. No Suite build. Existing reference helper remains unchanged and archived manifests stay historical. No promises of all-model parity or timing benchmarks. Don't implement silhouettes/object grouping/ambiguous-edge improvements in this experiment. User has requested issues for those improvements. No visible embedded development viewer, global compiler policy changes, merge or publication. All necessary heavy commands use `--wait-seconds 3600`.

## Steps

- [x] Inspect existing IFC2PLAN and web startup, preserve baseline and task-owned checkout; audit branches/caches.
- [x] Add reusable adapter source and reproducible opt-in checkout patch, plus focused real-loader/CAD tests.
- [x] Run focused adapter tests, build OCS web app and worker using existing profiles/configuration; record evidence.
- [x] Start loopback static server hidden, verify app readiness and new projection path where supported by existing automation; provide link.
- [x] Create separate core issues for object/skin adjacency boundaries, view-dependent silhouettes and explicit ambiguous-edge policy; reference current behavior and testable acceptance criteria.

## Open checks

The earlier broad OCS workspace and Suite release gates remain unproven. This prototype's focused tests and actual web build qualify its development use only. Preserve active default caches until review/integration or explicit cleanup.
