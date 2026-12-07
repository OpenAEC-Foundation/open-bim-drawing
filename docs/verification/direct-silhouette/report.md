# Direct silhouettes compared with IFClite

7 December 2026. **Reviewed comparison completed; proceed with a later bounded production design, not an immediate backend switch.** No production code, public contract,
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
runner receipt. Receipts do not attest argv/cwd themselves. Prototype runs A/B are not final evidence. A preceded the error-class/depth
reporting corrections; B preceded the independent source/measurement guards. C
freezes the expected oracle/depth applicability separately from the reported row
and preserves each completed route independently of direct success.

Frozen run C (`17a37b95-d841-45fb-a074-5e04de3d2593`) at source
`6ff3b40cb0e633912dac97f9dbbd010309be4a5b` passed the explicit ignored comparison
and the input/receipt acceptance check. Its [receipt](evidence/receipt.json)
records admitted/exit0/drain. The regular workspace gate passed 164 tests with 5
ignored (the new comparison was run explicitly); all 4 new Python verifier tests
pass (14 including the reused contour verifier). Strict workspace/all-target
Clippy passed with warnings denied. One fresh whole-branch review was completed
and its findings corrected with failing-then-passing regressions; final source
then passed all gates and this fresh frozen run. No production rollout is claimed. See [measurements](measurements.md), [frozen inputs](evidence/freeze.json),
[accepted evidence](evidence/accepted.json) and [full results](evidence/result.json).
All7 final route SVGs were inspected; their bytes match the inspected first run.
The extra depth profile was exported from final result endpoints and inspected. The existing worktree remains needed for unique `outputs/` explainers; its
existing core cache is retained for the planned #1/#12 kernel qualification. No
new target/profile/cache variant or consumer build was created. Dirty Suite
evaluation sources remain untouched pending its more modular release.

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

## Review corrections and actual gates

Four Important review findings were fixed in one pass:

- Per-object/source visibility coverage is independently required for the
  coincident-source control. Omitting or relabelling one source now fails even
  when the global UV rectangle remains complete.
- Frozen per-case obligations require the analytic oracle shape, route metrics
  and finite depth result where applicable. A row cannot erase its own oracle
  or depth evaluator to qualify as NotMeasured.
- Baseline/helper metrics survive direct refusal and use their own raster
  parameters. Raw candidate coverage is separate from visible coverage, so the
  tied-surfaces case exposes baseline0/helper1 rather than unexplained nulls.
- Separate winding and reorder controls use ring, sloped ramp and silhouette
  cylinder. They preserve classification/multiplicity and verify all incident
  support in each transformed scene. Three-face and snapped-edge refusals are
  independently diagnosed. Dropped support fails the signature check.

The review's UTF-8 table defect was treated as important delivery correctness:
its original Windows-1252 bytes failed a UTF-8 read. The table is regenerated
explicitly as UTF-8 with ASCII n/a; strict decoding now passes. No deferred minor
remains. No second reviewer or production fix was introduced.

| Gate | Actual outcome | Evidence |
| --- | --- | --- |
| cargo test --workspace --locked | 164 passed, 5 ignored | [receipt](evidence/gates/silhouette-reviewed-workspace.json) |
| explicit ignored comparison | 1 passed, 24 case results accepted | [receipt](evidence/receipt.json), [acceptance](evidence/accepted.json) |
| cargo clippy --workspace --all-targets --locked -- -D warnings | exit0, confirmed drain | [receipt](evidence/gates/silhouette-reviewed-clippy.json) |
| Python verification tests | 4 new + 10 reused pass | stdlib unittest |
| formatting, diff, source/archive/consumed-byte integrity, UTF-8 | passed | recorded hashes and final checks |

All heavy commands used the common runner, compiler1 and existing cache/profile.
Initial contexts used4GiB; completed same-context measurements justified focused
1GiB, workspace2GiB and strict Clippy1.5GiB estimates with margin. No live estimate
or limits were changed. One superseded queued Clippy was interrupted on its own
original exec for substantive review source changes; it had no admitted event
and remains unexecuted, not a pass/drain. Its replacement after the fix passed.
These timings/memory observations do not predict a cold/different build context.

## Decisions and retained sources

- Ambiguous duplicate-surface topology can expose inconsistent winding or a
  three-face edge first. Qualification requires the ambiguous topology class,
  not an iteration-order-dependent first message. Cost: that first message is
  not promised as a stable diagnostic identity.
- Smaller command estimates use measured same-context compiler1 evidence and
  explicit margin. Cost: cold/dependency/cache or parallelism changes require
  fresh larger estimates; no general warm-cache assumption is established.
- Production visibility repair, material/seam policy and persistent
  correspondence remain separate work. Cost: this is not a production feature
  rollout or a complete correspondence/attribution contract.
- Full-file IFC fidelity and sibling occlusion remain outside these four
  per-object fixtures. Cost: application integration needs separate qualification.
- Relative performance needs comparable complete pipelines. Cost: no speed
  ranking or speedup claim is supported here.
- Strict Clippy was unjudged during read-only review; its later actual successful
  receipt resolves that gate before integration, with no remaining waiver.

The root checkout remains on main. The own direct-silhouette task branch is
removed only after local fast-forward integration, push and pin/ref audit;
no consumer depends on it. Final C is retained as bounded local evidence, while
this plan's renderer/PNGs/scratch and superseded A/B runs are removed. OCS source
0e7faabcd and the unmerged local prototype b81c9602d remain as unique reference
source/runtime material; adoption head0e7faabcd is reachable from upstream main.
Suite at50bae3d retains unique src/drawing.rs and src/drawing/ edits.

Other tasks' fork refs were re-read and left intact:

| Ref in BjornFidder/OpenCADStudio | Commit | Retention blocker |
| --- | --- | --- |
| plotting-scale-pdf | 8be4b35f8de51c8674a66cab371ce1e63c75f49a | PR3245 previously verified merged; owner-use/unique-material/pin audit and other-task deletion authority missing |
| shared-file-sources | e9eade00844ea4d4a2d689e7558856afe2a84ac9 | PR3967 previously verified merged; peer-use/unique-material/pin audit and authority missing |
| shared-mline-ocs | 1d3c1da70cd790b1fab4306243cb0d854c225191 | PR2957 previously verified merged; owner-use/unique-material/pin audit and authority missing |
| instance-clips | 337b202586a735a8e5d214ba0735c8d6b14987b1 | Other task; current integration/open PR, checkout and pin use not qualified for deletion here |
| patch-1 | 5af1341dd2f0d8b5a15a01d12e20cc18dc8bd561 | Other task; current integration/open PR, checkout and pin use not qualified for deletion here |

Further known blockers are recorded in the previous
[cleanup audit](../contour-support/qualification.md). No other task's sources,
cache or runtime is removed.

## Integration record

Source and reviewed evidence were fast-forward integrated into root main and
pushed as `5c0d3073e5d2763495d5a0eb1773aa90ec31c1ec`; remote main was read back
at that commit. Issues #1, #2, #8 and #12 were updated with immutable report links
and specific results, then read back; all remain open. This final record changes
documentation only. Finalization removes the integrated own task branch and
temporary renderer/superseded runs while retaining the unique sources above.
