# Projected view output and Rust types

Status: design proposal for review, 1 December 2026. This complements the
[projection input proposal](2026-12-01-projection-input-design.md). The user
requested an output design and worked continuity examples, not implementation
of the generator, matching algorithms or automated continuity tests.

## Purpose and boundary

`ProjectedView` is an owned result of one orthographic projection. It retains
geometry, source attribution and generation context after the input scene is
released. It can supply a preview or a CAD adapter. It contains no CAD entity
handles, edit history, dimensions, automatic edit transfer or persistent generated
entity identities.

The initial geometry is straight line segments. Cut regions, analytic curves,
hidden-line drawing modes and hatch generation are separate increments. Retaining
an occluded derivation does not enable a dashed hidden-line display mode.

The result distinguishes three levels:

1. Source identities: the source objects/materials used in this input snapshot.
2. Derivations: attributed line supports after cutting/feature extraction,
   depth clipping and seam suppression, but before crop and visibility removal.
3. Drawing segments: visible, cropped 2D strokes with links to their derivations.

There is deliberately no old/new correspondence field. A later comparer can
inspect two results, and the consuming application owns CAD identity and edits.

## Approaches and recommendation

The agreed direction is neutral, source-aware output suitable for later stable
drawings. Within that direction, this proposal recommends the second alternative:

| Representation | Benefit | Limitation |
| --- | --- | --- |
| Visible segments plus source sets | Smallest result | Cannot distinguish a hidden/cropped feature from a missing derivation. |
| Attributed derivations plus linked drawing segments | Retains evidence of geometry and visibility separately | More result data and normalization work. Recommended. |
| Persistent generated IDs plus an old/new update graph | Would directly support editing workflows | Requires correspondence rules and prior-state reconciliation that are outside this task. |

This recommendation and the detailed types below are design calls for review,
not a claim that the user has approved every field or extraction policy.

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
}

// Every index below is local to one ProjectedView, not stable across results.
pub struct SourceIndex(pub usize);
pub struct ObjectIndex(pub usize);
pub struct MaterialIndex(pub usize);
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

pub enum SupportBoundary {
    Geometry,
    DepthLimit,
    Attribution,
}

pub struct Derivation {
    pub kind: DerivationKind,
    pub support: ViewSegment,
    pub origin: Origin,
    pub presentation: Presentation,
    pub ends: [Vec<SupportBoundary>; 2],
}

pub enum FragmentBoundary {
    SupportEnd,
    CropBoundary,
    VisibilityBoundary,
    ContributorBoundary,
}

pub struct Contribution {
    pub derivation: DerivationIndex,
    pub parameters: [f64; 2],
    pub ends: [Vec<FragmentBoundary>; 2],
}

