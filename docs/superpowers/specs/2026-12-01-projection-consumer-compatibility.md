# Projection input and output compatibility with existing consumers

Status: source-based design audit, 1 December 2026. This assesses the revised
[input contract](2026-12-01-projection-input-design.md) and
[output contract](2026-12-01-projected-view-design.md): direct attribution and
visible straight segments by default, optional derivation evidence, and curves
as a future direction. No consumer integration, generator build, runtime
comparison, benchmark or continuity algorithm was executed.

## Conclusion

The buffer/range boundary fits both existing projection implementations. Neither
application needs a replacement BIM runtime or a comprehensive IFC/IFCX model in
the shared core. The lighter output is close to OCS's current sourced line result
and provides a useful extension of Suite's mostly coordinate-only line lists.

This is not a drop-in replacement for either application's complete workflow.
OCS still needs source-scope mapping and its CAD/XREF adaptation. Suite additionally
couples cutting to material fill loops, hatch-driven boundary removal, phase/view
styles and several other view modes. Replacing Suite's whole Cut with the initial
line-only ProjectedView would lose behavior. Adopt only a bounded, qualified slice.

The comparison also corrects the earlier proposed per-object adjacency default:
start extraction with the existing scene-level geometric aggregation. Treat
per-object contours, revised duplicate-facet rules and precision changes as
explicitly qualified changes, rather than consequences of the input adapter.

## Inspected source versions

The remote main heads resolved during this audit were:

- Suite: `50bae3d24f4df55fe47ed739ac4cf4d2c826fa96`, version 2026.49.1 merge.
- OCS: `f50150bf4bda58d18b9e7376ae480d23ede67721`.

OCS main advanced since the earlier design inspection. The fetched bodies of
`ifc_plan/mod.rs` and `ifc_plan/section.rs` were identical to the earlier
`901c87daa145cd9bd584eb187f0c184343c7b6ea` inspection. References below are pinned
to the audited commits. This statement concerns those files, not all OCS changes.

## Input boundary

| Concern | Existing implementation evidence | Assessment and required adaptation |
| --- | --- | --- |
| Buffer layout | Suite Layer uses flat f32 positions/u32 indices; OCS Mesh does the same | Direct borrowing fits; prepare small index/identity/range tables rather than a second geometry database. |
| Element ranges | Suite stores `(id, first_index, index_count)`; OCS has a source ID per mesh | Convert Suite index offsets/counts to triangle ordinals; subdivide at material/rule boundaries. OCS normally exposes one full-mesh batch. |
| Unattributed geometry | Suite allows no element or an uncovered triangle range | Preserve it with explicit local attribution when permitted; strict persistent-ID mode may reject it, never silently drop it. |
| Source identity | Runtime IDs are u64/u32; OCS separately retains optional GlobalId | Resolve persistent identity once outside the triangle loop. Runtime/STEP IDs are not durable IDs. |
| Material parts | Suite part_at returns a material-table index | Supply MaterialHandle; do not falsely present that index as a durable part identity. |
| Placement and units | Both IFC paths already place/rebase metre buffers | Usually identity per-batch placement and an explicit scene origin. Do not apply transforms or units twice. |
| Visibility/style | Suite Shown callbacks classify layers/triangles; OCS prefilters IFC helper types | Prepare participation/style batches from application rules. Existing shown geometry generally maps to all three participation flags on. |
| Frozen access | Suite CutJob holds Arc<Model>; OCS XREF caches PlanModel snapshots | Existing snapshot ownership is compatible with a frozen read interface. Metadata views must remain coherent for every pass. |

