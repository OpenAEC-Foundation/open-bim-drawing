# Object-scoped adjacency implementation plan

> **For agentic workers:** Execute inline as Task 7 of the bounded XREF continuity plan. One fresh review covers both core changes and the combined OCS PR. This follow-up was explicitly authorized on 7 December 2026.

**Goal:** Stop distinct object occurrences from cancelling one another's feature
edges, while preserving frozen SharedV2/OcsLegacyV1 and the new bounded comparison.

**Architecture:** Add explicit `ObjectScopedV3` generation semantics. Its adjacency
graph is per object occurrence, independent of mesh/batch partitioning. An optional
scene API can declare finer adjacency partitions; no partition is inferred from
materials, parts, render buffers or styles. Visibility and consolidation still
operate on the complete scene and retain multi-contributor spans.

**Spec:** [Issue #1](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/1),
the existing input design's boundary rules, and the
[bounded comparison design](../specs/2026-12-07-bounded-xref-continuity-design.md).

## Constraints and review focus

- SharedV2 and OcsLegacyV1 retain existing geometry and validation semantics.
- `project` and `ProjectionProfile::default` stay SharedV2 for existing callers;
  OCS explicitly opts into V3 for newly generated results in the combined PR.
- `SeamGroup` already means future join/seam-suppression intent. Do not repurpose
  it as a shell boundary. It remains explicitly unsupported here.
- Add `AdjacencyGroup(pub usize)` and a default trait method
  `ProjectionScene::adjacency_group(BatchHandle) -> Option<AdjacencyGroup>`.
  The default is None. Labels are scene-local, scoped inside an object, and mean
  a caller-declared adjacency partition, not proven closed shells or stable IDs.
- None joins batches only within the same object. Equal explicit groups join
  ranges of that object; different groups/None stay separate. Equal group labels
  on distinct objects never join. Buffers/part/material/style alone do not split.
- Freeze the existing weld grid, 20-degree crease policy, topology diagnostics,
  cutting, visibility and overlap policy. No silhouettes, repair or joins here.
- Review overlapping objects, split meshes, repeated delivery, optional group
  semantics, and v2/v3 reference changes deliberately.

## Task A: Pin independent geometry and scope expectations

Files: create `crates/bim-drawing/tests/object_scoped_adjacency.rs`; extend the
test scene helper only to supply optional adjacency labels.

- [ ] RED: two coincident rectangles in distinct objects/sources must retain
  all four edges with both source contributors under V3; SharedV2 still yields
  its recorded empty projection for this fixture.
- [ ] RED: split one rectangle's triangles across batches and across mesh buffers;
  V3 keeps four outside edges and no triangulation diagonal. Batch/triangle reorder
  and material/style splits do not manufacture a diagonal.
- [ ] RED: reused mesh in two differently placed object occurrences remains
  independently attributed; exact duplicate delivery of one logical occurrence
  does not add faces. Equal IDs in distinct sources stay separately scoped.
- [ ] RED: explicitly separate the two triangles into different adjacency groups;
  the declared shared boundary is retained. Equal groups remove the internal
  diagonal; equal group labels in different objects do not cancel boundaries.
- [ ] Verify first failure is missing V3/API, then implement the smallest change.

## Task B: Implement opt-in generation and qualify frozen profiles

Files: `crates/bim-drawing/src/{input.rs,lib.rs,validate.rs,engine/mod.rs,engine/edges.rs}`;
`crates/bim-drawing-ifc/src/plan.rs`; comparison/legacy/parity tests.

- [ ] Add profile-aware validation and `validate_request_with_profile` without
  changing the existing validator's default. V1/V2 reject supplied adjacency
  partitions explicitly; V3 accepts them. All still reject SeamGroup requests.
- [ ] Parameterize adjacency scope, preserving the old None scope and sort order
  for SharedV2. Include optional partition in proven triangle-delivery keys and
  graph keys only in V3. Do not copy a second full projection engine.
- [ ] Emit semantics `bim-drawing:downward-plan/3` for V3 and preserve truthful
  BoundaryEdge/CreaseEdge attribution; keep global visibility across all objects.
  Scoped ambiguity diagnostics may target the actual object; ambiguous topology
  selection/repair improvements remain #3.
- [ ] GREEN: run focused V3 geometry/validation tests, existing legacy and consumer
  parity tests, and unchanged/revised full-span attribution cases through the runner.
- [ ] Qualify explicit SharedV2→V3 and V3→V3 bounded comparison pairs using actual
  captured outputs before adding those pairs in OCS. Unchanged strokes may match;
  changed contributor/kind/segmentation cases remain unresolved.
- [ ] Record library API, output contract and generation version independently.
  Run final workspace tests/strict Clippy with the whole combined core change.

## OCS handoff

Task 6 of the parent plan must first qualify the v2 bootstrap and saved snapshots
with the unchanged algorithm. Use V3 explicitly for new IFC2PLAN/XREF generation,
keep saved v1/v2 interpretation, and qualify the same-input v2 bootstrap to V3.
Run the expensive native/WASM/browser consumer gates only on this combined final
state. Submit one OCS PR; the maintainer decides integration.

Execution ordering ruling: while the immutable pinned OCS baseline builds, core
Task A/B may run after the comparer is qualified. No OCS payload using local path
patches may run while its core source is being edited. This overlaps independent
work, not the final transition/adjacency qualification gates.
