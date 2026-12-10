# Current downward visibility and silhouettes

10 December 2026. Core implementation of the bounded #12 correction followed by
#2. Consumer adoption remains a separate milestone after visual review; no OCS
or Suite build is part of this qualification.

## Result and boundary

`ProjectionProfile::Current` uses object/adjacency-group incidence, original-edge
silhouette candidates and same-point surface-depth queries. It reports
`bim-drawing:downward-plan/4`, output contract 2. The old production
`ObjectScopedV3` selector/generator is removed, not archived as another user
choice. Existing stored V3 snapshots can be compared without regenerating V3.
Frozen V1/V2 and the SharedV2 default retain their original semantics.

The input remains the borrowed evaluated-triangle API. There is no new IFC
model, IFCCAD intermediary, mandatory support archive or second preparation pass.
Additional output describes silhouette attribution, actual triangle-grid
visibility and complete/partial coverage. The IFC adapter keeps its existing
admission/preparation/selection role.

## Independent checks

- The new 2 m by 2 m cylinder control has all four projected sides, including the
  two original-edge silhouettes absent from its SharedV2 reference. Its analytic
  perimeter is 8 m. This fixture is different from the earlier 40% probe control.
- The ring retains its opening and 24 m combined outer/inner boundary. The roof
  retains its 4 m ridge and 20 m total authored line expectation.
- A 0.5 m occluder removes the expected middle half of the rear rectangle's two
  horizontal sides, leaving 3 m visible boundary. Detected transitions are refined
  to pixel/256; a 0.1 mm unsampled shadow remains an explicit limitation.
- Crossing affine ramps require the nearest contributor outside fixed transition
  bands of `3*pixel + pixel/1.5`; depth surplus must be at most configured bias
  plus 1e-9 m. The final consolidated output is checked, not just candidates.
- Coincident stacked surfaces must retain only front-object contributors, even
  at raster/index boundaries. A flat rectangle alone cannot demonstrate that.
- A selected wall/slab control preserves distinct cut and projected geometry;
  it does not claim architectural joining or overlap priority rules from #9.
- Real two-wall, placed-wall and wall-with-opening IFC inputs produce complete
  current output with equivalent All/DepthRange coverage. Separate independent
  opening checks require absent cut edges through the opening and present jambs;
  equal selection results alone would not prove this.

## Continuity evidence

The selected `current-continuity/saved-v3.json` fixture is an actual packet from
the previously tested OCS DXF, not a V2 stroke with its version label changed.
The original source IFC is retained beside it; its SHA256 is
`146553adbae57f732d3997bee81a963d409020693fc71c74e1544116cfac6152` and is checked in
the test. The complete user drawing, runtime and compiler output are not copied
into this fixture archive.

The test prepares that source with the original warning/identity policy and
projects it using Current. A bounded test materializer reproduces the captured
OCS convention: exact coincident cut/projected strokes combine their full
contributors with cut presentation priority. Source geometry, kinds and roles
are not relabelled to manufacture a match.

All eight captured V3 strokes match the unchanged current result. The existing
source-feature policies preserve the proven wall translation and rectangular-box
extension, for both 3->4 and 4->4. A separate actual frozen SharedV2 generation
supports the explicit core (2,4) comparison. The actual OCS legacy bootstrap,
storage readers/writer, dimensions, UI and undo still need consumer qualification.

Unknown/crossed contracts are rejected; new/reclassified/split strokes do not
borrow previous identities. Partial output is not an accepted replacement.
These are bounded correspondences, not general deformation or split/merge support.

## Review corrections

One fresh whole-branch review identified four important gaps, corrected in one
pass with concrete regressions and expanded evidence:

1. Certified orientation distinguishes exact edge-on triangles from rounded-zero
   nonzero area. Containment cannot extrapolate outside a skinny triangle. Very
   ill-conditioned or unrepresentable arithmetic reports numerical failure.
2. Degenerate incident faces retain scoped edge incidence, suppressing the affected
   unproved silhouette while preserving unrelated silhouettes on the same object.
3. Clipping uses fixed stack scratch storage and fast depth-band rejection.
   Fragment contributor copying is fallible and request-wide bounded. Exhaustion
   returns failure without a replacement view.
4. Crossing-depth, broad-shadow, wall/slab, independently checked IFC opening and
   captured-source continuity controls supplement simple pictures and line counts.

The four numerical/incidence regressions and the contributor-budget regression
were observed failing before their fixes. Existing tests also cover tile corners,
negative/translated coordinates, F32/F64, winding/order, repeated declarations,
source occurrences, adjacency groups, grazing, topology ambiguity and resource
guards. No topology repair, gap closing, shell caps or arbitrary section frames
are introduced.

## Qualification records

Selected receipts, source/toolchain hashes and final visual artifacts are retained
under `evidence/`. The execution ledger remains in the task's ignored
`.superpowers/sdd/2026-12-10-visibility-and-silhouettes/` directory.

The final frozen workspace run at `69b9091` passed **250 tests, 5 ignored**. Ignored research
experiments were not silently treated as run. The later exact IFC recipe/source
hash refinement passed its focused continuity tests. Strict workspace/all-target Clippy and formatting passed. The final visual
export was generated from the same source, and the figures were inspected.
Successful admitted/exit0/drained receipts and input/artifact hashes are retained
alongside the source manifest. Raw hashes attest execution bytes; Git blob IDs
also identify equivalent sources across Windows newline normalization. Reviewed
export bytes are preserved with a scoped Git attribute.
No speedup, exclusive benchmark or universal model-size guarantee is claimed.

## Consumer handoff and retention

After the visual review, one OCS change should pin a tested immutable commit
reachable from core main, switch its current selector, accept snapshot/output
contract 2, read old schema 1/2/3 and write the new schema 4 packet. Keep the
existing V1/V2 choice workflow; stored V3 is a current-method baseline, not a new
old-method option. Reuse proven dimensions; uncertain anchors use existing
ANNOMONITOR/DIMREASSOCIATE. Failure or topology-partial output retains accepted
XREF state. Real consumer storage/undo/platform checks remain required.

Suite stays deferred until its modular baseline is available. Full #12 remains
open for missed narrow occluders, cut-face suppression and broader visibility;
#2 covers tessellated downward silhouettes, not analytic curves or arbitrary views.

The existing `.worktrees/first-floor-plan` worktree remains for this review and
unique prior user test files/dirty reload plan. Its existing `target` cache serves
the next core/consumer qualification; no new target/profile/cache variant was
created. The detached `first-floor-plan-consumers/ocs` checkout and accepted
runtime remain for the subsequent consumer update and the existing native
follow-up. No other task's worktree/cache is deleted by this core task.

## Visual comparison

[Open the comparison](evidence/review-final/index.html). Each case also has a
geometry-only DXF in metres; it is not an OCS persistence/association test.

![Cylinder: existing reference and current silhouette output](evidence/review-final/cylinder.png)

[Ring](evidence/review-final/ring.svg), [roof](evidence/review-final/roof.svg),
[stacked depth](evidence/review-final/stacked.svg),
[crossing ramps](evidence/review-final/crossing.svg),
[broad shadow](evidence/review-final/broad-shadow.svg),
[wall/slab](evidence/review-final/wall-slab.svg).
