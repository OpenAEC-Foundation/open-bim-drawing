# Bounded visibility correction, followed by direct silhouettes

Status: **implementation authorized, 10 December 2026**. The user approved
execution of #12 followed by #2, with no unnecessary frozen V3 algorithm.
This document describes intended behavior, not completed implementation. The order is #12, then #2, then one consumer
integration after core qualification.

## Purpose and evidence

Improve the downward line projection in two connected steps:

1. Stop the demonstrated rear-edge leaks and incorrect depth comparisons at
   raster boundaries (#12).
2. Generate view-dependent silhouette edges from the evaluated mesh (#2), using
   the improved visibility check.

Inspected core baseline: `52e9bb38918949578c8789d584db55cf17c32e57`.
The [direct silhouette report](../../verification/direct-silhouette/report.md)
records rear contributions up to 2 m behind the front surface and a horizontal
24-sided cylinder whose projected perimeter coverage improves from 40% to 100%
in the test-only prototype. Those are historical probe results, not results of
this proposal. The existing V3 object-scoped production route is the starting
point; the probe is a reference, not production code to copy wholesale.

## Scope

Keep the borrowed `ProjectionScene`, evaluated triangles, downward orthographic
view, current cut stage, depth band, object/occurrence scopes, adjacency groups,
and source attribution. Both F32 and F64 scene positions remain supported.

This slice does not implement analytic curves, arbitrary sections, section
regions/caps, hatching, architectural joins, overlap priorities, topology repair,
selective tessellation, precision repair, or general feature correspondence.
It does not use IFClite's area-contour union as a replacement for line projection.
Issues #3, #9, #11, #14, #15 and #19 retain their separate scopes.

## A. Visibility: query the surface at the actual line point

Today `engine/visibility.rs` stores triangle depth at raster-cell centres, then
compares a line sample against the value in its cell. A triangle may cover the
line sample without covering that cell centre; a sloped triangle can also have
a different depth at those two locations.

Use the grid only to find potentially relevant triangles:

```text
candidate line, including depth at both ends
    -> sample a point on that line
    -> grid finds nearby occluding triangles
    -> test which triangles actually cover this UV point
    -> interpolate their depths at this same point
    -> compare with the line point's depth
    -> retain visible intervals, with the original contributors
```

The chosen implementation is a compact tiled triangle index, followed by
point-in-triangle and barycentric depth queries. This addresses the demonstrated
coverage and depth defect without expanding the occluding geometry. Expanding
raster coverage alone would still compare depths at different positions. A
complete analytic hidden-line engine would address a larger problem than this
slice and needs separate performance/robustness qualification.

### Geometry and numerical rules

- Transform and clip each occluding triangle to `[0, view.depth_metres]`, using
  the same view coordinates as candidates. Triangulate the clipped polygon only
  for lookup; create no section caps or new drawing candidates.
- Index conservative closed UV bounding boxes. At a tile boundary the index
  must include every triangle that could cover the query, including the outer
  maximum boundary. The exact geometric predicate rejects bounding-box false hits.
- Query the nearest covering surface at the actual UV point. A zero projected
  area triangle does not cover an area. Use translated/scaled F64 arithmetic and
  a numerical roundoff guard, not a configurable physical-width dilation.
  An uncertain nonzero-area predicate must report a numerical failure rather
  than silently treating that surface as absent. The implementer may choose the
  predicate/error-bound technique; tests pin boundary, gap and winding behavior.
- Keep `absolute_bias_metres + pixel_bias * pixel_metres` as the depth bias for
  this slice. A line point is visible when no surface covers it, or when its
  depth is no greater than nearest depth plus this bias. Changing the bias is
  a separate policy change.
- Do not ignore all triangles belonging to the candidate's object. The near
  side of a curved object must still hide its far side. Equal-depth support is
  handled by the same-point comparison and bias, without an owner exemption.
- Interpolate candidate UV **and depth** from its original endpoints throughout
  sampling/refinement. Visibility fragments retain the full contributor list.

### Sampling and bounded refinement

Keep the existing resolution calculation and 1.5 sample intervals per pixel.
After a sampled visibility change, bisect that bracket for at most 8 iterations,
stopping earlier at a UV bracket length of `pixel_metres / 256`. Emit the boundary
from the visible side of the bracket. Deduplicate coincident boundaries and apply
the existing minimum segment tolerance.

This refines **detected** transitions. It does not discover a narrow hidden
interval between two visible samples, nor guarantee all crossings inside one
bracket. The 0.1 mm shadow control remains a documented sampling limitation.
No universal subpixel visibility or analytic-accuracy claim is part of #12 here.

### Bounded cost

Use 16-by-16-pixel tiles and a compact offsets/triangle-ID index, rather than a
heap allocation per pixel. Retain the existing 16,777,216 conceptual-grid-cell
and per-line sample-step guards. Add these private request-wide ceilings:

| Resource | Ceiling |
| --- | ---: |
| Clipped occluder triangles | 1,048,576 |
| Triangle-to-tile references | 16,777,216 |
| Base plus refinement point queries | 16,777,216 |
| Point/triangle tests | 67,108,864 |
| Emitted contributor references | 16,777,216 |

All sizes/counters use checked arithmetic and fallible bulk allocations.
Exhaustion returns `projection.resource_limit` with no replacement view; numerical
uncertainty returns `visibility.numerical_failure`. Never return empty/complete
output because a budget was exhausted. These are initial engineering ceilings,
not performance promises; selected real IFC inputs must fit before rollout.
Tests inject smaller private limits to exercise failure without large allocations.

## B. Silhouettes: add a reason to include an original mesh edge

Build adjacency per `(object occurrence, adjacency group)` as V3 does. Preserve
the existing repeated-triangle delivery deduplication and all declaring batches.
Material or presentation boundaries do not invent a topology partition.

For each reliable edge:

1. One incident triangle: keep the existing boundary candidate.
2. Two incident triangles forming a crease: keep the existing crease candidate,
   using the requested crease angle (20 degrees in the reference fixtures).
3. Otherwise, include the edge when its incident face normals change facing
   relative to the view: the new silhouette candidate.

Use normalized normals in view coordinates. With `facing = normal[2]`, values
above `1e-10`, below `-1e-10`, and between them are positive, negative, and grazing.
Opposite signs or a nonzero/grazing pair produce a silhouette; grazing/grazing
does not. This threshold only stabilizes the sign near tangency; it is separate
from the crease angle. Whole-shell reversal must not change selected geometry.

If an edge is both a crease and a silhouette, retain its existing crease kind;
the new kind is needed for additional silhouette candidates. Classification
records the selection reason, not every geometric property. There is one
candidate per scoped edge, retaining every applicable source contributor.

Use the original 3D edge and its two endpoint depths. Clip the candidate to the
depth band, then use step A's visibility. Do not lift an area-union contour back
onto the mesh or generate new lines along the far-depth clipping plane.

### Ambiguous topology remains explicit

More than two incident faces, inconsistent local winding, snapped noncoincident
edges, and degenerate incident geometry do not justify a silhouette decision.
Use the current snap keys for lookup, but require paired endpoints to agree
within `1e-10 m` before claiming shared support; a snap-cell collision alone
does not weld distinct edges. This is the probe's conservative support guard,
not a new model-repair tolerance.

For an affected edge, omit the unproved silhouette and retain only the boundary
or crease candidates justified by the existing V3 fallback. Emit an object-scoped
`derivation.silhouette_incomplete` warning, mark that object's projection
`WorkStatus::Incomplete`, and mark the view `Completion::Partial`. Do not mark
unaffected objects incomplete or erase valid cut results. No general repair or
alternative three-face selection policy from #3 is introduced.

A partial result can be inspected or used for a separately created drawing with
a warning. It cannot automatically replace an accepted XREF baseline. If this
rule makes representative IFC inputs unsuitable for the intended OCS adoption,
stop that adoption and prioritize #3; do not silently relax the completeness
claim or fall back to another generation method.

## Contracts and versions

Add an explicit `ProjectionProfile::Current` entry point for the qualified
current downward route. It selects object-scoped adjacency, A and B. Existing
V1/V2 routes and the `SharedV2` API default remain unchanged. Replace the
production V3 route with Current; do not retain a separate frozen V3 generator.
`Current` is an algorithm selector, not a persisted claim that its implementation
will remain frozen. Results record the actual generation semantics.

Develop A privately/test-only first; expose A+B together as
`bim-drawing:downward-plan/4`. Do not publish an intermediate visibility-only
generation. This is one new generation, not two algorithm migrations.
Persisted V3 snapshots remain readable and comparable without regenerating the
old algorithm. Remove the ObjectScopedV3 production selector when Current is
exposed; baseline fixtures can retain historical outputs, not a second shipping
implementation. Existing frozen V1/V2 support retains its separate purpose.

The public input replaces ObjectScopedV3 with Current. `ProjectionScene`,
`ProjectionOptions`, `PreparedIfc` and `PreparedPlan` require no new buffers,
ownership model, preparation pass or mandatory support archive. Document how the
existing `DepthRasterOptions` fields control sampling/bias in the current route.

The proposed output additions are:

```rust
// Additional variants on the existing enums:
// DerivationKind::SilhouetteEdge
// VisibilityEvaluation::TriangleGrid(TriangleGridRecord)

pub struct TriangleGridRecord {
    pub origin_uv_metres: [f64; 2],
    pub tile_dimensions: [usize; 2],
    pub tile_metres: f64,
    pub sample_pixel_metres: f64,
    pub depth_bias_metres: f64,
    pub edge_samples_per_pixel: f64,
    pub transition_bisections: u8,
    pub clipped_triangles: usize,
    pub triangle_tile_references: usize,
    pub point_queries: usize,
    pub triangle_tests: usize,
}
```

This record describes the algorithm actually used; it is not a depth raster or
a retained triangle archive. `NotNeeded` still applies to an empty candidate set.
`DrawingSegment` stays unchanged; derivation retention remains unsupported.

Use output contract **2** for `Current`, even for empty output; old profiles keep
contract **1**. Extend comparison snapshots to contract **2** for this output;
support the exact combinations `(snapshot 1, output 1)` and `(snapshot 2, output 2)`.
Reject unknown versions and a silhouette kind in a version-1 snapshot. API/package
versioning is separate from all these numbers.

Do not weaken the existing comparison policy or add wildcard generation pairs.
Qualify `(3,4)` and `(4,4)` for unchanged/feature comparisons; additionally qualify
`(2,4)` only for the existing validated legacy-V2 bootstrap path used by OCS.
Keep contributor kind/role/source matching strict. Newly visible, split,
reclassified or ambiguous lines receive fresh consumer identities; no nearest-line
guess, retired-handle revival or automatic source-deletion inference.

## Tests and acceptance

Use independent interval coverage, source attribution and depth expectations,
not line counts or existing CAD handles as the geometric oracle.

| Group | Required controls |
| --- | --- |
| #12 demonstrated defect | Rear perimeter at outer raster bounds is hidden; sloped covering surface is queried at the line's UV point; front depth wins in crossing ramps |
| Valid geometry | Surface-supported edges stay visible; same-object front hides rear; ring hole and a real 1 mm gap stay open; no invented clipped-shell caps |
| Precision/index | Exact tile/triangle endpoints, negative coordinates, translated scene, F32/F64, triangle reorder and whole-shell reversal; occluder-only batches; out-of-band faces; zero projected area |
| Sampling | 0.5 m occluder detected; detected transition bracket at most pixel/256; 0.1 mm shadow reported as a sampling limitation, not universal success |
| #2 geometry | Horizontal 24-sided cylinder has full independent perimeter coverage; roof ridge remains; planar diagonals stay absent; ring hole remains |
| Scope/support | Coincident objects in different sources; repeated batch delivery; adjacency groups; all incident declarations retained; ambiguous topology produces scoped partial status |
| Cost/failure | Every resource guard, counter overflow and allocation failure yields no replacement; malformed metadata and unsupported versions are rejected |
| Compatibility | Frozen V1/V2 outputs remain unchanged; stored V3 snapshots remain readable; 3->4 and 4->4 proven lines retain bindings; new/split/reclassified lines do not; partial output never replaces an accepted XREF |

Retain the probe's 0.1 mm source/plan geometry tolerance for its authored fixtures.
Visibility boundaries use fixed oracle bands of `3*pixel + max_sampling_step`,
with bias explicitly represented in the depth oracle; never add a fresh allowance
per emitted fragment. For the affine-depth fixtures, every sample outside those
bands must have depth surplus no greater than configured bias plus `1e-9 m`
numerical allowance. Test the final production route, including consolidation.

Produce a small SVG/DXF comparison of the cylinder, ring, roof ridge, broad
occluder and crossing ramps, plus selected wall/slab/opening examples from #8.
Record index size/query counts and ordinary coordinated runtime on those same
necessary tests; a timing observation is not a speedup or an exclusive benchmark.

## Consumer boundary and delivery

Core owns the new candidates, visibility, metadata and bounded comparison.
`bim-drawing-ifc` keeps its existing admission/preparation/selection role.
OCS continues to own CAD strokes, source handles, dimension associations,
storage, warnings, undo and repair UI. No IFCCAD intermediary is required.

After core visual acceptance, integrate A+B in one OCS change pinned to an
immutable tested commit reachable from core main. Extend OCS's saved snapshot
packet writer to schema **4**, retaining readers for **1/2/3**; store the new
`silhouette` kind and snapshot/output contract 2. Known schemas keep strict
validation. Old V3 tracked references are current-method references: regenerate
with the current method and compare against their saved V3 result, without
another legacy-method-choice prompt. Preserve the existing V1/V2 choice workflow.

On a complete usable result, reuse proven associations and leave uncertain
dimension anchors unresolved for ANNOMONITOR/DIMREASSOCIATE. Existing preparation
warning/fresh-regeneration policy remains distinct from this new topology-partial
status. On failure or topology-partial output, retain the accepted XREF and its
dimensions and report why it was not replaced. No new interactive repair editor.

Focused core/adapter tests and independent previews come first. Then choose a
matching CI artifact or warm local application build for one OCS acceptance
milestone, based on the actual workflow and affected platform. Validate the real
IFC2PLAN and XREF flows, dimension retention/repair, DWG/DXF reopen and undo. Do
not rebuild the application for every core iteration. Suite stays deferred until
its modular build baseline is available.

The bounded #12 delivery does not close its remaining narrow-occluder,
cut-face-suppression or broader visibility questions. Update issue scope and
verification evidence at implementation, not as a claim that this proposal ran.
