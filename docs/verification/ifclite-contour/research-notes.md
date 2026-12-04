# IfcSheet source inspection, storage and user feedback

Inspected on 4 December 2026. This is research, not an executed contour
experiment, end-to-end export test or migration qualification.

## Source comparison

The fixed source snapshot is
[BIMvoice/ifc-sheet 005617e2](https://github.com/BIMvoice/ifc-sheet/tree/005617e2c6a82d5dc97421873c850867af18600b).
Its drawing generator orchestrates triangle cutting, cut-polygon reconstruction,
profile/mesh outline candidates, raster visibility, cut-face suppression and
within-owner line merging. The selected source and tests were read, not run.
The executable target for our experiment remains our dependency IFClite 30.0.0,
whose public Rust outline helper was confirmed locally. The fork's helper has
different filtering details; no version-number or quality equivalence is assumed.

Important constraints are tracked in issues #1–#3 and #7–#12: area footprints
versus cut regions, missing per-point depth, homogeneous object scopes,
multi-contributor attribution, clip/cap ambiguity and conservative treatment of
invalid/partial geometry. The experiment is specified in
[the design](../../superpowers/specs/2026-12-04-ifclite-contour-evaluation-design.md)
and [the plan](../../superpowers/plans/2026-12-04-ifclite-contour-evaluation.md).

## Storage and export

[format.ts](https://github.com/BIMvoice/ifc-sheet/blob/005617e2c6a82d5dc97421873c850867af18600b/apps/viewer/src/project/package/format.ts)
defines `.bvproj` as a package containing a manifest and separate JSON records
for the document, views, sheets, per-view/sheet drafts, standards and catalogs.
Native models are embedded IFC files; linked models retain source references.
[project-save.ts](https://github.com/BIMvoice/ifc-sheet/blob/005617e2c6a82d5dc97421873c850867af18600b/apps/viewer/src/project/package/project-save.ts)
collects the actual bytes and references, and package-zip.ts writes ZIP. Drawings
are not serialized as IFC drawing entities inside those embedded model files.
The manifest tracks hashes/sizes. An external model link still requires its
source; the package is not necessarily fully self-contained.

The application README advertises PDF/SVG/DXF view/sheet export (app DXF R2000)
and modified-IFC export for permitted property edits. Do not confuse that with
the lower-level drawing-2d R12 writer or claim exported files retain project
editability and IFC anchors. No export roundtrip was tested in this research.

## Drawing JSON versus IFCCAD

[DraftEntity](https://github.com/BIMvoice/ifc-sheet/blob/005617e2c6a82d5dc97421873c850867af18600b/packages/ifcsheet/src/draft-types.ts)
contains id, viewId, layerId, a shape union and free parameters. Shapes include
lines, polylines, circles/arcs, text/leaders, dimensions, symbols and hatches.
View drafts use drawing-plane coordinates; paper-space conventions need their
own context. The entity does not alone describe the full model-to-view frame.
IFC dimension anchors are encoded in parameters and interpreted by app logic.

The local IFCCAD README describes a typed, application-independent CAD drawing
profile on IFCX, with JSON and CBOR encodings, blocks, Model/Paper ownership,
viewports, styles and validation. Thus JSON is not the differentiator. Mapping
basic geometry is plausible but must qualify coordinate/owner/style conversion
and custom IFC links. Project state, update logic and semantic anchors are not
automatically lossless merely because both can encode a dimension. No converter
was designed or implemented here; IFCCAD remains experimental.

## Public feedback: evidence and limits

The available independent feedback is a small sample, concentrated in an
[OSArch discussion](https://community.osarch.org/discussion/3853/ifcsheet-what-came-out-of-the-live-drawing-discussion)
and reports by an active tester. It is not a representative user survey. The
forum contains enthusiasm for a Bonsai companion, questions about persistence,
custom assets and model updates, and one report of a large model not fitting
the available sheet scales. The author acknowledged that scale problem; do not
present the historical limit as a verified current defect. Later documentation
advertises broader scales and project packages.

Direct GitHub reports (status checked on 4 December):

| Report | User evidence | Current issue status |
| --- | --- | --- |
| [#922](https://github.com/BIMvoice/ifc-sheet/issues/922) | Enthusiastic first use; asks how IFC edits sync | Closed |
| [#925](https://github.com/BIMvoice/ifc-sheet/issues/925) | Initial dimension placement is easy; asks for snapping when editing | Closed |
| [#933](https://github.com/BIMvoice/ifc-sheet/issues/933) | Wants view isolation through IFC spatial containers | Closed |
| [#924](https://github.com/BIMvoice/ifc-sheet/issues/924) | Wants office-specific door/window tag shapes | Closed |
| [#960](https://github.com/BIMvoice/ifc-sheet/issues/960) | Finds category visibility convenient; asks to include coverings | Closed |
| [#1027](https://github.com/BIMvoice/ifc-sheet/issues/1027) | Wants standards/layers more accessible in the UI | Open |
| [#1028](https://github.com/BIMvoice/ifc-sheet/issues/1028) | Tags worked after reload; leader-arrow behavior still questioned | Open |

Closed status does not independently verify the fix or prove its presence in a
particular deployed build. No inaccessible YouTube comment section was used as
evidence. Generic automated repository-summary sites were excluded from user
sentiment evidence.

Our inference: convenience includes model updates, reliable annotations and
predictable output, beyond merely generating lines. Most UI/standards/sheet
requests belong to OCS or another consumer. Source identity, geometric quality,
coverage and continuity evidence remain relevant to the projection library.

## Retention and work audit

This documentation uses the existing first-floor-plan worktree on the new
codex/ifclite-contour-evaluation-plan branch, based on main 8d8dea3. The separate
codex/ocs-migration-verification branch/PR #6 retains its unique final test
evidence. The root docs/projection-input-design branch has two unique commits
and stays untouched. OCS codex/use-open-bim-drawing at 0e7faabcd and its fork
branch serve open PR #4146; the local prototype b81c9602d still belongs to the
accepted viewer. Existing source/targets/receipts are retained for review; no
new build, cache, source checkout or full model download was required.

The own obsolete codex/ocs-projection-preview ref at c7c3b27 was removed locally
and remotely after verifying its complete ancestry in main, merged PR #5, no
registered worktree and no active manifest/lock/script branch pin. Both removals
were verified. The ebd7900 OCS commit pin remains reachable from main; no source,
cache or worktree was deleted. Other owners' active/unique work remains untouched.

## Related consumer workflow: editable generated views

A future consumer may materialize ordinary editable CAD entities while retaining
a source/view association. This is a third workflow beside static import and
XREF, not a third projection engine. Reload needs previous generated state,
current edited state and new generated state; presentation overrides and detached
geometry need explicit ownership/conflict rules. Source attribution and later
correspondence can help, but do not by themselves implement merge of local CAD
edits. This is a design observation, not an implemented feature or a required
extension of the contour experiment. The separate workflow issue is
[#14](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/14); #7 keeps
only generic correspondence and a cross-reference. The proposed CAD realization
is ordinary host entities in a logical managed-view group, not an XREF. Updating
that group is a consumer action separate from XRELOAD and ordinary display REGEN.

## Relation to Open BIM Suite's drawing functionality

The earlier frozen reference is 50bae3d. Current Suite source was additionally
inspected at 957c376ca847b4300e6cbe4eec1c3e2405a856fe (3 December). Its drawing
code has moved into suite-domain; this was a read-only inspection, no Suite
build or new parity run.

| Suite capability | Relation to current kernel/issues |
| --- | --- |
| plan_at: cuts and visible edges below the plane | Basic current kernel slice, with different attributed output |
| section_at and view_at: vertical sections/elevation-style views and directional projection | No dedicated complete orientation/crop implementation issue yet; #10 does not add it |
| ceiling_at: upward/reflected ceiling plans | Another orientation/application recipe gap, not implemented by silhouette detection |
| structural_at: visible and covered lines, covered output kept separately | #12 qualifies visibility, but explicit hidden-line output/modes still need design |
| Fill records with material parts and loops | #11 supplies the missing region contract/qualification |
| hatch_with applies material/standard rules and calls join | #9 plus #11; choosing hatch standards remains consumer/presentation work |
| join removes shared cut interfaces while retaining separate fills | Explicit architectural policy under #9, not generic duplicate-line deletion |
| faint/inked output and element filters | Tone/style keys and participation exist in our contract; Suite adapter/policy parity still needs qualification |
| terrain section closure, reinforcement marks, door/window symbols, grids/levels | Specific geometry/rule or consumer-overlay follow-ups, not all covered by current issues |
| sheets, dimensions, text, scales and CAD/PDF/SVG export | Application/document/presentation responsibilities, not reasons to put a CAD app in the kernel |

Sources: [Suite cut implementation](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/957c376ca847b4300e6cbe4eec1c3e2405a856fe/crates/suite-domain/src/drawing/cut.rs),
[hatching and joining](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/957c376ca847b4300e6cbe4eec1c3e2405a856fe/crates/suite-domain/src/drawing/hatching.rs),
[app orchestration](https://github.com/OpenAEC-Foundation/open-bim-suite/blob/957c376ca847b4300e6cbe4eec1c3e2405a856fe/src/app/common/precut.rs)
and the README of that revision.

Thus #9/#11 cover an important existing Suite gap, while #1–#3/#8/#10/#12
also improve/qualify quality rather than simply catch up. #7/#14 are separate
continuity/editing goals, not established Suite parity requirements. The issue
set is not yet a complete plan to replace every Suite drawing path. A future
Suite integration must qualify geometry parity separately from app features.
