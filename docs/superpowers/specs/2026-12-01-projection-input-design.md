# Projection input interface and Rust types

Status: design proposal for review, 1 December 2026. No library, adapters or
projection algorithms are implemented by this document. The Rust declarations
describe the proposed public contract; they are not an existing API.

## Purpose and agreed boundary

The projection core reads evaluated, source-identified triangle geometry through
a small, read-only interface. The caller retains its BIM model and owns file
loading, IFCX composition, geometry evaluation, property queries and view-rule
evaluation. The core owns cutting, feature-edge extraction and visibility.

The user selected a limited shared projection interface over either passing a
complete IFC/IFCX model to the core or constructing a new comprehensive BIM
model. Existing applications should expose their buffers through adapters.
Standalone readers may own an intermediate scene implementing the same interface.

This proposal specifies input only: scene access, source identities, geometry,
placements, participation and an orthographic projection request. The companion
output design adds direct attribution and optional derivation evidence. Straight
segments remain the concrete geometry contract; curves are future work.
No correspondence algorithm or continuity tests are implemented now.

## Approaches considered

| Approach | Benefit | Cost and decision |
| --- | --- | --- |
| Give the core a complete IFC or IFCX model | All original semantics are accessible | Couples projection to readers, schemas and composition. Not selected. |
| Build a comprehensive shared BIM model | A single rich application model | Much larger than projection; duplicates application responsibilities. Not selected. |
| Expose a small projection scene through borrowed views | Reuses existing data and keeps the core independent | Requires explicit geometry and identity contracts. Selected. |

Within the selected approach, batch-level borrowed views are preferred over
virtual calls for each point or triangle. One batch supplies a mesh reference,
triangle range and homogeneous attribution/rules. Geometry loops operate on the
borrowed buffers after that lookup. A concrete owned scene can implement this
interface; it is not the mandatory storage model.

## Basis in existing consumers

The inspected baselines are Open BIM Suite `50bae3d24f4df55fe47ed739ac4cf4d2c826fa96`
and Open CAD Studio `f50150bf4bda58d18b9e7376ae480d23ede67721`.

- Suite's [Layer and Model](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/model.rs#L13)
  already provide flat `Vec<f32>` positions, `Vec<u32>` triangle indices and
  `(element_id, first_index, index_count)` element ranges. Its runtime element
  IDs are not necessarily the durable IDs of the source objects.
- Suite's [drawing functions](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/drawing.rs#L93)
  take `&Model` and `Shown`. They read buffers, visibility, element/material
  attribution and join information. They do not parse IFC entities.
- Suite's [CutJob](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/app/precut.rs#L21)
  prepares filtering, halftone and join groups, then applies hatching and adds
  other drawing content. These application steps must have explicit integration
  boundaries rather than being silently lost during extraction.
