# Projected view output and Rust types

Status: design proposal for review, 1 December 2026. This complements the
[projection input proposal](2026-12-01-projection-input-design.md). The user
requested an output design and worked continuity examples, not implementation
of the generator, matching algorithms or automated continuity tests.

Revision after review: visible segments with source attribution are the default
output. Retaining pre-visibility derivations is optional and is not required of
the first implementation. Straight segments remain the concrete geometry type;
analytic curves are a future extension, not a new curve API in this revision.

## Purpose and boundary

`ProjectedView` is an owned result of one orthographic projection. It retains
geometry, source attribution and generation context after the input scene is
released. It can supply a preview or a CAD adapter. It contains no CAD entity
handles, edit history, dimensions, automatic edit transfer or persistent generated
entity identities.

The concrete geometry is straight line segments. Cut regions, analytic curves,
hidden-line drawing modes and hatch generation are separate increments. Retaining
an occluded derivation does not enable a dashed hidden-line display mode.

The design distinguishes three levels, of which the first two are the default:

1. Source identities: the source objects/materials used in this input snapshot.
2. Drawing segments: visible, cropped 2D strokes with direct attribution to those
   sources, including derivation kind, optional part/material and presentation.
3. Optional derivation evidence: line supports after cutting/feature extraction,
   depth clipping and seam suppression, before crop and visibility removal,
   plus parameter links from drawing segments to those supports.

There is deliberately no old/new correspondence field. A later comparer can
inspect two results, and the consuming application owns CAD identity and edits.

## Approaches and recommendation

The agreed direction is neutral, source-aware output suitable for later stable
drawings. The user accepted default visible output with optional derivation data:

| Representation | Benefit | Limitation |
| --- | --- | --- |
| Visible segments with direct, structured source attribution | Default; useful for drawing, selection and inspection without a retained candidate archive | Cannot reliably distinguish hidden/cropped supports from missing derivations. |
| Optional attributed derivations and parameter links | Retains geometry/visibility evidence when explicitly requested and supported | More result data, normalization work and reduced crop-based culling. |
| Persistent generated IDs plus an old/new update graph | Would directly support editing workflows | Requires correspondence rules and prior-state reconciliation that are outside this task. |

The optional-retention boundary is agreed. Detailed fields and extraction
policies below remain design calls for review.

## Proposed Rust declarations

These are public-contract declarations, not implemented product code. The
imported input types are the lifetime-free types from the companion proposal.
Implementations may add derives and validated constructors. Owned identity
strings are interned through result-local tables; mesh/triangle/batch indices
are not serialized as durable provenance.

