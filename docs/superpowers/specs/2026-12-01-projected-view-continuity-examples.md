# Projected view continuity examples

Status: manual contract inspection, 1 December 2026. These are hypothetical
records for the [output proposal](2026-12-01-projected-view-design.md), not output
from an implemented generator or an implemented continuity matcher. Coordinates
and expected relations are specified by hand. No automated continuity test has
been run or introduced.

Revised scope: the default output contains visible straight segments with direct
source attribution, without a derivation archive. Examples mentioning supports,
depths or parameter links describe the optional `EvidenceMode::Derivations`.
Their information claims do not apply automatically to the default mode. No
analytic-curve input, output types or matching implementation is added here.

## Reading the examples

`S:A` means persistent object A in persistent source S; source revisions are
separate. `D0`/`L0` are local derivation/segment indices within the result being
described. Reusing an index label across the two columns is only notation.
In the revised types, direct sources are looked up through AttributionIndex;
a drawing-to-derivation reference is a separate DerivationEvidence link, not a
mandatory field on every visible segment.
Unless stated otherwise, each illustrated link covers its full visible segment
(`segment_parameters = [0,1]`); the displayed parameters are the support parameters.
Links may cover smaller segment subspans when support normalization requires it,
without changing the default drawing segmentation.
`[a,b] @ y; d` denotes a support from `(a,y,d)` to `(b,y,d)` in view coordinates.
Unless specified otherwise, y and depth are zero, kind is `CutIntersection`,
source/part/material/style are unchanged, completion is Complete, the crop
contains the supports, and the view/algorithm profile is compatible. Each
calculation has a distinct result ID; there is one logical view ID.

Each row isolates the relevant runs and states where additional competing runs
are absent. A real wall contour contains more geometry; a future matcher must
consider those other candidates rather than blindly apply these small examples.
All intervals include their endpoints; point-only coincidences do not make a
nonzero shared stroke.

"Sufficient" below means enough stored information to justify the specified
geometric candidate relation under the example's premises. It does not mean a
matching algorithm was executed or that a CAD edit may safely transfer.

## 1 Unchanged geometry with reordered runtime handles

| Previous result | New result |
| --- | --- |
| ObjectIndex(0) = S:A; D0 supports `[0,10]`; L0 references D0 with parameters `[0,1]` | ObjectIndex(3) = S:A; D8 supports `[0,10]`; L5 references D8 with `[0,1]` |

The source object key, role, geometry and context agree. Different table indices
and result IDs do not prevent the candidate relation `old L0 -> new L5`.
There are no competing runs of S:A in this example. **Sufficient** for this
one-to-one geometric relation. Reusing index zero or hashing input triangle
indices would not be a valid justification.

## 2 Planar retessellation without a shape change

Previous meshes produce collinear cut fragments `[0,4]` and `[4,10]`; new meshes
produce `[0,2]`, `[2,7]` and `[7,10]`. All share S:A, kind, material, part and
presentation, with no attributed branch at the intermediate points.

The normalization rule produces support `[0,10]` in both results. No mesh/triangle
number appears in durable lineage. **Sufficient** for unchanged planar support
despite triangle and buffer repartitioning. If material changes at x=4, that
attribution boundary must remain; the rule cannot erase it to manufacture equality.
Different faceting of a curved surface is not covered by this example.

## 3 Translation and extension of one relevant run

| Previous result | New result |
| --- | --- |
| S:A, support `[0,10] @ 0`, one full visible segment | S:A, support `[0,12] @ 1`, one full visible segment |

There is only one competing run of this kind/part in each result. Source identity
survives while source revision changes; the shape is still a parallel straight
run. **Sufficient to offer a one-to-one geometric candidate**, including its new
position/length. It is not proof of persistent face identity inside a complex
object and is not sufficient if several indistinguishable runs compete.

## 4 Opening splits one cut run

| Previous result | New result |
| --- | --- |
| S:A, D0 supports `[0,10]`, full L0 | S:A, D2 supports `[0,4]` and D3 supports `[6,10]`, each fully visible |

The new supports themselves have a gap, rather than one support with a visibility
gap. Both retain S:A, part/material and cut role. Endpoints at x=4 and x=6 are
support/geometry boundaries. **Sufficient for a one-to-two geometric candidate**
under this simple collinear-run premise. The records say the derived geometry
changed; they do not prove that the authoring operation was a door insertion.
A dimension anchored at x=5 has lost its geometric support and cannot simply
be assigned to both new segments.

## 5 Closing the gap merges runs

Reverse example 4: previous supports `[0,4]` and `[6,10]`, new support `[0,10]`,
all S:A and with compatible role/attribution. **Sufficient for a two-to-one
geometric candidate** in the stated case. Keeping two old CAD identities or
choosing one survivor is an application decision, not a property of the new
segment's local index.

