# IFClite contour evaluation and kernel boundary

Status: bounded experiment executed after separate user authorization on
4 December 2026; [qualification and decision](../../verification/ifclite-contour/qualification.md).
The production projection contract remains unchanged. Tracking: issues #10, #11 and #12; existing
issues #1–#3 and #7–#9 contain the comparison findings.

## Decision and alternatives

Evaluate the public `ifc_lite_geometry::projection_outline::mesh_outline_2d`
already available in pinned IFClite 30.0.0, inside test-only code in
`bim-drawing-ifc`. Compare its footprint output with independent expected
geometry and the current SharedV2 output. The experiment may conclude that it
is useful for only a subset of geometry.

Three approaches were considered:

1. Replace the production edge generator immediately: rejected for now. Rings
   have no per-point depth/support, no multi-source table, and cannot represent
   every desired interior crease. The equivalence has not been qualified.
2. Add a test-only comparison harness in the existing IFC crate: recommended.
   It already depends on the helper, can inspect private prepared meshes in unit
   tests, and requires no public raw-mesh accessor or OCS build.
3. Embed IfcSheet or call drawing-2d as the OCS generator: possible as a separate
   application/export workflow, but the TypeScript/app integration would still
   need native execution, CAD conversion, source identity and XREF association
   handling. It does not replace the consumer contract. Do not build that bridge
   in this experiment.

This document records the design; subsequent explicit user authorization led
to the test harness and report linked above.

## Evidence and executable target

- Our Rust/main baseline: `8d8dea377dda3acf1618acf6146499e5b8de4477`.
- Inspected IfcSheet fork: `005617e2c6a82d5dc97421873c850867af18600b`.
- Its `packages/drawing-2d` package declares version 4.1.0; its Rust workspace
  declares 20.3.0. Do not use either number as a capability comparison to our
  pinned 30.0.0 dependency. Source filtering/tolerance details differ.
- Exact callable API in our dependency:

```rust
mesh_outline_2d(
    positions: &[f32], indices: &[u32],
    axis: ProjectionAxis, flipped: bool,
) -> Result<MeshOutline, NoOutline>
```

`MeshOutline` contains `contours: Vec<Vec<[f32; 2]>>` plus `axis_min/max`.
Rings omit a repeated closing vertex. The API flattens outer/hole rings; it is
not our proposed typed cut-region contract. `NoOutline` distinguishes `Empty`
and `OverBudget`. The overlay cap is 50,000 accepted projected triangles.

The current dependency skips some malformed triangles and filters degenerate
or very thin projected triangles. Validate inputs before calling it and record
precision/feature-loss effects; a successful helper call is not proof of our
strict input contract.

## Kernel responsibilities

The format-independent core continues to own cutting, candidate selection,
visibility, geometric consolidation, source attribution and diagnostics. IFC
parsing and format-specific feature extraction stay in `bim-drawing-ifc`.
An eventual optional contour backend must use the common view/frame and
visibility semantics. CAD entities, layers, persistent handles and dimensions
remain consumer responsibilities.

An area-union footprint, a cut region and a source surface are different
objects. A footprint is not a proof of volume occupancy, watertightness or a
material interface. Footprint union within one object is not permission to
join independent architectural objects.

## Input and output contracts

The experiment changes **no production API**, enum variant, generator profile,
serialization contract, manifest, lockfile or default. In particular:

- Keep `ProjectionScene` as a borrowed evaluated-mesh interface. It already
  supplies geometry, placements, object/source identity and participation.
- Do not add mandatory IFC records, extrusion profiles, BReps or raw-loader
  accessors to the core interface for this test.
- Preserve SharedV2 and OcsLegacyV1 behavior and all old XREF qualifications.
- Return experiment-specific footprint records. Do not pretend these are a
  complete `ProjectedView`, or label a union contour as `CreaseEdge` or
  `LegacyFeatureEdge` merely to fit an existing enum.
- Do not use `axis_min` as every contour point's depth. It describes an extent,
  not the surface that produced a particular boundary point.