```rust
use crate::input::{OrthographicView, PersistentIdRef, ProjectionInput, ProjectionOptions, Tone};

pub struct PersistentId {
    pub scheme: String,
    pub value: String,
}

pub enum Identity {
    Persistent(PersistentId),
    SnapshotLocal(String),
}

pub struct RevisionedId {
    pub identity: PersistentId,
    pub revision: String,
}

pub struct RevisionedIdRef<'a> {
    pub identity: PersistentIdRef<'a>,
    pub revision: &'a str,
}

pub struct ProjectionContextRef<'a> {
    pub result_id: PersistentIdRef<'a>,
    pub view_id: Option<PersistentIdRef<'a>>,
    pub preparation: RevisionedIdRef<'a>,
    pub style_catalog: Option<RevisionedIdRef<'a>>,
}

pub struct ProjectionRequest<'a> {
    pub input: ProjectionInput<'a>,
    pub context: ProjectionContextRef<'a>,
    pub evidence: EvidenceMode,
}

pub enum EvidenceMode {
    None,
    Derivations,
}

// Every index below is local to one ProjectedView, not stable across results.
pub struct SourceIndex(pub usize);
pub struct ObjectIndex(pub usize);
pub struct MaterialIndex(pub usize);
pub struct AttributionIndex(pub usize);
pub struct DerivationIndex(pub usize);
pub struct SegmentIndex(pub usize);

pub struct SourceSnapshot {
    pub identity: PersistentId,
    pub revision: String,
}

pub struct SourceObject {
    pub source: SourceIndex,
    pub identity: Identity,
}

pub struct SourceMaterial {
    pub source: SourceIndex,
    pub identity: Identity,
}

pub struct SceneFrame {
    pub coordinate_system: PersistentId,
    pub origin_metres: [f64; 3],
}

pub struct GeneratorStamp {
    pub implementation: RevisionedId,
    pub semantics: RevisionedId,
    pub output_contract_version: u32,
}

pub struct GenerationContext {
    pub result_id: PersistentId,
    pub view_id: Option<PersistentId>,
    pub scene_revision: String,
    pub preparation: RevisionedId,
    pub style_catalog: Option<RevisionedId>,
    pub scene_frame: SceneFrame,
    pub view: OrthographicView,
    pub options: ProjectionOptions,
    pub generator: GeneratorStamp,
    pub evidence: EvidenceMode,
}

pub struct ViewPoint {
    pub uv_metres: [f64; 2],
    pub depth_metres: f64,
}

pub struct ViewSegment {
    pub ends: [ViewPoint; 2],
}

pub enum DerivationKind {
    CutIntersection,
    BoundaryEdge,
    CreaseEdge,
}

pub enum ProjectionRole {
    Cut,
    Projected,
}

pub struct Origin {
    pub object: ObjectIndex,
    pub part: Option<Identity>,
    pub material: Option<MaterialIndex>,
}

pub struct Presentation {
    pub tone: Tone,
    pub style: Option<String>,
}

pub struct Attribution {
    pub kind: DerivationKind,
    pub origin: Origin,
    pub presentation: Presentation,
}

pub enum SupportBoundary {
    Geometry,
    DepthLimit,
    Attribution,
}

pub struct Derivation {
    pub attribution: AttributionIndex,
    pub support: ViewSegment,
    pub ends: [Vec<SupportBoundary>; 2],
}

pub enum FragmentBoundary {
    SupportEnd,
    CropBoundary,
    VisibilityBoundary,
    ContributorBoundary,
}

pub struct DerivationLink {
    pub segment: SegmentIndex,
    pub contributor: AttributionIndex,
    pub derivation: DerivationIndex,
    pub segment_parameters: [f64; 2],
    pub parameters: [f64; 2],
    pub ends: [Vec<FragmentBoundary>; 2],
}

pub struct DrawingSegment {
    pub ends_metres: [[f64; 2]; 2],
    pub role: ProjectionRole,
    pub contributors: Vec<AttributionIndex>,
}

pub struct DerivationEvidence {
    pub derivations: Vec<Derivation>,
    pub links: Vec<DerivationLink>,
}

pub struct Bounds2 {
    pub min_metres: [f64; 2],
    pub max_metres: [f64; 2],
}

pub enum WorkStatus {
    NotRequested,
    Complete,
    Incomplete,
}

pub struct ObjectCoverage {
    pub object: ObjectIndex,
    pub cut: WorkStatus,
    pub projection: WorkStatus,
    pub occlusion: WorkStatus,
}

pub enum Completion {
    Complete,
    Partial,
}

pub struct DepthRasterRecord {
    pub origin_uv_metres: [f64; 2],
    pub width: usize,
    pub height: usize,
    pub pixel_metres: f64,
    pub depth_bias_metres: f64,
    pub edge_samples_per_pixel: f64,
}

pub enum VisibilityEvaluation {
    NotNeeded,
    DepthRaster(DepthRasterRecord),
}

pub struct ProjectedView {
    pub generation: GenerationContext,
    pub sources: Vec<SourceSnapshot>,
    pub objects: Vec<SourceObject>,
    pub materials: Vec<SourceMaterial>,
    pub attributions: Vec<Attribution>,
    pub segments: Vec<DrawingSegment>,
    pub derivations: Option<DerivationEvidence>,
    pub bounds: Option<Bounds2>,
    pub coverage: Vec<ObjectCoverage>,
    pub completion: Completion,
    pub visibility: VisibilityEvaluation,
}

pub enum Severity {
    Info,
    Warning,
    Error,
}

pub enum DiagnosticStage {
    Input,
    Derivation,
    Visibility,
    Consolidation,
}

pub struct ObjectKey {
    pub source: PersistentId,
    pub identity: Identity,
}

pub enum DiagnosticTarget {
    Global,
    Source(PersistentId),
    Object(ObjectKey),
    InputBatch(usize),
    Derivation(DerivationIndex),
    Segment(SegmentIndex),
}

pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub stage: DiagnosticStage,
    pub target: DiagnosticTarget,
    pub message: String,
}

pub struct ProjectionReport {
    pub view: ProjectedView,
    pub diagnostics: Vec<Diagnostic>,
}

pub struct ProjectionFailure {
    pub result_id: PersistentId,
    pub diagnostics: Vec<Diagnostic>,
}

pub type ProjectionResult = Result<ProjectionReport, ProjectionFailure>;
```