## 6 Partial and complete occlusion

Use a projected boundary support of S:A at depth 1. Its derivation is `[0,10]`
in every result; other faces can occlude it without contributing to its origin.

| Result | Drawing segments linked to the retained support |
| --- | --- |
| Previous, unobscured | `[0,10]`, parameters `[0,1]` |
| New, middle obscured | `[0,4]` with `[0,0.4]`; `[6,10]` with `[0.6,1]` |
| New, fully obscured | No drawing segment; the `[0,10]` derivation remains |

The partial fragments have VisibilityBoundary causes at x=4 and x=6. Candidate
geometry survives even when no stroke remains, with complete projection/occlusion
coverage and the raster record. **Sufficient to distinguish retained support
with changed visibility from example 4's changed support.** The gap boundaries
are raster estimates. The result does not identify which occluder caused them.
A later reappearance can be related to this support without treating the BIM
object as newly created; persistent CAD entity treatment remains a separate policy.

## 7 Crop change without geometry change

Previous crop is x=-1..11, new crop is x=2..8; both include y=0 and have positive
area. The support of S:A remains `[0,10]`. Previous L0 spans `[0,10]`; new L2
spans `[2,8]` with contribution parameters `[0.2,0.8]` and CropBoundary at both
ends. No occlusion occurs.

**Sufficient to identify crop trimming** rather than an opening or shortened
source run. If the crop excludes the entire support, keep its derivation and
produce no stroke. Changed crop must not introduce a border line or imply a
deleted source object.

## 8 Partial overlap with changing contributor sets

Both supports are cut lines at depth zero. S:A supports `[0,6]`; S:B initially
supports `[4,10]`. The drawing contains these atoms:

| Stroke | Contributions |
| --- | --- |
| `[0,4]` | A parameters `[0,2/3]` |
| `[4,6]` | A `[2/3,1]`; B `[0,1/3]` |
| `[6,10]` | B `[1/3,1]` |

Now B starts at x=3 and still ends at 10. A is unchanged. The new atoms are
`[0,3] {A}`, `[3,6] {A,B}`, `[6,10] {B}`. Their contributor parameters are A
`[0,1/2]`, then A `[1/2,1]` with B `[0,3/7]`, then B `[3/7,1]`.

**Sufficient to inspect the resulting split/merge relations** without attributing
the entire `[0,10]` line to both sources. Different materials remain on the
origins. If A and B have conflicting style keys, both survive and the shared
stroke carries a presentation conflict diagnostic. A union of sources for the
whole line would fail this information check.

## 9 Coincident projections at different physical depths

S:A and S:B both project onto `[0,10]`, with depths 1 and 2, respectively. Their
separation is well beyond the declared depth bias. A is in front and completely
occludes B. Retain two supports with different depths; the old visible stroke
references A only. After A stops occluding, B becomes visible.

**Sufficient to keep B's derivation separate from A** and inspect its reappearance.
Equal 2D geometry does not authorize reusing A's CAD identity for B. If A is absent
from the new scene entirely, the result alone does not establish whether A was
deleted, unloaded or filtered upstream.

## 10 Material and presentation change

The persistent object S:A and persistent part P retain support `[0,10]`. Material
changes from persistent M1 to M2, and style changes from `wall-cut` to `new-cut`.
Store those changes on the origins/presentations; geometry is unchanged.

**Sufficient to offer a same-support geometric candidate with changed attributes.**
A matcher must not require equal material to find every geometric candidate.
If the style key remains `wall-cut` but catalog revision changes, appearance may
still have changed. If a part/material has SnapshotLocal identity, its unchanged
string does not establish persistent subpart/material continuity.

## 11 Rebased scene and a panned view

The external coordinate system and physical cut plane remain the same. Initially,
scene origin is `[1000,2000,0]`, view origin is `[0,0,1.2]`, right=X, up=Y and
forward=-Z. A cut support has uv endpoints `[0,0]` and `[10,0]`, at depth zero;
its external endpoints are `[1000,2000,1.2]` and `[1010,2000,1.2]`.

Rebase the scene origin to `[1010,2000,0]`, subtract 10 from local geometry x and
set view origin to `[-10,0,1.2]`. The uv support and external endpoints are unchanged.
Alternatively keep the original scene but pan view origin to `[5,0,1.2]`; uv
support becomes `[-5,5] @ 0`, with those same external endpoints.

**Sufficient to compare in a common frame** rather than treating scene rebasing
or view panning as source motion. Different coordinate-system identities require
an externally supplied relationship. Changing cut height to 2.2 while preserving
uv coordinates changes the external plane: matching must not assume equivalent
features merely from the same view ID and 2D line.