pub struct DrawingSegment {
    pub ends_metres: [[f64; 2]; 2],
    pub role: ProjectionRole,
    pub contributors: Vec<Contribution>,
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
    pub derivations: Vec<Derivation>,
    pub segments: Vec<DrawingSegment>,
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
The wrapper adds caller-owned context without changing `ProjectionScene` or
putting a persistent view object in the geometric core. No `project` function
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

## Derivations and drawing segments

Every derivation has one origin and homogeneous kind/presentation. Several
derivations can have the same support but different origins. One derivation may
contribute to several drawing segments or to none. Preserve a completely hidden
or cropped-out derivation; it is not an output stroke.

Supports cover the depth-limited geometric feature before cropping and visibility
removal. All eligible supports in the view slab are retained, including ones
outside the display crop. This deliberately costs additional memory. It does not
copy the BIM mesh; it retains derived line geometry. Resource exhaustion fails
explicitly rather than silently discarding evidence. A smaller preview-only
format could be added separately, but must not be presented as this full contract.
To retain this evidence, adapters must expose the requested geometry before crop
or visibility removal. A caller exposing only a crop-specific source subset has
changed its prepared input scope; the core cannot reconstruct omitted supports
or infer that their absence was caused only by a crop change.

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

`CutIntersection` implies role `Cut` and depth zero. `BoundaryEdge`/`CreaseEdge`
imply `Projected`; their supports retain endpoint depths within the view slab.
ViewPoint uses the input convention, so its external 3D point is:

```text
scene_frame.origin_metres + view.frame.origin_metres
    + u * view.frame.right + v * view.frame.up + d * view.frame.forward
```

Depth prevents edges at different physical levels from becoming indistinguishable
merely because their 2D projections coincide. No frontmost depth is invented for
a consolidated drawing segment: recover each contributor's support/depth.

For `support(t) = (1-t)*support.ends[0] + t*support.ends[1]`, a contribution's
`parameters[0]` maps to the first drawing endpoint, and `parameters[1]` to the
second. Values are finite, in `[0,1]`, and unequal; descending order is allowed.
The projected endpoints must agree with the drawing endpoints within documented
numeric tolerance. This oriented pair avoids losing direction when endpoints
are reordered for storage.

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

Keep all contributors' material/style/tone attribution. If styles disagree on a
coincident stroke, emit `presentation.conflict`; no first/last-in-table winner is
selected by this contract. The CAD/preview consumer applies an explicit resolution
policy or exposes the conflict. Equal keys from different catalog revisions do
not assert equal appearance. A default style and an explicit style are likewise
not assumed equivalent just because a current renderer draws them alike.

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
it has no derivation or drawing segment.

`Complete` is relative to the supplied scene, view and generator profile. It is
not certification of the original IFC/IFCX model, its loader or omitted objects.
An object absent from a new scene cannot be classified as deleted from BIM based
on these results alone. A full-source membership manifest is outside this API.

A complete empty result is a valid result, including when all geometry is outside
the crop or nothing intersects the cut/depth. Do not turn "no drawing lines" into
a generic projection failure. The coverage and retained supports explain the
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
may additionally reference derivation/segment indices. Input batch targets are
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
- All coordinates/parameters are finite; supports and strokes have nonzero 2D
  extent under the declared threshold policy. Crop does not generate border
  strokes. Endpoint cause lists are nonempty and contain no repeated causes.
- Retained supports have depth in the view slab; cut supports have depth zero.
  Every drawing segment lies inside the requested crop, when present.
- Each contribution's role agrees with its referenced derivation kind, and its
  parameter mapping covers the full drawing segment. Contributor lists contain
  no duplicate `(derivation, parameters)` entries.
- `bounds` encloses drawing segments only and is `None` iff there are no segments.
  Bounds may have zero width or height for a single straight line; input `Rect2`
  crop validation is therefore not reused for output bounds.
- `VisibilityEvaluation::NotNeeded` is used when no projected support needs
  occlusion classification. Otherwise record the actual depth raster; an empty
  visible result is not grounds to omit that record.
- Covered/outside-crop supports survive even when `segments` is empty. Segments,
  support tables and coverage records are not a persistent inverse membership
  list of CAD entities owned by a view.

Result-table ordering may be deterministic for an identical normalized input,
but its ordinals are never correspondence keys. Altering normalization thresholds,
source selection or algorithm profiles requires explicit compatibility review.

## What the continuity examples establish

The [worked examples](2026-12-01-projected-view-continuity-examples.md) inspect
the proposed information manually. They are hypothetical old/new result records,
not generator output and not executed matching tests.

They show why source attribution alone is insufficient, and why depth, untrimmed
supports, clipping causes, complete context and coverage are useful. They support
geometric candidate correspondence in several bounded cases. They do not prove
stable semantic identity of every face/edge inside one source object.

The current input has no durable feature-ID channel. Do not fill an output field
with an invented persistent edge ID. Identical/repeated internal features can
remain indistinguishable; a future optional adapter-supplied feature identity
would address only cases where the source actually supplies that guarantee.
No input feature channel is added merely to make the examples appear conclusive.

## Proposed decisions and subsequent work

New recommendations for review are: owned source tables; pre-crop/pre-visibility
derivations; oriented contribution intervals; depth retention; role-separated
consolidation; explicit presentation conflicts; generation stamps and coverage.
The extra request-context wrapper is the only new input-side envelope. Existing
mesh access, placement and participation types remain as proposed.

After joint input/output review, implementation planning must qualify the
normalization and visibility boundaries against both consumers. In particular,
OCS currently preserves source sets but not these supports/interval links; Suite
has broader drawing features but mostly coordinate-only line lists. Producing
this result is additional attribution/normalization work, not a trivial adapter.
Keep existing consumer paths until their behavior is compared. This design makes
no measured performance claim and imports no third-party implementation.

CAD correspondence, split/merge edit policy, feature anchors, tombstones and
automatic update logic remain unimplemented and outside this proposal.