- OCS's [PlanModel and Mesh](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/mod.rs#L33)
  already isolate mesh geometry from IFC parsing and CAD materialization. Its
  [projection function](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/section.rs#L22)
  takes mesh slices and carries source handles through generated segments.

The proposed boundary permits reuse of those algorithms. This is a source-based
assessment, not a completed extraction or a performance measurement.

## Proposed Rust declarations

These declarations belong conceptually to `bim-drawing::input`. They use only the
standard library. Public fields make this proposal readable; validated
constructors or private fields can enforce the same contract in implementation.

```rust
use std::ops::Range;

// Dense, zero-based indices into one frozen scene. Never persistent identities.
pub struct SourceHandle(pub usize);
pub struct ObjectHandle(pub usize);
pub struct MeshHandle(pub usize);
pub struct MaterialHandle(pub usize);
pub struct BatchHandle(pub usize);

// Scene-local group label; not an index into a separate table.
pub struct SeamGroup(pub usize);

pub struct PersistentIdRef<'a> {
    pub scheme: &'a str,
    pub value: &'a str,
}

pub enum IdentityRef<'a> {
    Persistent(PersistentIdRef<'a>),
    SnapshotLocal(&'a str),
}

pub struct SourceRef<'a> {
    pub identity: PersistentIdRef<'a>,
    pub revision: &'a str,
}

pub struct ObjectRef<'a> {
    pub source: SourceHandle,
    pub identity: IdentityRef<'a>,
}

pub struct MaterialRef<'a> {
    pub source: SourceHandle,
    pub identity: IdentityRef<'a>,
}

pub struct SceneFrameRef<'a> {
    pub coordinate_system: PersistentIdRef<'a>,
    pub origin_metres: [f64; 3],
}

pub enum PositionBuffer<'a> {
    F32(&'a [f32]),
    F64(&'a [f64]),
}

pub struct MeshRef<'a> {
    pub positions: PositionBuffer<'a>,
    pub indices: &'a [u32],
}

pub struct Placement {
    pub metres_per_unit: f64,
    pub linear: [[f64; 3]; 3],
    pub translation_metres: [f64; 3],
}

pub struct Participation {
    pub cut: bool,
    pub project: bool,
    pub occlude: bool,
}

pub enum Tone {
    Normal,
    Faint,
}

pub struct PresentationRef<'a> {
    pub tone: Tone,
    pub cut_style: Option<&'a str>,
    pub projected_style: Option<&'a str>,
}

pub struct BatchRef<'a> {
    pub mesh: MeshHandle,
    pub triangles: Range<usize>,
    pub object: ObjectHandle,
    pub part: Option<IdentityRef<'a>>,
    pub material: Option<MaterialHandle>,
    pub placement: Placement,
    pub participation: Participation,
    pub presentation: PresentationRef<'a>,
    pub seam_group: Option<SeamGroup>,
}

pub trait ProjectionScene: Sync {
    fn revision(&self) -> &str;
    fn frame(&self) -> SceneFrameRef<'_>;

    fn source_count(&self) -> usize;
    fn source(&self, id: SourceHandle) -> Option<SourceRef<'_>>;

    fn object_count(&self) -> usize;
    fn object(&self, id: ObjectHandle) -> Option<ObjectRef<'_>>;

    fn material_count(&self) -> usize;
    fn material(&self, id: MaterialHandle) -> Option<MaterialRef<'_>>;

    fn mesh_count(&self) -> usize;
    fn mesh(&self, id: MeshHandle) -> Option<MeshRef<'_>>;

    fn batch_count(&self) -> usize;
    fn batch(&self, id: BatchHandle) -> Option<BatchRef<'_>>;
}

pub struct ViewFrame {
    pub origin_metres: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub forward: [f64; 3],
}

pub struct Rect2 {
    pub min_metres: [f64; 2],
    pub max_metres: [f64; 2],
}

pub struct OrthographicView {
    pub frame: ViewFrame,
    pub depth_metres: f64,
    pub crop: Option<Rect2>,
}

pub enum IdentityPolicy {
    RequirePersistentObjects,
    AllowSnapshotLocalObjects,
}

pub struct GeometryTolerances {
    pub edge_snap_metres: f64,
    pub min_segment_metres: f64,
    pub crease_angle_radians: f64,
}

pub struct DepthRasterOptions {
    pub long_side_pixels: u32,
    pub min_pixel_metres: f64,
    pub absolute_bias_metres: f64,
    pub pixel_bias: f64,
}

pub struct ProjectionOptions {
    pub identity_policy: IdentityPolicy,
    pub tolerances: GeometryTolerances,
    pub visibility: DepthRasterOptions,
}

pub struct ProjectionInput<'a> {
    pub scene: &'a dyn ProjectionScene,
    pub view: &'a OrthographicView,
    pub options: &'a ProjectionOptions,
}
```

`ProjectionInput` is a request envelope of borrowed references, not a duplicate
BIM database. The eventual projection function consumes this envelope and returns
the separately designed output type. No placeholder `ProjectedView` is defined
here. An implementation may also offer a generic entry point for static dispatch
without changing these data semantics.

## Scene lifetime and access

The scene must be frozen for the complete validation/projection call. Counts,
handles, buffers, attribution and revisions cannot change between passes. `Sync`
allows read access from worker threads; it does not by itself guarantee immutability.
The adapter must uphold the frozen-scene contract, including interior state.

Each table uses dense handles `0..count`. A lookup in that interval returns
`Some`; an out-of-range lookup returns `None`. Holes and unresolved references
are input errors, not an instruction to silently omit geometry. Reading these
views performs no file I/O, network I/O or geometry generation. Fallible loading
and materialization happen before the scene is supplied.

No iterator allocation or model-wide geometry copy is required by the interface.
Adapters may allocate small identity/range tables once. Zero-copy access applies
only when the source buffer layout is compatible; arbitrary interleaved buffers
may require adapter-owned conversion. A huge mesh may be split into several
mesh views when `u32` vertex indexing is insufficient.

Scene revision is a caller-supplied, nonempty token scoped to the logical scene.
It changes whenever any exposed geometry, placement, attribution or rule changes.
An unchanged token asserts unchanged exposed input; changed tokens need not
imply different geometry. Source revisions independently identify the evaluated
source versions, including unsaved edits. A composed IFCX source can use a
revision for the complete effective layer stack. No hashing scheme is mandated.
View and option changes are separate from scene revision. These tokens alone do
not define a complete generation cache key.

Participation and presentation are prepared for a particular request. Multiple
request-scoped adapter views can borrow the same immutable underlying model
buffers while exposing different batch rules. Such rule changes change the
exposed scene revision, not necessarily the source model revision. Reusing the
model for another view does not require copying or reevaluating its geometry.

## Identity and attribution

Persistent identities are exact `(scheme, value)` pairs with nonempty strings.
The adapter canonicalizes them. The core neither parses IFC GUIDs nor rewrites
IFCX paths. For example, an adapter may decode an IFC GlobalId into a canonical
lowercase hyphenated UUID and use scheme `uuid`; another scheme can retain an
IFCX path or an application's own stable ID. Equivalent spellings are not
automatically treated as equal across different schemes.

An object's durable key is `(source.identity, object.identity)`. Revisions are
not part of that key. The source identity names a persistent logical dataset;
a file path, file content hash or current table index is not a substitute. The
caller may persist a source UUID in its project. Independently edited copies
must be assigned separate source identities when they represent separate datasets.

Source identities are unique within the scene. Object identities are unique
within a source; material identities are separately unique within a source.
There is one object record per object key, potentially used by many batches.
Multiple objects can use the same mesh. This does not make them the same object.
There is no mandatory second occurrence UUID. Repeated placement of an entire
source model remains outside this initial contract; an adapter must not silently
give independently placed occurrences one undifferentiated source/object key.

`SnapshotLocal` explicitly represents current runtime IDs without a durable source
identity. A STEP entity number or renumbered runtime element handle belongs here
unless the adapter resolves its durable identity. The recommended default policy
is `RequirePersistentObjects`. That policy rejects participating objects without
persistent identities. `AllowSnapshotLocalObjects` is an explicit opt-in for
preview/legacy input and requires a diagnostic identifying affected objects.
Local identity is scoped to its source and this scene snapshot, never a promise
of continuity between snapshots. Sources themselves always need persistent IDs.

`part`, when present, identifies a subpart within its object. It is not a mesh,
batch or material handle. Several batches may share a part identity, and several
parts may use one material. Absence means no subpart identity is supplied.
`RequirePersistentObjects` does not require persistent material/part IDs: optional
or local material/part attribution must remain explicitly distinguishable from
durable attribution. No persistent face/edge identity is invented from triangle
indices. The need for an optional feature-identity channel will be examined with
the later output design and continuity examples.

A batch has one source object, optional part, optional material, placement and
set of rules. Split ranges when any of those differ. The same geometry can be
attributed to multiple objects by supplying separate batches; later output
deduplication must preserve contributors. This input proposal does not define
that output operation.

## Buffer layout and triangle ranges

Positions are tightly packed `x, y, z` scalars; length is divisible by three.
Indices are triangle-list vertex indices; length is divisible by three and each
index is less than the vertex count. All referenced values are finite.
`MeshRef` contains no ownership, source identity, normals, textures or CAD layers.
The core computes geometric normals from transformed triangle vertices.
Geometry is already evaluated, including supported opening subtraction and
other source-model operations. The core does not perform IFC representation
evaluation or apply opening volumes as boolean operations.

`triangles` is a half-open range of triangle ordinals, not index-buffer offsets.
For `a..b`, read `indices[3*a..3*b]`, checking multiplication/range overflow.
Empty ranges are allowed and contribute nothing. A mesh triangle can appear in
several batches intentionally, for example when geometry is reused with another
placement. Homogeneous per-object/per-material ranges avoid a mandatory copy of
the index buffer or a per-triangle virtual call.

For example, Suite element tuple `(17, 60, 36)` denotes 36 indices starting at
index offset 60, hence triangle range `20..32`. It borrows the entire layer's
vertex/index buffers and attributes this range to the object resolved from
runtime ID 17. If a material boundary occurs at triangle 25, expose `20..25` and
`25..32` with their respective materials; no geometry buffer split is necessary.

### Adjacency is independent of buffer partitioning

Adjacency is a geometric algorithm policy, not a consequence of where a buffer
or attribution range happens to end. For a fixed policy, changing only batch
boundaries, nonduplicating mesh partitioning or enumeration order must not create
or remove geometric edges. Welding uses scene positions after placement and the
edge-snap tolerance, not only shared vertex indices.

Source reinspection changes an earlier recommendation: both existing kernels
aggregate geometric edges across meshes/layers, not independently per source
object. The first extraction should preserve that scene-level aggregation as
its comparison baseline. Per-object contours are a possible later policy,
requiring explicit qualification; they are not silently imposed by this input
interface or by the presence of ObjectHandle. Record the selected adjacency and
duplicate-face policy in the generator semantic profile. Do not implement two
policies merely to provide a configuration switch in the initial extraction.

Repeated attribution of one exact input primitive must not accidentally multiply
its geometric incidence just because two batches reference it. Preserve all
attributions while processing that object/mesh-triangle/placement occurrence once.
Different source objects remain distinct occurrences even when they share one
mesh and placement; interning equal buffers must not change incidence semantics.
Separately supplied coincident facets are not automatically proven to be that
same primitive. The existing face-counting behavior for such duplicate/coincident
meshes is a required comparison case; a change to it is a named algorithm
improvement, not an undocumented effect of adapter conversion.

Material, part and style boundaries remain attributable even when they do not
create a geometric feature edge. Explicit seam groups supply the consumer's
additional join intent. They do not automatically reproduce every effect of
Suite's hatch-driven cut-boundary removal. Ambiguous winding/nonmanifold behavior
must be diagnosed and qualified for the selected profile, not described as an
automatic repair of defective meshes.

`F32` directly fits Suite and OCS. `F64` allows adapters to retain higher precision
geometry. Proposed calculation precision is `f64` after reading a vertex and
while applying placement/view transforms. This does not restore precision already
lost in an `f32` source. Existing kernels use `f32`; adopting these arithmetic
choices requires numerical regression qualification and is not a claim of
bit-for-bit equivalence. There is no silent fallback from unsupported `F64`
input to lower precision.

## Units and placement

Scene coordinates use a right-handed Cartesian frame, Z up, in metres. The
coordinate-system identity is opaque: the core performs no CRS/geographic
conversion. The caller has already aligned all sources into this frame.

For local mesh vertex `v`, placement produces scene point `p`:

```text
p[i] = translation_metres[i]
     + sum(linear[i][j] * (v[j] * metres_per_unit), j = 0..3)
external_point = scene.frame.origin_metres + p
```

`linear` is row-major and dimensionless. Translation is in scene metres and is
not multiplied by `metres_per_unit`. The scale is finite and positive; the
linear map is finite and nonsingular. Rotations, nonuniform scaling and mirrored
placements are allowed; perspective matrices are not. Recompute normals from
the resulting triangles, including mirrored winding, rather than trusting source
normals. Nonfinite transformed coordinates are errors.

`origin_metres` locates scene zero in the named external coordinate system. It
permits local coordinates near a large survey origin without first putting those
large numbers into `f32` buffers. It is a translation, not another per-batch
transform. View coordinates use the local scene frame; the external offset is
not added inside the geometric loops. An implementation may rebase again for
numerical work but must preserve the declared geometric meaning.

## Orthographic view request

`frame.origin_metres` is a point on the cut plane, in local scene metres.
`right`, `up` and `forward` are finite unit vectors, mutually orthogonal;
`right x up = -forward`. `forward` points from the cut into the viewed geometry.
For scene point `p`, let `q = p - frame.origin_metres`:

```text
u = dot(q, right)
v = dot(q, up)
d = dot(q, forward)
```

The cut plane is `d = 0`. Projection/occlusion geometry is clipped to the slab
`0 <= d <= depth_metres`; geometry at negative depth is outside the viewed side.
Triangle-plane intersection examines cut-enabled triangles crossing or touching
`d = 0`. Proposed coplanar policy: completely coplanar triangles add no cut
segment, while their geometric edges can participate in projection; on-plane
edges of noncoplanar triangles can contribute a cut segment. Degenerate triangles
contribute nothing and are diagnosed. Numerical classification thresholds must
be recorded by the eventual algorithm profile, not inferred from array order.

For a downward floor plan at `high`, use origin `[0, 0, high]`, right `[1, 0, 0]`,
up `[0, 1, 0]`, forward `[0, 0, -1]` and depth `high - low`. This corresponds to
the consumers' current `low/high` interpretation.

Depth must be finite and positive. The optional rectangular crop uses `(u, v)`
metres, with finite ordered bounds and positive area. Crop output and occlusion
work to that view rectangle without introducing projected edges along the crop
boundary. Intersecting faces still occlude inside the rectangle even when all
their original vertices lie outside it.

The frame can express sections, elevations and upward views, but the first
qualification target is the shared downward orthographic floor-plan slice.
Other modes must be explicitly supported or rejected, never silently interpreted
as a floor plan. Hidden-line output and closed cut-region output are not defined
in this input-only proposal.

## Participation, presentation and seam groups

| Flags | Meaning |
| --- | --- |
| `cut = true` | Eligible to contribute triangle-plane cut geometry. |
| `project = true` | Eligible to contribute projected feature edges. |
| `occlude = true` | Its faces can hide eligible projected geometry within the view slab. |
| All false | Excluded from this request's geometric computation. |

These flags are independent. An occluder can have no generated lines. Faint or
styled geometry still occludes unless its participation says otherwise. This
separates model visibility decisions from drawing appearance. The core does not
look up IFC categories or properties to determine flags.

Presentation is prepared by the caller for this request. `cut_style` and
`projected_style` are opaque, nonempty keys into caller-owned style definitions;
`None` means the consumer's default for that role. The core does not interpret
pen widths, colours, hatch patterns, drawing scales or CAD layers. `Tone` and
style keys must remain associated with their geometry through processing; their
precise output representation and overlapping-style precedence belong to the
next output design. They must not be used to disable geometric occlusion.

`SeamGroup` is a scene-local declaration that batches are eligible for internal
seam suppression. Different materials or incompatible presentations must not be
placed in one group by the adapter. An equal group is not permission to remove
all shared edges: only the common eligible coplanar interior seam is suppressed;
outer contours and actual creases remain. Batches without a group are not joined.
The consumer evaluates whether its elements belong together, including its
material/view rules. The core carries out geometric seam suppression.

## Validation and initial numerical settings

Validation occurs before expensive projection. Invalid handles, buffer layouts,
identities required by policy, transforms, frames, options or coordinates are
fatal input errors. Referenced missing buffers are never quietly skipped.
Degenerate finite triangles may be excluded with diagnostics. Explicitly unused
objects/materials/meshes need not satisfy participating-object identity policy,
but dense lookup and referential-integrity rules still apply. Diagnostics and
their concrete Rust representation will be specified with the output/report API.

`edge_snap_metres` and `min_segment_metres` must be finite and positive;
`crease_angle_radians` is finite and strictly between zero and pi. The proposed
starting values are `1e-4`, `1e-4` and 20 degrees in radians, respectively.
These are geometric thresholds, not a guarantee of absolute output accuracy.

For depth raster options, `long_side_pixels > 0`, `min_pixel_metres > 0`, and
both bias values are finite and nonnegative. Proposed starting values preserve
the inspected visibility settings: 2048 pixels along the long extent, `1e-4`
metres minimum pixel size, and depth slack `0.02 + 4 * pixel_size` metres. The
pixel grid is computed from the effective bounded view extent; allocation
overflow or resource limits must fail explicitly. Visibility is approximate,
not an exact analytic hidden-line guarantee.

Implementation must inventory any remaining hardcoded geometric thresholds in
the extracted path. They must be documented/versioned as part of the algorithm
profile or promoted to options where needed. These three tolerance fields do
not claim to configure every threshold in Suite's broader drawing functionality.
Welded fill loops, hatch rules, terrain closure and join tolerances for later
paths must be qualified when those paths are extracted.

## Mapping existing consumers

| Input concept | Suite adapter | OCS adapter |
| --- | --- | --- |
| Mesh buffer | Borrow a layer's `positions` and `indices` | Borrow each existing mesh's buffers |
| Object range | Convert `(id, first_index, count)` to triangle ranges; subdivide at material/rule boundaries | Normally one full-mesh batch with its source object |
| Durable object ID | Resolve runtime ID through the source mapping and retained GlobalId/IFCX path | Resolve `express_id` through `PlanModel.sources`; do not present the STEP number as durable |
| Placement | Identity/metre placement for buffers already expressed in the common scene frame | Identity/metre placement for the already anchored metre buffers |
| Scene origin | Expose the common model anchor and aligned frame, avoiding double application of source placement | Expose `PlanModel.anchor` as the external origin |
| Participation/style | Prepare equivalents of `Shown` and view-specific classification | Prepare selected physical geometry; retain existing exclusion decisions in the adapter |
| Material/seams | Resolve material parts and existing joined-piece decisions into ranges and groups | Material/group attribution may initially be absent |

The buffers can remain borrowed even when metadata ranges must be prepared.
Neither consumer must replace its runtime model with this API's storage model.
Suite also permits triangles outside all element ranges and entire layers with
no element records. Adapters must include those ranges, for example through
explicitly SnapshotLocal layer-scoped objects in the permissive identity mode;
they must not drop geometry to satisfy a durable-ID requirement. The strict mode
rejects participating identity-limited objects rather than disguising them.
Suite's `part_at` returns a material-table index, not a durable part identity.
Map it to material attribution; `part` remains absent/local unless a genuine
subpart identity is available. Likewise qualify the identity meaning of IFCX
`Path` properties rather than declaring every display-tree path persistent.
Suite's multiple original source origins require reconciliation with its common
display frame; they must not be treated as independent offsets on already
combined layer coordinates.
If the current combined display scene does not share one true geographic frame,
name a project/display coordinate system instead of falsely labeling its single
origin as every source's original georeference. Geographic reconciliation remains
the caller's responsibility.

Not every Suite drawing feature belongs to the first shared slice. Keep existing
section/ceiling/structural paths in place until their behavior is qualified.
Suite may continue to perform hatching, symbol substitution, reinforcement marks
and axis additions around the shared projection call. Its existing hatch pass
also removes some joined cut boundaries; that behavior must be audited with the
later output/integration design, not assumed to be presentation-only.
OCS continues to own CAD line creation, units for CAD documents, XDATA and XREF
updates. Extraction still requires the separate source-license/provenance
agreement identified in the README; this proposal imports no implementation.

## Decisions proposed for review

The following are design recommendations, not previously approved user choices:

1. Dense typed scene-local handles plus namespaced persistent identity strings.
2. Strict object identity by default, with explicit snapshot-local preview input.
3. Flat borrowed `f32`/`f64` position buffers and `u32` indices; ranges per object,
   part, material and rule combination.
4. Metre-based local scene coordinates, an external origin, and `f64` transform
   and calculation semantics.
5. Independent cut/project/occlude flags; opaque style keys and seam groups
   supplied by the consumer.
6. A general orthographic frame, with downward floor plans qualified first.

For compatibility, start edge extraction from the inspected scene-level behavior.
Per-object adjacency and revised coincident-face handling are separate potential
improvements. See the [consumer audit](2026-12-01-projection-consumer-compatibility.md)
for why they cannot be treated as routine data-adapter work.

Implementation details left to the builder after design approval include derives,
validated constructors, internal indexing/caches, static-dispatch convenience,
allocation strategies and adapter table construction. No external math/UUID
dependency or minimum Rust version is selected by this proposal.

## Next design step

The companion [ProjectedView proposal](2026-12-01-projected-view-design.md) defines
owned results and the diagnostic/report boundary. Its request wrapper carries
result/view/recipe identities and an explicit evidence-retention choice without
changing `ProjectionScene`. Direct source attribution is always retained;
pre-visibility supports and interval links are optional and need not be supported
in the initial implementation. No concrete analytic-curve API is added now.
The [manual continuity examples](2026-12-01-projected-view-continuity-examples.md)
inspect whether enough attribution survives to support correspondence, including
the limits of absent durable internal feature identities. Do not freeze or
implement the public API before the joint input/output review. Correspondence
matching and automated continuity tests remain unimplemented.