Evidence: [Suite Layer](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/model.rs#L13),
[element ranges](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/model.rs#L146),
[material-part lookup](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/model.rs#L431),
[OCS Mesh/PlanModel](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/mod.rs#L33),
[OCS load/placement](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/mod.rs#L139).

Suite's IFC loader stores GlobalId in properties; its IFCX loader parses the
shared `ifcx-core` document representation but composes/extracts its own scene.
It stores a Path property for the drawn element tree. The adapter must qualify
whether that path is a durable source identity; a display hierarchy path is not
automatically an authored immutable ID. Other formats can provide their own
namespaced identities without making the core depend on their parsers.
[IFC properties](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/loaders/ifc.rs#L144),
[IFCX loader boundary](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/loaders/ifcx.rs#L20),
[IFCX properties](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/loaders/ifcx.rs#L328).

Both applications need an explicit persistent logical-dataset scope. A basename,
file revision hash or IfcProject ID does not by itself establish the contract's
source identity for every multi-file project. The caller must persist/resolve
that scope. Strict identity mode is a deliberate stronger requirement than
legacy paths accepting missing GlobalId; use the explicit local-identity mode
for qualified preview/legacy cases instead of fabricating persistence.

Suite's Origin maps display coordinates using `world = display - shift + anchor`.
After combination the buffers are already aligned in the display scene. Choose
one correct project coordinate system for the shared scene. If original sources
do not actually share a geographic frame, do not claim a single survey origin
restores every source's original world coordinates. This is adapter/project
alignment work, not a reason to require a complete BIM model in the core.
[Suite Origin](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/model.rs#L238).

## Geometry reuse and differences that need qualification

Cut-plane intersections, feature-edge extraction, slab clipping and depth-raster
visibility are reusable mathematical stages. Existing code reads concrete
Model/Mesh storage inside its loops; replace that access with borrowed batch
views and carry attribution instead of discarding it. This is a focused refactor,
not evidence that every loop can be copied unchanged.
[Suite plan entry](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/drawing.rs#L133),
[OCS plan entry](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/section.rs#L22).

| Difference | Why it matters | First-extraction treatment |
| --- | --- | --- |
| Adjacency across meshes/layers | Both kernels build one geometric edge map; per-object maps can expose edges previously suppressed | Preserve scene-level baseline, document profile; evaluate per-object policy separately. |
| Coincident/duplicate facets | Face counts can change boundary/crease classification | Do not accidentally change counts by batching, interning or repeated attribution; include source-overlap cases in comparison. |
| f64 arithmetic | Existing kernels use f32; promoting arithmetic can move snapped edges/pixels | f64 transform/calculation semantics remain proposed, but require numerical qualification. No bitwise equivalence or free speedup is claimed. |
| Independent occlusion participation | Existing shown triangles typically supply both edges and occluding faces | Preserve that mapping initially; occluder-only geometry is a qualified extension. |
| Cropping and raster extent | Raster resolution/bias depend on the effective extent | Moving crop upstream or changing extent is not automatically neutral. Preserve/identify the numerical profile. |
| Source-aware overlap splitting | OCS consolidates exact endpoint matches, not all partial overlaps | Correct contributor intervals require real splitting work even with derivations disabled. |
| Cut/projected precedence | OCS exact-match deduplication uses endpoint keys without a role key | Core retains both roles; the OCS adapter needs an explicit compatibility display/materialization precedence. |

Evidence: [Suite edge map](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/drawing.rs#L413),
[OCS edge map](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/section.rs#L87),
[Suite visibility](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/drawing.rs#L824),
[OCS visibility](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/section.rs#L192),
[OCS drawing deduplication](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/mod.rs#L233).

The interface can express a general orthographic frame, but first qualification
is a downward floor plan. Existing section, ceiling, structural and 3D hidden-line
functions are not implied to be covered by that first slice. Unsupported modes
fail explicitly rather than quietly returning floor-plan semantics.

## Output fit and consumer-specific work

### Open CAD Studio

`SourceSegment { points, sources }` already resembles the default output. Replace
STEP-ID-only source lists with references into the result's attributed source
tables; emit cut/projected groups as role-tagged DrawingSegments. No retained
derivation archive is necessary to create editable CAD lines or source XDATA.
Classification into boundary/crease kinds can be carried from feature extraction;
it must not be guessed from an already flattened final 2D line.
[OCS SourceSegment](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/section.rs#L9).

OCS still owns metre-to-millimetre conversion, positioning in CAD Modelspace,
flattening drawing Z, layer selection including terrain, XDATA limits and source
file/project metadata. Core u/v or optional support depth are not already CAD
world coordinates. Terrain classification can be prepared from the retained
source model's IFC type; no general IFC property-query API is needed in the core.
[OCS CAD materialization](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/ifc_plan/mod.rs#L285).

Its XREF slice path already has a consumer-owned keying policy: GlobalId sets,
view project/storey/cut/depth, group-relative quantized geometry and layer are
hashed into keys. Moving an unchanged relative group can preserve those keys,
while modifying the group's shape can invalidate several line keys. Invalid or
ambiguous GlobalIds are excluded from that stable-key path. This is useful
existing behavior, not a general split/merge correspondence algorithm. Preserve
or explicitly migrate it in OCS; do not replace it with output array indices or
require core derivations just to keep it working.
[OCS XREF key generation](https://github.com/HakanSeven12/OpenCADStudio/blob/f50150bf4bda58d18b9e7376ae480d23ede67721/crates/ocs_io/src/io/xref/ifc_slice.rs#L249).

Core Complete/empty output is deliberately valid, whereas current `drawing_lines`
returns an error when no lines remain. OCS can keep that user-facing command
policy in its adapter; a shared result should still distinguish empty projection
from failure. Role-separated output or finer segmentation may change existing
XREF group hashes, so adoption requires a documented key/profile migration review.

### Open BIM Suite

Its Cut separates cut/projected/hidden/faint/inked line lists and also contains
Fill loops keyed by element/material. The default output maps well to the line
roles and prepared presentation groups, adding source attribution to each
contribution. It does not contain Fill regions or all of Cut's other modes.
[Suite Cut and Fill](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/drawing.rs#L11).

`CutJob` already prepares view-specific exclusions, replacement symbols, halftone,
custom pens and joined pieces, selects the cut mode, hatches the result, then adds
reinforcement signs/axes. Its job scheduling and cache can remain application-owned.
Opaque style keys can refer to prepared Ink definitions; the generic core need
not own drawing standards, paper pen widths or an IFC property database.
[Suite CutJob](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/app/precut.rs#L21).

There are two important coupling points:

1. `hatch_with` also calls `drawing::join`, removing shared cut boundaries according
   to material patterns/joins. It is not presentation-only. Projected seam groups
   and hatch-driven cut-boundary removal are related but not identical policies.
2. Halftone/ink separation tests whether a line belongs exclusively to a styled
   group. Returning all contributor styles and a conflict is more explicit, but
   the Suite adapter must preserve or deliberately revise its existing precedence.

Evidence: [hatching and cut join](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/hatching.rs#L23),
[projected seam groups](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/hatching.rs#L46),
[ink separation](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/drawing.rs#L172).

Keep Suite's region/hatch paths until an explicit integration provides the same
information. A bounded line-stage adoption can coexist with local fill generation,
but duplicate cutting work and boundary-removal ownership must be assessed, not
assumed cheap. Better reuse of internal tagged intersections can be considered
at extraction time without prematurely adding public region/curve APIs. Any
consumer postprocessor that trims/joins sourced segments must propagate their
attribution too. Otherwise the provenance guarantee ends at the shared boundary.

Suite's Drawing2d is a later presentation/export stage, combining linework,
polygons, dimensions and text. Adapting only there would miss information already
discarded upstream. Integrate near cut generation, not by reconstructing source
meaning from flattened Drawing2d linework.
[Suite drawing composition](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/50bae3d24f4df55fe47ed739ac4cf4d2c826fa96/src/drawing2d.rs#L561).

## Foundation for subsequent increments

| Increment | What the revised design already provides | What still has to be designed/qualified |
| --- | --- | --- |
| Another IFC/IFCX/runtime reader | Neutral buffers, placements and source scopes | Reader/evaluation/composition adapter and identity fidelity; no new projection-side full BIM model. |
| Faster visibility/spatial acceleration | Bulk buffer access, frozen scene and separate participation | Acceleration, numerical behavior and measured resource impact; no per-point virtual API is imposed. |
| Better silhouettes/duplicate handling | Source attribution and explicit semantic profiles | Geometric algorithm improvements and regressions, including visibility under occluders. |
| Sections/upward/structural views | General frame/depth and prepared view rules | Mode-specific semantics, hidden-line output and regions; existing functions remain until qualified. |
| Material cut regions and hatches | Material attribution and consumer-owned style catalogs | Region loops/holes, boundary joins and CAD hatch mapping. Derivations are not a substitute for regions. |
| Analytic curves | Source/role concepts and optional evidence can be reused | Source-supported analytic geometry, curve evaluation/parameters, clipping/depth and adapter support. No concrete curve API now. |
| Drawing continuity | Always-present source keys/context, optional extra evidence | Matching, stable feature guarantees, split/merge edit policy and CAD anchoring. |

The triangle-only input also excludes Suite Layer.lines and loader-specific
annotations/symbols from the shared kernel. Those remain consumer additions.
Analytic output cannot recover information discarded by a triangle-only input;
future analytic support needs a justified input extension, not only a different
output enum. This is a documented boundary rather than a claim of free extension.

## Adoption and measurement gates

These are requirements for a later implementation plan, not checks executed by
this audit:

1. Use the same frozen inputs and explicit profiles in shared/consumer comparison.
   Cover intersections, touching objects, duplicate/coincident faces, partial
   overlap, material/rule changes, large coordinates and missing identities.
2. Confirm that shared-floor-plan line behavior and occlusion match the agreed
   baseline, or enumerate intended differences. Keep cut/project roles and exact
   contributor intervals even where display precedence hides duplicate strokes.
3. Qualify OCS units/layers/source XDATA and XREF keys, and Suite cut fills,
   hatch/joins/styles around the adopted slice. No regression in untouched modes
   is implied merely by passing a small line fixture.
4. First implement the default visible-output path. Unsupported optional evidence
   fails explicitly. If evidence is later implemented, compare identical visible
   geometry/attribution between modes, and measure retained/peak memory, run time
   and support/segment/link counts. No guessed constant overhead factor suffices.
5. Consumers pin the reviewed shared revision, keep application models/caches and
   coordinate source-license/provenance obligations before code extraction.

Source inspection supports proceeding with the revised boundary. It does not
establish runtime parity, a migration duration, performance or memory savings.
