# Direct silhouettes compared with IFClite

7 December 2026. **Executed comparison B; strict Clippy and whole-branch review are pending.** No production code, public contract,
dependency, semantic profile or consumer pin is changed by this experiment.

## Decision supported by the first execution

Direct object-scoped silhouettes are a promising next candidate path for the
line kernel: they find the missing cylinder sides and carry source triangles
and depth directly. They also retain the existing crease and cut routes. The
IFClite helper remains useful for projected-area unions and holes, especially
where duplicate/coincident faces make strict adjacency ambiguous. Neither path
is universally better, and neither supplies section regions by itself.

Do not roll out this prototype yet. Current raster visibility can leave rear
edge fragments at uncovered outer raster cells. In the crossing/stacked controls
the measured maximum visible depth surplus reaches **2 m**, despite correct
UV coverage. This is present in the unchanged baseline too; a correct flat
outline alone does not qualify visibility, depth or contributor selection.
The IFClite recovery route chooses a nearest-support envelope before visibility,
avoiding those competing back candidates in these examples.

Recommended follow-ups: qualify object-scoped adjacency (#1), investigate the
outer-boundary depth-raster behavior (#12), then design truthful optional direct
silhouette candidates (#2). Keep projected-area union/region work separate
(#11). A general production decision still needs material/seam policy and more
architectural inputs; no application rebuild or rollout follows this probe.

## Same-scene comparison

The probe reads the same 24 archived packets as the earlier IFClite support
experiment. It replays current feature selection and actual raster visibility,
derives direct candidates from the original evaluated triangle edges, and reruns
the real private visibility function on both direct candidates and certified
archived IFClite candidates. Original fixture occluders, including same-object
and occluder-only batches, remain in the scene.

Direct adjacency is per object handle, which retains source/occurrence scope.
Repeated delivery of the same mesh/triangle/placement is deduplicated while
retaining declaring batches. Original and clipped 3D endpoints, both incident
triangles, placements, normals and declarations travel in private support slots;
these are not persistent correspondence IDs or a new public derivation kind.
Source certificates independently replay those triangle edges and check all
applicable declarations and all incident triangles. Visibility fragments must
remain on their candidate and retain its support token.

This compares **line generation**, not equivalent solid operations. Direct and
baseline measurements include the existing cut stage; the IFClite column is
visible contours only. Fold lines, cut lines, open depth-band limits and area
footprints have different meanings. The four IFC packets are prepared per-object
fixtures, not full IFC scenes with every sibling object. The helper uses one
explicit selected group; direct generation visits all projecting objects. Do
not use the coincident-source example to infer that IFClite loses identities
outside its requested group.

| Independent example | Current route | Direct route | IFClite reference |
| --- | --- | --- | --- |
| Horizontal 24-sided cylinder | 40% of rectangular projected perimeter | 100%, including two side silhouettes | 100% contour coverage |
| Planar ring with hole | Outer/inner boundaries present | Outer/inner boundaries present | Outer/inner boundaries present |
| Roof with interior ridge | Ridge retained | Ridge retained | Footprint omits the ridge by definition |
| Two coincident objects, different sources | Scene-global adjacency loses the expected perimeter | Both source scopes retained, full geometric coverage | Selected group's contour remains present |
| Box crossing cut/depth boundaries | Existing cuts cover the section perimeter | Same existing cuts cover it; no invented caps | Clipped shell has no area contour; NotAttempted visibility |
| Duplicate coincident faces within one object | Legacy topology policy | Explicit ambiguous-topology refusal | Union contours and support alternatives remain usable |
| Crossing ramps / stacked surfaces | Raster can retain rear-edge contributions | Same raster limitation remains | Nearest-support recovery resolves the envelope first |

The frozen comparison has 23 computed direct cases and one explicit topology
refusal. Nineteen computed cases have independent analytic line expectations;
all satisfy the prespecified boundary criterion. Four IFC cases have source
certificates but no new independent IFC-fidelity oracle in this experiment.
This count is not a success percentage hiding the visibility failures.

## Measurements and limitations

UV expected geometry is authored independently for ramps, the roof ridge,
cylinder rectangle, ring, separated rectangles and box section. Coverage is a
union of intervals, independent of line order/subdivision. Missing sides,
a real 1 mm gap bridged by an extra stroke and a missing broad shadow are
negative controls. Tolerance for source/plan geometry is 0.1 mm. Visibility uses
fixed oracle boundary bands of `3*pixel + max_sampling_step`, not one extra
allowance per emitted segment. Extra off-oracle length is measured separately
with multiplicity; duplicate strokes are not declared solved (#9).

The 0.5 m occluder leaves about 1.302 mm total transition discrepancy in this
scene, inside the recorded boundary bands. The 0.1 mm shadow is missed and remains
an explicit raster limitation, with no exception for unrelated missing lines.
The separate maximum visible depth surplus tests selected affine ramp/stacked
fixtures only; null means not measured. Correct source membership does not prove
that the visible candidate is the nearest one along a ray.

The direct prototype uses the existing 0.1 mm grid and 20 degree crease threshold,
plus a 1e-10 grazing-normal threshold. Noncoincident grid collisions are refused,
not silently welded; inconsistent winding, >2 incident faces and degeneracy
are explicitly unsupported. Whole-shell reversal and triangle order preserve
the qualified controls. An edge-on mesh can produce source-supported linear
boundaries without supplying a projected area; this is not a closed solid or
an area contour. Tied/coincident duplicate triangles are a real tradeoff for
strict adjacency, not a reason to infer topology repair.

Far-depth clipping of a ramp truncates existing lines without inventing a far
section boundary; a clipped-area outline may instead close that footprint.
The box comparison keeps actual cut lines separate. No inferred shell caps,
source precision repair (#19), architectural joins, persistent continuity,
arbitrary section frames or analytic curves are implemented.

Timings are ordinary coordinated measurements. Direct generation+certificate,
direct visibility, baseline selection+visibility and current IFClite packet
validation+visibility are timed separately. The old helper+recovery timing is
historical, not an equivalent same-run full pipeline. No speedup is established.

## Qualification and retention

The fresh-run verifier freezes source/config/lock/archive bytes, a fixed case
roster, intended argv/cwd and a fresh receipt path. Results retain the exact
consumed UTF-8 packet bytes; acceptance verifies their SHA256 against the
archived manifest, case/run identity, explicit refusal classes, computed versus
unmeasured support and independent expectations, plus an admitted/exit0/drained
runner receipt. Receipts do not attest argv/cwd themselves. Prototype run A is
not final accepted evidence; it preceded an error-class guard correction and
explicit depth-status reporting.

Frozen run B (`0c5429d2-3c07-4b4b-a0bb-7784c8004b06`) at source
`a1f0ef0cad09aa76e5cbbbfa0f077d703403f8b0` passed the explicit ignored comparison
and the input/receipt acceptance check. Its [receipt](evidence/receipt.json)
records admitted/exit0/drain. The regular workspace gate passed158 tests with5
ignored (the new comparison was run explicitly); all3 new Python verifier tests
pass. Strict Clippy and independent review remain open; no final integration is
claimed yet. See [measurements](measurements.md), [frozen inputs](evidence/freeze.json),
[accepted evidence](evidence/accepted.json) and [full results](evidence/result.json).
All7 final route SVGs were inspected; their bytes match the inspected first run.
The extra depth profile was exported from final result endpoints and inspected. The existing core cache/worktree remains
needed for this active probe and its final checks; unique `outputs/` explainers
and dirty Suite evaluation sources remain untouched.

OCS #4146 is merged as `250b9eccc1e26d8a468303d27011a69e7228e264`, and the user
reports the released live app works. Its source head `0e7faabcd` was verified
reachable from upstream main, with no unique work/config branch references;
the own `codex/use-open-bim-drawing` branch was deleted locally and on the fork
with an exact expected-head lease. The checkout remains detached at that tested
commit; no files/runtime or consumer pins were changed. The older prototype
branch retains unique historical source; other tasks' refs are not deleted here.

## Inspected figures

![Cylinder comparison](evidence/horizontal-cylinder-24.svg)

![Depth disagreement hidden by the same outline](evidence/crossing-depth.svg)

Also inspected: [ring/hole](evidence/ring-hole.svg), [roof ridge](evidence/roof-interior-ridge.svg),
[occluder](evidence/occluder.svg), [crossing UV](evidence/crossing.svg),
[section-only box](evidence/box-clipped-no-caps.svg), [coincident sources](evidence/equal-id-two-sources.svg).