## 12 Symmetric or exchanged internal features

One source object S:C contains two identical runs in two locations with the same
kind, part, material and presentation. Across two authoring histories, either
the features remain in place or their semantic identities exchange locations.
Both histories can yield identical source object IDs and identical projected
geometry. Source revisions change in both, without a feature-identity mapping.

**Insufficient to recover semantic feature identity.** Geometric position matching
can offer candidates, but no geometry-only output can distinguish those histories.
The safe conclusion is ambiguity, not a fabricated stable edge ID. A source with
genuinely durable feature identities could support a future optional input channel;
triangle indices or endpoint hashes cannot supply that missing fact.

## 13 Empty, partial, filtered and identity-limited results

| New result | What can be concluded |
| --- | --- |
| S:A is present, complete requested work, no support intersects this cut/depth | No derivation was produced under this request; no claim that A was deleted. |
| S:A is present with all role statuses NotRequested | The supplied scene did not request work for A. |
| S:A is absent from input/result tables | Membership changed; deleted/unloaded/filtered cannot be distinguished without external source information. |
| Missing geometry or incomplete occlusion, Completion=Partial | Absence cannot be used to delete old drawing content; incomplete occlusion can affect other objects too. |
| Fatal/cancelled projection with no replacement view | The application retains the last accepted drawing. |
| A uses SnapshotLocal identity | There is no durable cross-result object identity, even if its local string is repeated. |
| Semantic profile, prepared selection recipe or options change | Compare generation context; do not treat disappearance as a model edit by default. |

**Sufficient to avoid several false deletion conclusions, not sufficient to
diagnose every disappearance.** An API accepting only final visible coordinates
would not expose these distinctions.

## Information check and findings

| Question | Default visible output | With optional derivation evidence |
| --- | --- | --- |
| Same visible geometry and persistent sources, despite reordered indices | Contains the necessary visible geometry/source attribution | Also retains the underlying supports. |
| Visible run shifted, lengthened or split/merged | Can offer geometric candidates under the stated simple premises | Adds pre-visibility support evidence; still no semantic matching proof. |
| Different planar tessellation | Segment partition may differ; no mandatory full-support normalization | The stated support-normalization target supports example 2. |
| Opening versus partial/full occlusion | Cannot reliably distinguish from final strokes alone | The retained support distinguishes examples 4 and 6. |
| Crop versus shortened source geometry | Crop metadata is known, but may be insufficient by itself | Support/link evidence distinguishes the bounded case in example 7. |
| Overlap with different sources/materials/styles | Direct attribution and contributor-boundary splitting are mandatory | Optional links additionally expose parameter ranges. |
| Coincident 2D strokes at different depths | Depth is not retained for later inspection | Support depths provide the distinction in example 9. |
| View-frame rebasing or panning | Context permits coordinate comparison on the cut plane | Per-support depths also reconstruct projected features in 3D. |
| Symmetric/exchanged internal features | Remains semantically ambiguous | Still ambiguous without durable source feature identity. |
| Partial result or omitted/unloaded source | Coverage/context limit deletion conclusions | Evidence adds detail, not a full source-membership manifest. |

| Information retained | Cases that need it | Finding |
| --- | --- | --- |
| Persistent source/object identity separate from revisions | 1, 3-5, 8-10 | Required for durable source attribution; not a persistent feature ID. |
| Normalized attributed supports | 2, 4-7 | Removes artificial subdivisions and separates derivation changes from display trimming. |
| Support depth | 9, 11 | Distinguishes coincident 2D lines and permits external-coordinate reconstruction. |
| Oriented parameter links and endpoint causes | 6-8 | Preserves partial overlap/visibility/crop evidence. |
| Per-contributor part/material/presentation | 8, 10 | Avoids flattening semantic differences in a shared stroke. |
| View, frame, recipe, options, generator/raster context | 6, 7, 11, 13 | Prevents assuming numerical, view or rule changes are source topology changes. |
| Object coverage and completeness | 6, 9, 13 | Limits what absence can mean. |
| Durable internal feature identity | 12 | Not available in current input; semantic matching remains underdetermined. |

The optional evidence output contains additional information for geometric
correspondence in these bounded examples, including one-to-many and many-to-one
relations. The lighter default intentionally cannot answer every such question.
Neither mode guarantees
automatic continuity for arbitrary BIM edits, semantic feature exchanges or
defective/incomplete input. No matching score, split/merge edit policy or automated
assertion is introduced by this inspection. The unresolved semantic cases remain
explicit review findings, not test failures hidden by an invented identity.