If adopted later, decide separately:

1. A truthful contour derivation kind/capability and depth/support mapping into
   the common visibility pipeline. Output consumers must handle any new kind
   explicitly; record the semantics/output-contract compatibility decision.
2. Optional format-neutral source profiles/features only if they demonstrably
   improve a qualified route. Their identity/placement/coverage must be clear.
3. Optional attributed cut regions with holes, material boundaries and explicit
   incomplete/ambiguous status (#11). Do not require region work for line-only
   callers; do not infer material identity from colour alone.
4. Optional support evidence and comparison/anchor resolution under #7. The
   current kernel still rejects `EvidenceMode::Derivations`; declaring types
   does not mean evidence or continuity matching is implemented.

## Coordinate, attribution and clipping rules

For already evaluated Z-up metre positions, `ProjectionAxis::Z, flipped=false`
returns XY, matching the downward view's 2D orientation. Test this with an
asymmetric L shape. Do not apply a Y-up conversion just because the helper's
documentation describes the viewer convention.

Apply placement, units and rebasing once before the helper; use the identical
evaluated positions for the core baseline. Keep f64 external origins outside
the f32 helper input and report conversion loss. Rebase before conversion for
large-coordinate tests. Source/object identity stays independent of ring order.

Assemble compatible batches of the same occurrence and homogeneous attribution
before outlining; repeated delivery of the same triangle occurrence must not
change the result. Never weld independent objects. Mixed unknown part/material
or presentation cases are Unsupported in the first slice, not silently merged.

Test whole-object projection separately from depth-window clipping. A projected
union of clipped shell triangles can lose its area when the top/bottom caps lie
outside the interval (tall box through both slab boundaries). Do not cap an open
surface silently or call missing area proof that the solid has no footprint.
The first slice records this limitation; robust region/cap reconstruction is
follow-up work. Coplanar/contact cases must have independent expectations.

## Qualification and deliverables

First compare raw footprints, not fully visible drawings. Expectations are
analytic polygonal geometry where possible. Current feature-edge output is a
baseline, not a universal oracle: a footprint legitimately omits interior
creases. Record those differences separately from missing exterior coverage.

Fixtures: asymmetric box/L, 24-sided cylinder, ring with a hole, reversed
winding, planar retessellation, batch reordering/splitting, coincident distinct
objects, a real narrow gap/feature, translated/rebased coordinates, and a tall
box spanning both depth boundaries. Exercise invalid input and OverBudget.
Reuse small IFC cases for placements/units/openings without copying user files.

Report normalized exterior coverage, symmetric boundary distance, topology
counts/area under declared fill rules, provenance scope, skipped/unsupported
work, converted precision and small SVG comparisons. An empty footprint can be
a valid edge-on surface result; it is never evidence that an IFC object was
deleted. Initial timing is indicative. Do not claim a speedup without a separate
qualified benchmark of comparable work.

The final report must say adopt/limit/reject, enumerate supported cases, and
identify the remaining depth/visibility/contract work. No OCS rebuild or
production switch follows automatically from a successful footprint test.

## References

- [Contour evaluation #10](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/10)
- [Cut regions #11](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/11)
- [Visibility qualification #12](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/12)
- [IfcSheet Rust helper](https://github.com/BIMvoice/ifc-sheet/blob/005617e2c6a82d5dc97421873c850867af18600b/rust/geometry/src/projection_outline.rs)
- [IfcSheet generator](https://github.com/BIMvoice/ifc-sheet/blob/005617e2c6a82d5dc97421873c850867af18600b/packages/drawing-2d/src/drawing-generator.ts)
- [Object-bound anchors](https://github.com/BIMvoice/ifc-sheet/blob/005617e2c6a82d5dc97421873c850867af18600b/apps/viewer/src/drafting/dimension-anchor.ts)

Use the existing dependency rather than copying MPL source into an LGPL-only
file. Any later copied/ported code needs retained notices and an explicit
licensing route. No external code is copied by this design or its plan.
