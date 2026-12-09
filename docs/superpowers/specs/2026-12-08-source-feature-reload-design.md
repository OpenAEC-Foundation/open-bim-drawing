# Source-feature correspondence and explicit IFC reload policy

Status: implementation authorized 8 December 2026 after interactive UI review.
This extends the agreed bounded comparison work; it does not claim the new
matching or UI is implemented. OCS draft #4380 is the single consumer delivery.
New OCS commits stay local until the user's compiled-viewer acceptance.

## Accepted product behavior

- XRELOAD keeps the selected method. A legacy reference without a saved choice
  is left unchanged, with a message directing the user to External References.
  Other references continue independently. Ordinary open never upgrades it.
- Only External References offers the one-time old/current method selection and
  Apply and Reload. Persist the choice per logical reference in DWG/DXF, in the
  same undo transaction as the successful reload; cancel/failure saves no choice.
- New/current references use the current generator. Existing frozen v1/v2 routes
  remain, but this is not an algorithm archive per future release. V1 is not
  silently promoted by the v2 transition.
- Usable generated geometry may be applied despite preparation warnings. Preserve
  proven bindings; retain uncertain dimension references as unresolved, including
  their source scope, last displayed geometry and values. Never guess a nearby
  replacement or reactivate retired keys. Unusable output keeps accepted state.
- Source warnings appear before applying. Keep the visible warning short and
  concrete, and use the existing Details area for producer, diagnostic and any
  known affected objects. Count distinct dimensions separately from anchor points.
- Reuse ANNOMONITOR and DIMREASSOCIATE. Add Show affected dimensions using normal
  CAD selection/highlighting; do not build a new graphical correspondence editor.
- Command area: messages only. Ordinary current-method source updates do not ask
  the legacy-method question again. No upgrade preview popup for lost anchors.
- Preserve host placement/scale/rotation, independent drawing content, valid
  associations to other references, unload state and atomic undo/redo.

## Bounded feature evidence

The current snapshots contain world-space visible strokes, not stable physical
features. Source identity alone, nearest-neighbour matching and bounding-box
normalization of arbitrary objects do not justify deformation correspondence.
Keep the existing unchanged-visible-line/1 API and strict behavior intact.

Add an opt-in, format-neutral object feature snapshot with an explicit producer
stamp. Evidence records source/object occurrence, world bounds, source orientation
and a translation-invariant digest of the complete evaluated triangle geometry.
Missing or unqualified evidence cannot acquire a feature match.

Support two first policies:

1. Planar translation with unchanged evaluated shape, orientation, full contributor
   attribution and view context. Match whole strokes under the certified object
   translation, mutually uniquely; clipped/split/ambiguous strokes remain unmatched.
2. Axis-aligned rectangular-prism deformation. The producer must prove the whole
   object's mesh is a complete simple box, without holes or multiple components.
   Only full box-perimeter strokes with unchanged contributor/kind/role and source
   orientation qualify. Corresponding bounded faces and endpoint orientation then
   follow changed bounds; this supports extension/shortening, not arbitrary shapes.

The feature producer verifies geometry; it must not classify an L, a wall with
an opening, an open shell, duplicate deliveries or a nearly rectangular object
as a box merely because it has bounds. Orientation changes, unknown placement,
depth changes, ambiguous IDs and uncertain materialization refuse the new rules.
END/MID anchors remain the only automatically supported OCS anchor semantics.
Do not silently expand nearest/intersection/other osnaps.

Persist evidence in an explicitly versioned consumer packet. Read supported old
packets with no invented evidence: they can retain unchanged strokes but cannot
follow changed features on their first evidence-less reload. Legacy bootstrap
recovers only keys reproducible from the current source, not historical geometry.

## Warning and failure handling

Separate structural corruption, unusable geometry and uncertain reuse. Corrupt
saved packets, unsupported critical contracts and stale targets still fail closed.
Unlocalized preparation uncertainty yields no automatic reuse, but does not stop
a usable, explicitly regenerated drawing. Retain the actual qualification in the
new baseline so a later reload cannot silently certify it. Localize exclusions
only where diagnostics establish complete affected-object coverage; otherwise
retain the global uncertainty. Never label uncertain geometry qualified to pass
the old comparer. Benign informational diagnostics are not reuse failures.

## Verification and publication

Focused core/IFC producer/adapter tests precede any OCS app build. Qualify translation,
extension, reversal, changed source, symmetry, openings, missing evidence, mesh
defects, warning scopes, old packets, save/reopen, stale target, mixed references
and undo. Include a hatch using XREF geometry as a separate regression boundary.

After those pass, integrate one frozen current upstream OCS baseline and pins;
qualify focused native actual-host behavior before one necessary complete web
candidate. Preserve the accepted b098 app and preview while compiling. Verify
real typed commands, overview actions, markers, selection, DIMREASSOCIATE and
DWG/DXF reopen/reload in the background. Provide the compiled viewer for user
review; keep PR draft and do not push new OCS commits before that acceptance.