The future entry point takes `ProjectionRequest` and returns `ProjectionResult`.
The wrapper adds caller-owned context and output-retention choice without changing
`ProjectionScene` or putting a persistent view object in the geometric core. No `project` function
body, correspondence function or serialization format is introduced here.

## Generation context and identity

The caller supplies a unique `result_id` for each calculation; saved/reloaded
copies retain it. Recomputing unchanged input uses a new result ID. A local
element reference is `(result_id, DerivationIndex)` or `(result_id, SegmentIndex)`.
Neither the result ID nor an array index identifies an enduring CAD entity.
Persisting local references requires preserving the original ID and table order;
reindexing a saved result must rewrite all internal and external local references.

`view_id`, when supplied, names the application's logical view across regenerations.
It is optional for one-off projection. Equal view IDs are useful context, not
proof of equal view definitions. Different view IDs do not authorize merging CAD
ownership even if the geometric results coincide.

`preparation` identifies the adapter/rule recipe and its revision. Its manifest
must cover the adapter implementation and effective selection, symbol replacement,
presentation classification and join-rule configuration. Changes to evaluated
model contents are also reflected in source/scene revisions as specified by input.
The core records this token; the caller must retain the referenced manifest when
it needs to explain or reproduce rule choices.

`style_catalog` scopes nonempty style keys and identifies their definition revision.
It is required if any input batch has a style key, including an unused batch.
The catalog must cover role-default styles as well when the caller needs to track
changes to those defaults; `None` otherwise makes no claim that default appearance
is equal between results. The core retains keys and tone, not pen/hatch definitions.
An application saving a standalone drawing also persists/materializes its styles.

The generator fills its implementation/build revision and semantic-profile
revision, including otherwise hardcoded thresholds, normalization rules and
visibility behavior. Store the complete view/options values, not just their hash.
Source tables preserve source identities and revisions even when no segment was
produced. Scene revision alone is not a cache key or a globally scoped identity.
This context describes generation; it does not embed the original meshes or make
regeneration possible without the referenced model and recipe data.

All input object/material identities are copied into result-local tables, with
indices remapped consistently. Runtime handles are not promoted to persistent
identity. `SnapshotLocal` remains explicitly scoped to this result; equality of
its string in two results is not durable matching evidence. Persistent part
identity is scoped to its object, and material identity to its source.

## Default drawing output and direct attribution

With `EvidenceMode::None`, `ProjectedView.derivations` is `None`. Drawing segments
are independently useful: each nonempty contributor list refers directly to
`attributions`, without a mandatory derivation lookup. An attribution groups
kind, source object, optional part/material and presentation. Several visible
segments can reuse one attribution record; equal attribution is not a claim
that they are the same geometric feature.
The default needs attribution records for visible contributions only; optional
evidence can additionally reference attributions whose supports are fully hidden.
Do not populate an unused candidate-attribution archive in the default mode.

Keep distinct attributions when source, part, material, kind or presentation
differs. Deduplicate identical records. A contributor covers the entire drawing
segment; split partially overlapping strokes at changes in their contributor set.
Source attribution is never made optional with the derivation archive.

The default does not retain pre-crop supports, per-fragment parameter links,
support endpoint reasons or depth solely for later correspondence. It need not
perform maximal normalization of invisible supports or allocate evidence tables.
Transient edges/depth data required by the existing visibility algorithm are
still normal computation, not a retained archive.

Cropping and broad-phase culling may skip work only when they preserve the
declared result. In particular, faces can cover the crop even when all of their
vertices lie outside it; and changing the depth-raster extent can change pixels,
bias and visible endpoints. An optimization must preserve the selected numerical
profile or be identified and qualified as an explicit profile change.

## Optional derivation evidence

