# OCS migration qualification

Core source: `ebd7900cfc43a042a75a3447d309b2c12f3a895a`.
OCS candidate: `0e7faabcd4aad019db0a32d39609c2e0933908ff`, based on
`e766db75c4fe24d0e2e6505e24b0f0ac8a488a3d`.
Production code is unchanged from the initially qualified 678014645; the later
commits correct only the UI test: `y + height` replaces the nonexistent
`Rectangle.bottom()`, and the loading simulator is scoped before mutating its
borrowed dialog state. Full native CI observed both actual compiler failures.
The corrected native test targets now pass a local metadata check; runtime CI
is being rerun.

- [Core PR #5](https://github.com/OpenAEC-Foundation/open-bim-drawing/pull/5).
- [OCS migration PR #4146](https://github.com/HakanSeven12/OpenCADStudio/pull/4146).
- [Build-boundary follow-up #4147](https://github.com/HakanSeven12/OpenCADStudio/issues/4147),
  filed after the migration PR as requested.

## Completed checks

The final core workspace suite passed 93 tests, with one explicitly external
model test ignored. Strict workspace/all-target Clippy passed. Subsequent core
changes are documentation only; the OCS dependency pins the tested Rust source.

The unchanged-source exporter captured ten original OCS cases: units,
placements, ordinary/moved/opening/coincident walls, missing/duplicate GlobalIds
and a UTF-8 BOM. The final candidate passes exact endpoint-bit, layer, line
handle and complete source-XDATA comparisons for all ten. The original exporter
was not the shared implementation; its temporary source modules were removed.
See [source hashes and receipts](legacy-export.json).

The focused OCS suite (`cargo test -p ocs_io --locked ifc_ -- --test-threads=1`)
passed 17 tests. Seven review regressions were observed failing before the
fixes: warnings dropped on successful reads, hidden/source-wide duplicate IDs,
conflicting/future profile dispatch and permissive nested-IFC CAD fallback.
All now pass. Intermediate attempts also exposed a custom-hasher initializer
compile error and an insufficiently explicit profile diagnostic; both were fixed
before the final passing run.

The external SampleHouse CAD test was then explicitly run using the local
user-supplied path. It passed: 2664 CAD lines, the CSG warning and source wall
STEP #2327 retained. No user model was copied into either repository. This
qualifies CAD generation with returned fallback geometry, not repaired CSG.

[CI Web build check](https://github.com/HakanSeven12/OpenCADStudio/actions/runs/47145675581)
passed for PR merge commit `65fa3923e929b4bb77d65daf312724f7203861f4`
(candidate merged with observed upstream `85a65f8cc2cb03f6820ae7745ddb79ead166a488`).
It ran `cargo check --locked --target wasm32-unknown-unknown -p OpenCADStudio
-p ocs_web_worker` using Rust 1.100.1 on Ubuntu. The actual Cargo step finished
successfully in 1m33s. This is dev-profile type checking, not a released bundle
or a browser test. Its app qualification is reused instead of duplicating that
check locally. The [new dev-profile WASM CI run](https://github.com/HakanSeven12/OpenCADStudio/actions/runs/47304514737)
also passed for corrected candidate d5bd6d4 and merge commit
`3fc11ede31cc5cd0e2585f9f4637d45eb749b012`.
The [latest WASM run](https://github.com/HakanSeven12/OpenCADStudio/actions/runs/47312596172)
passed again on candidate 0e7faabcd, including both test-only corrections.

The original release-profile worker was separately checked on 4 December:
`cargo check --release --locked --target wasm32-unknown-unknown -p ocs_web_worker`.
It passed in 3m12s with exit 0 and confirmed Job drain. See the
[actual receipt](release-worker.json). This is release-profile type checking,
not a published bundle or browser test.

## Native runtime results and upstream limitations

The current [full native CI run](https://github.com/HakanSeven12/OpenCADStudio/actions/runs/47312595970)
targets candidate 0e7faabcd. Results must come from this corrected source;
earlier failed or interrupted runs do not establish native runtime qualification.

The Linux root library tests have now executed: **4162 passed, 1 failed,
16 ignored**. All eight IFC-XREF probes passed, covering legacy and shared
reloads, moved walls, openings, source snapshot reuse, browser reloads,
dimension associations, and legacy DWG/DXF save/reopen. The single failure is
the unchanged offscreen GPU test
`dual_backend_rich_scene_fidelity_isolation_and_grounding::case_2`:
the GLSL backend rejects a depth-texture `textureLoad` in `wire.pipeline`.
Neither its test source nor `src/shaders/wire.wgsl` differs from the original
baseline in this PR. This is a failure of the full gate, not a clean workspace
pass. See [the Linux job](https://github.com/HakanSeven12/OpenCADStudio/actions/runs/47312595970/job/144971534300).
Cargo stopped before executing the UI crate tests. The focused local command
`cargo test --locked -p ocs_ui --lib ifc_ -- --test-threads=1` subsequently
passed both tests: warning visibility/Create readiness and loaded controls
fitting the loading-window height. Compilation took 5m07s and test execution
0.21s; exit 0 and authoritative Job drain were confirmed. See the
[runtime receipt](ui-runtime.json). No full local application gate was repeated.

The [Windows job](https://github.com/HakanSeven12/OpenCADStudio/actions/runs/47312595970/job/144971533817)
passed its root suite: **4162 passed, 0 failed, 16 ignored**, including all
eight IFC-XREF probes. Root integration tests also ran before Cargo stopped in
`ocs_base` on `every_catalog_covers_and_formats_the_source_catalog`: 117 duplicate
keys in the Taiwanese catalog. The real CI merge is 5f0d941f, with upstream
parent 539a3319e and candidate parent 0e7faabcd. Reading that exact upstream
catalog found 11620 entries / 11503 unique keys (117 duplicates); the merge has
11621 / 11504 (the same 117 duplicates plus this PR's unique warning attribute).
The earlier recorded base 85a65f8cc is not the actual CI merge's upstream parent.
Thus the catalog defect is present on the tested upstream, not introduced by
the IFC migration. The full Windows workspace gate remains failed.

Before publishing the simulator-scope correction, the local command
`cargo check --locked -p OpenCADStudio -p ocs_ui --lib --tests` passed in 15m52s,
with exit 0 and confirmed Job drain. It checks the native test code without
generating/linking the full test programs. The existing private-interface and
unused-import warnings remain outside this change. See the
[actual metadata-check receipt](native-test-typecheck.json). This is a compile
qualification, not a claim that the tests executed.

The earlier local native and worker sessions were interrupted without final
receipts. Their registrations were recovered by the coordinator; no historical
test pass or drain was inferred. The fresh release-worker check above supplies
its real result. Full Windows/Linux PR CI on the corrected candidate supplies
native functional qualification, avoiding a duplicate local full-app build.

The OCS lint job is informational: its green job/step conclusions do not prove
that the underlying commands passed. Log inspection shows repository-wide
formatting differences and a Clippy failure at
`crates/ocs_geom/src/geom2d/intersect.rs:667` (`approx_constant`, the existing
`3.14` test value). The line is unchanged from the original e766db75 baseline.
All 11 Rust files touched by this migration separately pass the local format
check. The strict Clippy pass above concerns the shared core workspace.
Repository scripts, architecture and security-audit jobs completed successfully;
they do not replace the open native tests.

The relevant IFC component, host XREF, UI and WASM gates are qualified; the OCS
PR can be reviewed with the unrelated workspace failures disclosed. The shared core
was integrated independently through merge commit 8d8dea3: its Rust source, manifests and lockfile have
not changed since the successful workspace tests and strict Clippy at ebd7900.
The accepted static
viewer still serves the earlier prototype; it is not represented as browser
qualification of this final default migration.

## Boundaries and retained state

The data route is IFC → PreparedIfc → ProjectedView → OCS CAD source document
in memory → host XREF/INSERT. The shared crates return geometry and provenance;
OCS creates CAD LINE entities, layers, XDATA and reference handles. There is no
intermediate `.ifccad` file. The host retains the original IFC locator and
versioned view parameters. The existing attachment route targets DWG/DXF hosts;
its restriction on attaching into an active IFCCAD session is unchanged.

Nested IFC references remain unsupported and fail explicitly. Invalid duplicate
IDs may become unresolved rather than attach dimensions to another object.
Opening/splitting geometry still has the original association limits; no general
continuity matcher is implemented. The development prototype's ambiguous v1 tag
may require reattachment. The shared core's legacy profile deliberately retains
old arithmetic, while the adapter still retains its old f32 slab-range guard.

The one independent whole-change review's important findings were addressed in
one ongoing fix pass with regressions. Silhouettes, topology policy, curves,
fills, IFCX, selective tessellation and a general continuity matcher remain
separate work. Snapshot-local fallback identity is not promised across revisions
or targets. See the [retention audit](retention.md) for active branches, source
pins, the served prototype and the caches retained for integration/review.
