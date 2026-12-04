# Direct silhouette comparison — bounded design

The user approved a short plan and immediate execution on 4 December 2026.
Compare direct mesh silhouettes with the already executed IFClite contour route,
using the same 24 archived probe scenes. This is a test-only experiment, not a
production backend change. Reuse this worktree/cache; no OCS/Suite build.

**Choice:** probe direct boundary/crease/silhouette candidates first. IFClite
already computes projected-area unions/holes but needs extra source/depth
recovery; direct mesh edges carry that information. Neither replaces section
regions. A production decision depends on observed geometry and limitations.

**Method:** in a child module of the private core packet harness, validate the
original scene and catalogue exact delivered triangles with their object,
mesh, placement and declaring batches. Deduplicate repeated deliveries only.
Build adjacency within each object occurrence, using the existing 0.1 mm grid
policy. Select open boundaries, creases above 20 degrees, and pairs of faces
whose view-normal signs differ (grazing threshold1e-10). Keep all incident
source triangles/declarations. Inconsistent winding, >2 incident faces and
degeneracy produce explicit unqualified output, never a successful empty result.
Clip original 3D edges to the depth band. Keep cut lines as the existing separate
stage; call actual visibility on projected candidates with all original fixture
occluders. Use private support slots, no fake public attribution/derivation.

**Comparison:** cover cylinder silhouettes, ring/gap, sloped/crossing surfaces,
self/other occluders, roof ridge, cap-less box, placements and equal IDs across
sources. Independent analytic expectations are authored for cylinder, ring/gap,
ramp/roof and box/cut; archived IFClite output is a reference, never the oracle.
Report complete coverage and surplus separately, source/depth support and
raster bias effects. A union outline is not equivalent to every feature edge.
Include topology/order/winding and attribution-negative regressions. Do not
claim full-file IFC qualification from per-object IFC fixtures.

**Evidence:** freeze relevant source/archive bytes before a fresh ignored test;
check input SHA256, exact case roster, actual consumed packet bytes, fresh
successful drained runner receipt and unchanged inputs afterward. Retain small
JSON/SVG/report evidence. Inspect figures. Use existing raster settings; timings
are indicative only, with no speedup claim. No new dependencies/public contracts.

**Delivery:** report whether direct candidates deserve a production design,
where IFClite remains useful, and what remains unresolved. Run workspace tests,
strict Clippy, format/integrity checks and one fresh whole-branch review. Merge
locally into root main/push under AGENTS.md; remove only own obsolete branch and
scratch, preserving unique explainers and active consumers.