With `EvidenceMode::Derivations`, a supporting implementation returns
`Some(DerivationEvidence)`, even when both tables are empty. It is an opt-in
extension; the first implementation may support only `None`. Requesting an
unsupported evidence mode is an explicit failure, never a successful silent
downgrade. The recorded generation mode must agree with the presence of evidence.
If evidence is requested but cannot be produced reliably, return a failure rather
than a success whose links look complete. Incomplete geometry can still be
reported as Partial; evidence then covers only the produced subset under that
explicit completeness limitation.

Every derivation has one attribution and homogeneous kind/presentation through
that record. Several derivations can have the same support with different
attributions. One derivation may contribute to several drawing segments or none.
In this mode, preserve completely hidden and cropped-out derivations; they are
evidence, not visible or dashed strokes.

Supports cover the depth-limited geometric feature before cropping/visibility
removal. All eligible supports in the view slab are retained, including ones
outside the display crop. This limits crop-based work avoidance and costs extra
result memory. It does not copy the BIM mesh. Resource exhaustion fails rather
than silently dropping supports. To retain this evidence, adapters expose the
requested geometry before crop/visibility removal. A crop-specific source subset
is a changed prepared scope; the core cannot reconstruct omitted supports.

Normalize artificial triangle subdivisions into maximal collinear runs in
three-dimensional `(u, v, depth)` space, not merely in 2D, only when
kind, source object, part, material and presentation agree, and the intermediate
attributed node has degree two. Preserve corners, branches and attribution
boundaries. Use the documented geometric tolerances; do not identify a feature
by its triangle order, batch handle or endpoint hash. Exactly equivalent planar
retessellation is a design target; changed faceting of a curved surface need not
produce identical support geometry.
Exact duplicate normalized supports with the same kind/origin/presentation are
one derivation, combining their endpoint-cause sets. Different origins remain
separate derivations even when their full support geometry coincides.

`CutIntersection` implies role `Cut` and, for retained supports, depth zero.
`BoundaryEdge`/`CreaseEdge` imply `Projected`; retained supports keep endpoint depths.
ViewPoint uses the input convention, so its external 3D point is:

```text
scene_frame.origin_metres + view.frame.origin_metres
    + u * view.frame.right + v * view.frame.up + d * view.frame.forward
```

In evidence mode, depth prevents edges at different physical levels from becoming indistinguishable
merely because their 2D projections coincide. No frontmost depth is invented for
a consolidated drawing segment: recover each contributor's support/depth through
its evidence links. The default 2D output deliberately does not provide this fact.

For `support(t) = (1-t)*support.ends[0] + t*support.ends[1]`, a link's
`parameters` identify the support endpoints of that linked span. Its
`segment_parameters = [s0,s1]` identify the corresponding subspan of the visible
segment, evaluated linearly between its 2D endpoints; `0 <= s0 < s1 <= 1`.
Support parameters are finite, in `[0,1]`, unequal and may descend. The projection
of support(parameters[0]) agrees with segment(s0), and similarly at the other
end, within documented tolerance. This retains orientation and lets one visible
contribution link to several shorter supports without repartitioning the drawing.

A link names a drawing segment, one of that segment's attribution indices and
a derivation with that same attribution. For each visible contribution, the union
of its link segment-parameter intervals covers `[0,1]` without unexplained gaps.
Several coincident supports can supply overlapping links. Do not retain duplicate
identical links. Optional evidence must not alter drawing geometry, segmentation,
role or attribution solely to make its own links easier to represent.

## Drawing semantics common to both modes

A drawing segment has a nonempty contributor set. Every contributor covers its
entire span. Split a stroke wherever the visible contributor set changes; never
attach the union for a partial overlap to the whole line. Consolidate only within
one role. Coincident cut/projected strokes remain separate records; a consumer
may apply an explicit display precedence but cannot erase their derivation roles.

Within one role, supports at different depths can contribute to one stroke only
where each independently passes visibility. An object causing occlusion is not
added as the hidden edge's contributor. The depth raster does not currently
identify occluder objects; `VisibilityBoundary` describes an algorithmic boundary,
not a claim about which BIM object caused it.

Keep all contributors' material/style/tone attribution through the shared
attribution table. If styles disagree on a
coincident stroke, emit `presentation.conflict`; no first/last-in-table winner is
selected by this contract. The CAD/preview consumer applies an explicit resolution
policy or exposes the conflict. Equal keys from different catalog revisions do
not assert equal appearance. A default style and an explicit style are likewise
not assumed equivalent just because a current renderer draws them alike.

