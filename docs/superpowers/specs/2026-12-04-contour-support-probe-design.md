# IFClite contour support and depth integration probe

Status: proposed experiment, 4 December 2026. This document and its plan do not
authorize implementation or production adoption. Baseline: main `d6e919d`;
IFClite 30.0.0. Prerequisite evidence: [#10 qualification](../../verification/ifclite-contour/qualification.md).
Related: #2, #8, #11, #12 and #19; persistent correspondence remains #7.

## Decision and alternatives

The requested first route is to call the existing IFClite helper and recover
geometric surface support/depth around its output. Test that route before
requesting upstream changes or writing another contour implementation.

Alternatives considered:

1. Recover support from evaluated triangles after the existing helper: selected
   for this probe. It exercises the real dependency without forking it. The
   cost and ambiguity of recovery are explicit experiment outcomes.
2. Extend IFClite to retain support while performing its overlay: a possible
   next proposal if essential information cannot be recovered, or recovery is
   impractical. Do not copy or modify IFClite in this probe.
3. Implement a new contour backend: premature given the useful #10 results.

Geometrically supported does **not** mean we proved which triangle caused an
opaque overlay edge. The current helper supplies no such causal record. This
probe can establish source-surface membership and a justified depth function,
possibly with multiple valid supports; it cannot manufacture unique causal
provenance, persistent surface IDs or continuity from a triangle ordinal.

## Questions and boundaries

Can every qualified contour interval be lifted to actual source geometry with
bounded position/depth error? Can we retain all supported ownership instead of
choosing a convenient coincident face? Where must support/depth change inside a
2D line? Do those lifted segments behave correctly in the **actual current core
visibility function**? When must the route refuse or expose uncertainty?

Production defaults, `ProjectionScene`, public `ProjectedView`, derivation enum,
`OcsLegacyV1`, CAD materialization and consumer pins remain unchanged. No OCS,
Suite, TypeScript, GPU or browser build. No mesh repair, invented caps,
architectural union or persistent correspondence implementation. No default
new backend, public debug hook or dependency cycle between the two crates.

## Experiment architecture

Extend the existing cfg(test) experiment in `bim-drawing-ifc`, keeping #10's
tests/results intact. Consume the real borrowed `ProjectionScene` contract.
First validate the entire request; selection must not conceal invalid input.

Create a frozen f64 surface catalogue: original evaluated vertices, source and
coordinate-system identities/revisions, snapshot object occurrence, mesh,
triangle ordinal, placement and original homogeneous attribution declarations.
Use `(SourceHandle, ObjectHandle)` as frozen-snapshot occurrence scope, with
the corresponding identities retained. These handles/triangle ordinals are
local references, not cross-revision matching keys. The same GlobalId in two
sources is not a shared occurrence. Keep distinct placements distinct when
deduplicating repeat delivery; preserve all declaring batch references.

Reuse #10's evaluated positions for simple cases, including f64 rebasing before
f32 conversion. IFC cases use private PreparedIfc data; no public mesh getter.
For new multi-source/occluder cases use a private owned test scene implementing
ProjectionScene. It is fixture ownership, not a new universal input model.
First-slice contour groups are homogeneous in part/material/presentation and
participation; incompatible or unknown mixed groups are explicitly Unsupported.

The helper still receives f32 positions on ProjectionAxis::Z, flipped=false.
In view coordinates `u=x-origin.x`, `v=y-origin.y`, `depth=origin.z-z`, positive
away from the viewer. For this new probe the helper input is explicitly
`[u,v,depth]`; its third-axis extent is therefore a view-depth extent, not the
world-Z extent reported by #10. Neither is assigned as a line's point depth.
Retain the f64 geometry and measured helper conversion
error separately. Track parent-triangle and barycentric coordinates for
vertices introduced by test-only depth clipping/fan triangulation.

A GroupScope selects an explicit set of compatible batch declarations within
one OccurrenceScope. Other parts/groups of that same object may still occlude
the selected group, including an occluder-only part. They remain in the full
scene passed to visibility. Mixed declarations inside the selected group are
Unsupported; the mere existence of another separately scoped group is not an
instruction to merge or discard it.

Two declared modes are compared, never silently substituted:

- WholeObject: helper outlines the whole group; recovery only accepts source
  support inside the requested depth band. This need not find new depth-limit
  boundaries, even if every returned interval can be lifted.
- ClippedShell: helper outlines triangles clipped to the two depth planes.
  This may yield no area for a cap-less tall box. Report that limitation;
  successful support recovery cannot certify footprint completeness.

## Recovery of complete intervals

For each ring edge `p(t)=a+t(b-a)`, `0<=t<=1`, recover intersections with the
projected source triangles of that occurrence/group. Do not match endpoints
alone or require one overlay edge to equal one source mesh edge: collinear
overlay simplification can cross multiple triangles, and a clipped boundary
can lie inside an original face.

For a nondegenerate projected triangle, its barycentric weights along p(t) and
its depth are affine in t. Clip their valid parameter intervals against the
triangle and view depth band. Retain the source-triangle support and its depth
function. Split at triangle entry/exit, clip boundaries, attribution changes
and crossings between depth functions. A broad-phase AABB scan is sufficient
for the bounded fixtures; no spatial index is a prerequisite.

Exactly edge-on projected triangles require a separate rank-one calculation:
intersect the 1D projected triangle with p(t), split at projected vertex
positions, and intersect its edges to obtain the near/far depth interval.
The nearest point can be on an edge or a face/depth-plane intersection. Do not
divide by a near-zero projected triangle area. Rank-zero contacts are events,
not drawable positive-length spans. Near-edge-on, ill-conditioned cases that
cannot meet the error certificate remain NumericallyUnresolved.

The nearest depth is the lower envelope of valid support depths **inside this
one group and band**. Nearest-surface selection is a test of geometric lifting,
not permission to choose a material/style or discard other contributor scopes.
Keep the full support alternatives, and the set supporting each nearest span.
Ties retain multiple surfaces. If depth ordering is numerically unresolved,
report it; do not break ties by input order. Other objects remain occluders in
the later scene visibility test. Never ignore an entire owner to avoid hiding
its own contours.

### Precision and completeness

Metre-scale fixture acceptance limits are `epsilon_uv=1e-4 m` and
`epsilon_depth=1e-5 m`. These are maximum errors, not automatic weld radii.
Candidate uncertainty must come from measured f32 conversion/overlay residual
and f64 arithmetic, not from arbitrarily expanding every triangle by 0.1 mm.
Nearby distinct supports inside a search tolerance must not become a guessed
unique match. Nearly equal depths within the numerical uncertainty remain a
set or unresolved order, not an arbitrary winner.

For every accepted affine span retain 3D source-coincident endpoints and
barycentric evidence (or the explicit edge-on construction), their contour-t
interval and maximum reprojection/depth residual. Endpoints in one convex
triangle and affine interpolation certify its entire span. If f32 recovery
requires a small correction, keep both original helper UV and recovered source
UV and report the movement; do not hide it by snapping the measurement. Check
adjacent recovered spans for actual seams/gaps rather than welding them.

Report these independently: helper status; interval support/depth status;
source/group attribution; footprint coverage against analytic geometry;
visibility qualification; and source-preparation fidelity. A perfect mapping
to an already distorted prepared mesh does not repair or even necessarily
detect the original IFC precision loss (#19). Missing contours, filtered area,
Unresolved, Ambiguous and ResourceLimit are never source deletion.

Limit the probe to 4096 source triangles/group, 512 contour edges/case, 8192
recovered support intervals/case, 4096 final split spans/case, 131072 depth-pair
crossing checks and 2097152 triangle/contour pair checks/case. Refuse before
exceeding a limit. Preserve helper Empty/OverBudget separately from these probe
limits. No measured quality score is assigned to refused work.

## Independent fixture expectations

| Fixture | Independent expectation / failure it exposes |
| --- | --- |
| Horizontal 24-sided cylinder | Exterior coverage from #10 plus correct 3D support/depth on the side silhouettes; no constant object-min-depth shortcut. |
| Sloped quad, `z=3-x`, x=0..2, cut z=4 | Along its horizontal contour edge, depth goes from1 to3; one endpoint depth cannot be reused for both. |
| Two coincident XY ramps, z=3-x and z=1+x | For t=x/2, nearest depth is min(1+2t,3-2t). Split at t=0.5; endpoints both have depth1 while the middle has depth2. |
| Same two ramps behind a third object's occluder | Occluder covers x=0.75..1.25, y=-0.1..0.2 at depth1.5; the middle of the y=0 contour is hidden. |
| Upper/lower coincident faces; equal-depth duplicate faces | Distinct depth alternatives versus a tied support set; retain occurrence/source scope, no input-order winner. |
| Triangle seam / retessellation / simplification | A long contour can span several triangle supports without being a new persistent feature. |
| Open edge-on wall and near-edge-on triangle | Depth interval or explicit numerical uncertainty; never invented solid occupancy. |
| Ring with a hole and a self-occluding/open arrangement | Hole topology and object self-occlusion remain separate from successful lifting. |
| Sloped depth crossing / coplanar contact / cap-less tall box | Distinguish both modes and actual depth-limit support; no fabricated caps or empty=deleted inference. |
| Two sources with equal GlobalId, two placements, repeated batches | Correct scope; only identical occurrence/mesh/triangle/placement/attribution delivery deduplicates. |
| 1mm gap, nearby faces with different depths/materials | No gap bridging or attribution guessing; mixed unsupported groups stay explicit. |
| Units, rigid placement, compact geometry at 1e9 origin | Same world geometry and depth after rebasing; retain exact coordinate-system ID. |
| Existing small IFC walls/opening and large-extent placed wall | Match prepared geometry; measure independent source dimensions separately and retain #19's failure. |

Write fixture-level analytic planes, depth functions, support labels and expected
intervals before recovery. Do not compute the oracle by calling the recovery
algorithm, current segment order or nearest bounding boxes. Use interior and
boundary checks plus full interval coverage. Fixture surface labels aid the
oracle; they are not claimed to be persistent IFC surface IDs.
An isolated edge-on face may produce no helper contour at all. Exercise its
lifting mathematics with an explicitly supplied test segment, separately from
the real helper call. Label that result as a lifting unit case, not successful
end-to-end contour generation. Apply the same distinction to filtered tiny faces.

## Exercising actual core visibility without a public hook

The current visibility function and RawSegment are crate-private to
`bim-drawing`; an IFC-crate unit test cannot call them directly. Do not solve
that by introducing a public production contour enum/hook or adding IFClite as
a core dependency. Use a bounded, versioned **test-only packet handoff**:

1. An explicitly ignored IFC-crate test calls the real helper, performs
   recovery and writes a fresh packet directory plus SHA256 manifest.
2. A core cfg(test) module reads the packets, reconstructs the frozen evaluated
   scene and calls the existing `engine::visibility::visible` directly with
   the recovered affine segments. Keep a parallel support table; private
   contributor indices are opaque test slots, with no fabricated public
   Attribution/DerivationKind or ProjectedView.
3. Check returned spans and unchanged support tokens against the packet's
   independently authored visibility expectations. Preserve self-occluders and
   occluder-only objects. Report packets as a qualification seam, not a CAD
   persistence/output contract or a live consumer integration.

Add only test dependency `serde_json = "=1.0.154"` to bim-drawing-ifc, already
present at that exact version in Cargo.lock/core dev dependencies. Accept only
the corresponding local package lock dependency-list change, no version churn
or production dependency changes. Core already has serde_json for tests.
Use bounded JSON values and strict finite-number, handle/range and version
validation. Cap a packet at8 MiB and a run at24 cases. Refuse malformed,
stale, partially written or unsupported packets; never read arbitrary user IFCs.
The packet scene preserves original mesh coordinates and original placements,
plus the source frame and view. Catalogue view triangles and recovered
`[u,v,depth]` candidates are separately labelled. Rebuilding the core scene must
not treat view-depth coordinates as scene-Z or apply placements twice.

Freeze explicit source/manifests/lock/fixture/packet-schema inputs before the
producer. A small stdlib Python verifier checks this freeze and packet hashes
before and after the consumer, plus successful drained runner receipts. No
mutation between stages, implicit replay or detached work. An interrupted or
unqualified stage cannot publish an accepted report. Keep a tiny committed
analytic packet for ordinary parser/visibility unit tests; the live two-crate
probe remains an explicitly requested qualification, not an assumed CI pass.
Record actual argv/cwd, fresh receipt destinations, run ID and timestamps in
the run manifest. Check the runner's supported fields: admitted, exit_code,
drain_confirmed, unique request_id and finished_utc after this run's freeze.
Producer/consumer output must carry the same run ID and input hashes. A runner
receipt does not contain argv/cwd and is not a cryptographic attestation of
the recorded command; do not claim that it is. The executor records invocations
and awaits their receipts/results in sequence.

Use the existing visibility settings from #10. For the broad occluder fixture,
the depth separation must exceed ten times the recorded depth bias and its
width must exceed50 pixels; otherwise report that configuration unqualified.
Visible-interval boundary tolerance is fixed before the run at
`3*pixel_metres + max_candidate_sampling_step_metres`, derived from the actual
recorded raster/sampling setup. It is not the surface/depth recovery tolerance.
Include one intentionally subpixel occluder as a measured raster limitation;
do not bless it by widening geometric acceptance thresholds.

## Deliverable and decision

A bounded report compares nominal contour, recovered surface-supported spans,
analytic support/depth expectations and actual core visible fragments. Include
labelled UV and depth-versus-t plots, all alternative/tied supports, residuals,
unresolved lengths/reasons, both clipping modes, work counts and indicative
timings/memory. State versions, source hashes and exactly which gates ran.
Inspect the selected figures. No performance claim without a separately
qualified benchmark of comparable work.

Possible outcomes:

- Proceed with a later optional production candidate design for an explicitly
  qualified subset: every expected supported interval passes the certificate
  and visibility tests, negative cases refuse honestly, scope is preserved.
- Propose an upstream metadata/support extension: required cases are ambiguous
  or disproportionately expensive externally. Supply concrete failing fixtures
  and the minimal missing information; no upstream code change is included here.
- Keep as research only if reconstruction cannot meet those conditions.

No percentage success threshold hides a failed required fixture. Even successful
lifting does not resolve clipping completeness, all feature lines, correspondence
or an application rollout. A production decision remains separate.

## Planning validation

The current borrowed API, #10 harness, private visibility boundary, existing
serde_json lock entry and issue states were inspected. A fresh read-only builder
check found no additional material unanswered decisions; the receipt protocol
was clarified to use only fields the installed runner actually emits. Local
document links and code fences were checked. No probe code, dependency change,
compilation, visibility run or new performance result is included in this plan.
