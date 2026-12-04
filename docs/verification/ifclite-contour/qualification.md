# Contour experiment qualification — 4 December 2026

Test-only implementation: `b173632317eb9e022d9bbf3be37b4f808ef74011`.
Production baseline: `20b50f52baa26867e22832ba68f050a420128ed8`.
Pinned dependency: `ifc-lite-geometry` 30.0.0, used through its public API;
no external source was copied and no dependency was added to the project.

[Executed measurements and decision](report.md) cover 25 bounded probes,
including six prepared object cases from three committed IFC files. All ten
selected SVGs were rendered locally with resvg_py 0.5.0 and visually inspected.
The 1 mm clearance is subpixel at the overview scale; topology and measured
boundary coverage, rather than the picture alone, establish its preservation.

## Executed gates

Every Cargo compilation ran through the shared Windows runner, compiler jobs 1,
explicit 4 GiB estimate, admission wait 3600 seconds, original target/profile.
Receipts include authoritative Job drain, not just shell completion:

- `cargo test --workspace --locked`: **118 passed, 2 explicitly ignored**;
  [receipt](workspace-tests.json). The ignored tests are optional external
  SampleHouse admission and explicit report generation. The latter was run
  separately; the external user model was not loaded or copied by this task.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed;
  [receipt](clippy.json).
- Explicit `contour_evaluation::report::emit_report`: **1 passed**;
  [receipt](report-run.json). Set `BIM_DRAWING_CONTOUR_REPORT_DIR` to a new
  directory and run `cargo test --locked -p bim-drawing-ifc --lib
  contour_evaluation::report::emit_report -- --ignored --exact --test-threads=1`
  through the runner. Existing output is deliberately not overwritten.
- `cargo fmt --all -- --check` and `git diff --check`: passed.

[Source byte hashes](source-hashes.json) identify the compiled test modules.
The stored consumer-export parity tests passed; this task did not build or
qualify a new OCS/Suite application or browser runtime.

## Independent review and corrected regressions

A fresh read-only reviewer examined the whole implementation. Four substantive
findings were reproduced with failing tests and fixed in one pass, followed by
the complete green workspace and strict Clippy gates:

1. Preserve the exact coordinate-system ID and production `ifc.globalid`
   object scheme, independently of the f64 frame origin.
2. Use cancellation-resistant quadratic roots in the whole-span distance
   metric. The asymmetric vertical-support gap has maximum distance 1.5 m;
   the original metric incorrectly reported 1.233333 m.
3. Give SharedV2 the original mesh index buffer and batch ranges, including
   repeated delivery. Only the contour adapter reassembles/deduplicates ranges.
4. Report refused/invalid probe geometry as **not measured**, separately from
   a genuinely computed empty projected area.

An earlier precision test also exposed cancellation in the test's area metric;
ring-local shoelace coordinates fixed it. This correction was reproduced
RED→GREEN independently of the measured IFC preparation loss.

Two minor review follow-ups remain: the report's concrete observed conclusions
are fixed text and must be checked against measurements on a later rerun; and
the SVG unit test checks axis/flip labels rather than transformed line
coordinates. The six IFC cases are measured against independent geometry in
the report, but the default test skips strict geometry assertions for both
large-extent placement cases. Strengthening the precise case's default check
and generating conclusions from measurements are useful follow-ups. All selected
figures and the current measured statements were inspected for this snapshot.

## Decisions and limits

- Additional synthetic qualification tests were written while the first RED
  awaited admission; its gate consequently covered both initial task groups.
  They use the same test-only records and do not expand production scope.
- A separate `baseline.rs` isolates the borrowed scene adapter from geometric
  comparison. No public raw-mesh accessor or CAD dependency was introduced.
- Genuine slender-area loss remains an explicitly measured helper limitation;
  acceptance tolerances were not widened to hide it. No speedup is inferred
  from timings of different work.
- Production fixes for silhouettes, coincident adjacency, IFC precision and
  caps remain in #2, #1, #19 and #11. Visibility, persistent correspondence and
  consumer rollout remain #12, #7 and #17. The current limitations therefore
  remain until separately qualified fixes; raw contours are not adopted here.
- Report artifacts and final gates were regenerated after review corrections;
  earlier prototype output is not the final evidence.

No input/output contract change is needed for this experiment. A later
production contour candidate needs truthful attribution, support/depth mapping
and explicit clipping/region semantics before entering common visibility.
`OcsLegacyV1` is unchanged.

## Retention and cleanup

The existing project-local task worktree is retained because `outputs/` contains
unique user-facing explainers and it is this chat's working directory. Its
existing `target/` is reused for the next scoped kernel qualification; no new
target/profile/compiler cache variant was created. Only selected SVG/report/
receipt evidence is committed, not full compiler output or consumer copies.

The OCS consumer checkout remains needed by open upstream PR #4146 and its
immutable dependency pin; its prototype served output is distinct from this
experiment. The Suite consumer's uncommitted evaluation changes remain unique
material for later work, after the developer's smaller-build release. The root
`docs/projection-input-design` worktree remains checked out with two historical
policy commits whose replacement/integration is not fully verified. Those
sources are preserved. The experiment branch is removed after verified local
integration and push; no experiment remote task branch is needed.

The plan's temporary renderer, PNGs, briefs and ledger are removed after the
selected evidence is retained. Other tasks' scratch and caches are untouched.