Only the optional evidence contains endpoint-cause records.
`SupportBoundary` records whether a support ends geometrically, at the depth slab,
or at a change in attribution. `FragmentBoundary` records support endpoints, crop,
visibility changes and contributor-set splitting. Several causes can coincide;
record all applicable causes. These are geometric/pipeline facts, not semantic
labels such as "door inserted" or "wall deleted".

## Completeness, approximation and diagnostics

Every input object gets exactly one coverage record, including objects whose
batches have all participation flags off and objects producing no strokes.
Each role is `NotRequested` if no participating input batch asks for that work;
`Complete` means every requested batch of that object was processed under the
declared algorithm profile; `Incomplete` means requested work was omitted.
In particular, an occluder-only object is present in tables/coverage even though
it has no drawing segment and no retained derivation when evidence is enabled.

`Complete` is relative to the supplied scene, view and generator profile. It is
not certification of the original IFC/IFCX model, its loader or omitted objects.
An object absent from a new scene cannot be classified as deleted from BIM based
on these results alone. A full-source membership manifest is outside this API.

A complete empty result is a valid result, including when all geometry is outside
the crop or nothing intersects the cut/depth. Do not turn "no drawing lines" into
a generic projection failure. Coverage and any requested supports explain the
available distinctions; the application still owns any removal of its old
generated drawing content and preservation of handwork.

Any incomplete role makes the view `Partial`. Incomplete occlusion affects the
trustworthiness of visibility for other objects as well; it is never confined
to the missing occluder's coverage record. A consumer must not interpret absence
in a partial result as deletion or replace its last accepted complete result
automatically. Keeping the last valid drawing remains application behavior.

Validation errors, unsupported request modes, cancellation and memory/size limits
return `ProjectionFailure` with no replacement view. Recoverable omitted work
may be exposed as `Partial` only with affected coverage and diagnostics. Merely
removing zero-length/degenerate geometry as defined by the declared tolerance
policy is not omitted work; exclusions outside that policy are incomplete.
The minimum-length threshold is applied to geometric/visible runs before
contributor atomization, not used to erase small attribution atoms of a longer
valid line.

A failed result uses only diagnostic targets that can be resolved without an
output view: global, source, owned object key or input batch. A successful report
may additionally reference segments, and derivations only when evidence is present. Input batch targets are
ephemeral debug locations for this request, not saved source identities.

Diagnostic codes are stable, namespaced machine-readable strings; messages are
for people. Initial code families include `input.invalid_reference`,
`identity.snapshot_local`, `derivation.ambiguous_topology`,
`projection.omitted_geometry` and `presentation.conflict`. Severity alone does
not prove completeness; coverage and Completion are authoritative. An error in
a successful report requires `Partial`; a complete result may still carry
warnings about identity, conservative topology or presentation conflicts.

Raster visibility remains approximate even for complete results. Record the
actual grid origin, dimensions, pixel size, effective bias and edge sampling
density; the grid can change when geometry extent changes under identical
requested resolution. These values explain numerical drift, not an exact bound
or proof of matching correctness. Do not equate repeated raster results with
analytically exact visibility.
Raster dimensions are positive; origin coordinates are finite, pixel size and
sampling density finite and positive, and bias finite and nonnegative. Empty
support/visibility cases do not require allocating a dummy raster.

## Result invariants

- Every index is in range; every persistent identity retains the input namespace
  and scope; local identity is never represented as persistent.
- All coordinates and optional link parameters are finite; strokes and retained
  supports have nonzero 2D extent under the declared threshold policy. Crop does
  not generate border strokes. Evidence endpoint lists are nonempty and unique.
- Optional supports have depth in the view slab; cut supports have depth zero.
  Every drawing segment lies inside the requested crop, when present.
- Each segment's role agrees with all of its attributions' derivation kinds.
  Contributor lists contain valid, unique attribution indices and are nonempty.
- With evidence, each link references a valid segment, one of its contributors
  and a derivation of the same attribution. Its oriented mapping covers its stated
  segment subspan, and the links collectively cover each full visible contribution.
  Identical links are unique.
- Requested/recorded mode None means absent evidence; Derivations means present
  evidence, including for an empty result. Missing requested evidence is failure.
