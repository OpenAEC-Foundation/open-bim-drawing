# Direct silhouette probe implementation plan

> **For agentic workers:** Use superpowers:executing-plans inline. The user explicitly requested both this short plan and its execution; do not request another plan approval.

**Goal:** Compare direct object-scoped silhouette candidates with the qualified IFClite reference.
**Architecture:** Test-only child of the core packet harness, consuming the same frozen scenes; original cut/visibility functions stay unchanged.
**Tech stack:** Rust, existing serde_json test dependency, stdlib Python integrity checks and SVG.
**Spec:** [Bounded design](../specs/2026-12-04-direct-silhouette-probe.md).

## Global constraints

- No production behavior/public contract/dependency/profile/legacy/consumer change.
- Reuse existing worktree/cache on `direct-silhouette-probe`; preserve outputs/.
- Compile only through shared runner, wait3600, compiler1, conservative4GiB.
- Fixed24-case archived reference; 4096 unique triangles, 12288 adjacency edges,
  4096 emitted candidates per case. Refusal and missing work are not empty success.
- Geometry tolerance0.1mm, crease20degrees, grazing1e-10; use current raster options.

## Review focus

- Coincident different objects/sources must never form one adjacency graph.
- Duplicate deliveries, reordered faces and reversed whole-shell winding retain support/depth.
- Grazing, inconsistent winding, >2-face edges and snapped degeneracy cannot become qualified empty drawings.
- Interior features, section lines and projected footprints have different intended coverage.
- Missing/stale cases, omitted contributors and raster depth leaks must remain visible in the evidence.

## Task 1: Direct candidates and regression gates

Files: child `crates/bim-drawing/src/engine/contour_visibility_probe/silhouette_probe.rs`, registered only in its test parent.
Interface: `derive(&ProjectionRequest) -> Result<Vec<Candidate>, String>`; Candidate keeps original/clipped3D endpoints, incident triangle records and all declaring batches.

- [ ] Write failing tests for cylinder side silhouettes without flat diagonals;
  object-scoped coincidence; duplicate/placement attribution; winding/order;
  non-manifold/inconsistent topology and budgets. Observe RED using a stub.
- [ ] Implement scoped adjacency and source-supported boundary/crease/silhouette
  selection, clip edges, enforce limits/refusal; require actual source membership.
- [ ] Run focused core tests through runner; commit the independently testable unit.

## Task 2: Same-scene comparison and evidence

Files: child `comparison.rs` for24-case execution/oracles/SVG, small integrity tool/tests and `docs/verification/direct-silhouette/`.
Interface: fresh ignored core test writes bounded result+selected figures; verifier freezes/accepts current source, exact input bytes/roster and drained receipt.

- [ ] Add independent expected geometry and source/visibility controls, including
  actual cuts for box/roof, holes, real gaps, crossing depths and subpixel limits.
  Observe failing assertions before implementing the measurement guards.
- [ ] Execute fresh frozen comparison through runner; compare baseline feature
  edges, direct candidates+actual visibility, and archived IFClite reference.
  Keep roles/scopes and raw versus visible coverage separate; retain negative outcomes.
- [ ] Inspect selected SVGs; report accuracy, attribution, work counts and
  indicative full-route timings without claiming speedup or general adoption.

## Task 3: Qualification, review and integration

- [ ] Run workspace tests and strict all-target Clippy in separate runner turns;
  format/diff/integrity checks. One fresh whole-branch review, one RED→GREEN fix
  pass if needed; regenerate frozen evidence after any source change.
- [ ] Publish report/findings in relevant existing issues. Merge root main/push,
  audit pins/worktrees, remove own obsolete branch/scratch; preserve unique sources.

Self-review: Task1 produces candidates/support records used by Task2; Task2
produces evidence consumed by Task3. All five review risks have named gates.