- `bounds` encloses drawing segments only and is `None` iff there are no segments.
  Bounds may have zero width or height for a single straight line; input `Rect2`
  crop validation is therefore not reused for output bounds.
- `VisibilityEvaluation::NotNeeded` is used when no projected support needs
  occlusion classification. Otherwise record the actual depth raster; an empty
  visible result is not grounds to omit that record.
- In evidence mode, covered/outside-crop supports survive when `segments` is empty. Segments,
  support tables and coverage records are not a persistent inverse membership
  list of CAD entities owned by a view.

Result-table ordering may be deterministic for an identical normalized input,
but its ordinals are never correspondence keys. Altering normalization thresholds,
source selection or algorithm profiles requires explicit compatibility review.

## Costs and future extension boundary

Baseline storage includes visible coordinates, contributor-index lists and
shared attribution/source tables. It does not depend on retaining every hidden
or outside-crop edge. Evidence adds support geometry, endpoint causes and links;
maximal support normalization and link tracking also add computation.

For straight supports, coordinate payload alone is 48 bytes per derivation
(two three-component f64 points). A link has a 24-byte payload for derivation
index and parameters on a 64-bit target, plus segment/contributor indices,
segment-parameter intervals,
endpoint vectors, alignment and allocation overhead. Thus the earlier illustrative
72 MB for a million supports and links was only a lower bound for selected fields,
not an estimate of actual retained-memory size. Two simultaneous old/new results
add both footprints. No sizeof experiment, memory benchmark or time measurement
has been performed for these proposal types.

Before enabling evidence by default anywhere, measure None versus Derivations
on the same frozen inputs/profile. Report peak memory, retained bytes, run time,
support/visible-segment/link counts and numerical output differences. A supported
implementation must preserve the semantic visible output and attribution between
the two modes under the same numerical profile, including its segment partition,
although table ordinals can differ.
Optional evidence is independent of whether a future matcher is implemented.

Straight `ViewSegment`/`DrawingSegment` remain the concrete Rust types. Later
analytic curves require source-supported geometry, a defined evaluation and
parameter domain, clipping/visibility and CAD mapping; two endpoints with linear
depth interpolation would no longer suffice. This is a future contract revision,
not a placeholder curve enum or an automatic arc reconstruction from triangles.
Public-API extensibility/versioning and an eventual curve-family representation
must be settled before publishing a stable API; this design is not that release.
Shared source attribution, roles and optional parameter-linked evidence remain
useful concepts for that extension without requiring curve work now.

## What the continuity examples establish

The [worked examples](2026-12-01-projected-view-continuity-examples.md) inspect
the proposed information manually. They are hypothetical old/new result records,
not generator output and not executed matching tests.

They explicitly distinguish default output from optional evidence. They show
why source attribution alone is insufficient for some continuity questions, and why depth, untrimmed
supports, clipping causes, complete context and coverage are useful. They support
geometric candidate correspondence in several bounded cases. They do not prove
stable semantic identity of every face/edge inside one source object.

The current input has no durable feature-ID channel. Do not fill an output field
with an invented persistent edge ID. Identical/repeated internal features can
remain indistinguishable; a future optional adapter-supplied feature identity
would address only cases where the source actually supplies that guarantee.
No input feature channel is added merely to make the examples appear conclusive.

## Proposed decisions and subsequent work

The agreed revision makes direct attribution unconditional and derivation retention
optional. Detailed proposals include shared attribution tables, role-separated
consolidation, explicit presentation conflicts, generation stamps and coverage;
support depth and parameter links exist only in the optional evidence.
The request wrapper adds context and evidence choice; existing mesh access,
placement and participation types remain as proposed.

After joint input/output review, implementation planning must qualify the
normalization and visibility boundaries against both consumers. In particular,
OCS currently preserves source sets but not optional supports/interval links; Suite
has broader drawing features but mostly coordinate-only line lists. Producing
this result is additional attribution/normalization work, not a trivial adapter.
Keep existing consumer paths until their behavior is compared. This design makes
no measured performance claim and imports no third-party implementation. The
[consumer compatibility audit](2026-12-01-projection-consumer-compatibility.md)
identifies adapter work, actual gaps and the gates before adoption.

CAD correspondence, split/merge edit policy, feature anchors, tombstones and
automatic update logic remain unimplemented and outside this proposal.
