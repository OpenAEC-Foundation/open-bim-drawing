# Bounded visible-line comparison and OCS XREF transition

Status: agreed direction expanded into a concrete implementation proposal,
7 December 2026. **No comparer, saved snapshot or migration described here has
been implemented or qualified.** This is the first delivery within [#7](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/7),
before the production adjacency change in [#1](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/1).

## Purpose and scope

OCS must retain an unchanged generated stroke's XREF source handle when another
stroke is added to the same IFC object. Compare the last accepted visible
drawing with a new one, then let OCS reuse qualified handles. The same mechanism
works when the IFC revision changes, the projection algorithm changes, or both.

This establishes continuity of **visible drawing strokes**, not persistent
physical IFC edges, faces or arbitrary dimension features. Equal source IDs and
equal UV geometry cannot distinguish two physical supports at different depths
inside one object. No retained support/depth evidence is available in the
current production `EvidenceMode::None`. Do not advertise physical feature
tracking or resolve support-dependent attachments from this comparison.

The first slice handles only unique one-to-one, unchanged whole visible lines.
It does not follow movement, extension, splitting, merging, changed contributors,
changed cut planes, hidden/reappearing lines or independently moved view frames.
It does not implement optional derivations, #1, editable generated views (#14),
or a Suite integration. Those remain separate work.

## Source observations

- Core baseline: `3d71b50a3c58a2ffe0b499befbc9000cd8edc352`.
  `ProjectedView` owns visible segments, contributor tables, generation context
  and coverage; its indices and invocation IDs are not persistent line keys.
- Inspected OCS adoption checkout: `0e7faabcd4aad019db0a32d39609c2e0933908ff`.
  [OCS #4146](https://github.com/HakanSeven12/OpenCADStudio/pull/4146) is merged
  (GitHub state checked on 7 December); the user reports the released app works.
- In `crates/ocs_io/src/io/xref/ifc_slice.rs`, eligible v2 keys include the
  normalized geometry/layers of the **entire contributor-ID group**. The
  default-branch file was checked again on 7 December; blob
  `fdb7d0b9eed76023b92d83f2bb0c43da5856d8e0` retains this calculation.
- OCS `io/xref.rs::merged_copies` is session-only. Saved dimension paths retain
  source handles, but saved files do not guarantee retention of the old XREF
  line geometry. Reopening therefore requires a persisted comparison snapshot.
- At the inspected adoption revision, `ifc_plan/shared_projection.rs` converts
  to millimetres and applies CAD-level exact-endpoint cut precedence/contributor
  union. The comparison must represent the final displayed strokes, not assume
  every core segment maps to one CAD entity.
- That adapter's source/frame labels derive from the supplied name. Basenames
  alone must not become the persistent namespace for comparison.

During plan publication the user pointed to [Hakan's response on OCS #4147](https://github.com/HakanSeven12/OpenCADStudio/issues/4147#issuecomment-7480388940).
The split is implemented in commit `ba49050506fbde8f362162253dbe315afa4fde71`:
`crates/ocs_ifc/src/{lib.rs,prepared_loader.rs,shared_projection.rs,source.rs}`
now owns the adapter, with `ocs_io` re-exporting it as `ifc_plan`. The inspected
`ocs_ifc/Cargo.toml` directly depends only on the two drawing crates, document,
sha2, log and getrandom; serde_json is a dev dependency. Its document pin is
`8742935edd714e3b500f5196c142c7c7cd0409a9`, not the adoption checkout's old pin.
This explains the old loader/module path 404s; no old/new codec equivalence is
assumed.

Use `cargo test -p ocs_ifc --locked` for adapter/materialization checks before
the still necessary `ocs_io` XREF tests and app-level `io_tests::xref_ifc_probe`.
This is inspected source and a maintainer-provided route, not a locally measured
build-time reduction. Handles/persistence/reload remain in `ocs_io`; the broader
shared XREF/XCLIP owned-object split was explicitly not part of this change.
Implementation must freeze an upstream baseline containing this split, then
check its exact paths, document pin and toolchain before editing.

## Responsibilities

`bim-drawing` gains an additive headless comparison module and format-neutral
snapshot types. It knows neither CAD handles nor dimensions, files, undo or UI.
`project` still accepts no previous CAD state. Existing projection input/output
fields remain unchanged; no mandatory evidence or serialization dependency is
introduced into the projection path.

OCS captures the final materialized strokes, saves snapshots and handles,
allocates handles, checks attachment semantics, reports unresolved references,
and commits reloads transactionally. A line match is a candidate for handle reuse,
not permission to transfer every possible attachment. DWG and DXF are supported
persistence targets to qualify; IFCCAD is not a prerequisite.
Keep the headless materialization/snapshot capture in `ocs_ifc`, and host-specific
snapshot storage, handle allocation, bootstrap and reload in `ocs_io`.

## Snapshot and source scope

Use a compact owned `ComparisonView` containing:

- Result identity and explicit snapshot-contract version `1`.
- Source identities and revisions, canonical coordinate-system identity,
  downward view plane in world metres, depth and crop, preparation policy and
  configuration, selection policy, generation semantics and materialization
  policy. Preserve original stamps/revisions for audit as well.
- Each final stroke's ordered endpoints in canonical world-plane metres, role,
  complete contributor set and eligibility/reason. Contributor keys retain
  source + persistent object occurrence, part/material identities where present,
  and derivation kind. Presentation changes are reported separately, not used as
  geometry identity. Local/ambiguous IDs make the affected stroke ineligible.
- Completeness, coverage and preparation qualifications needed to restrict
  conclusions. No mesh/triangle buffers or previous IFC file are embedded.

OCS assigns a persistent token per logical IFC XREF block/view. It scopes the
source/frame namespace and snapshot binding; multiple inserts of the same block
share its source snapshot and keep their own insertion/reference paths. Separate
attachments, documents and copied blocks must not accidentally share mutable
state. File relocation alone keeps this token; a replacement source/project or
unqualified occurrence mapping does not acquire the old identity automatically.
No bare filename, project GlobalId, STEP number or table index is sufficient.

Capture from final OCS strokes after precedence/deduplication. Retain all
contributing attributions and the actual final endpoints. Any many-to-one
materialization that cannot certify full-span attribution is ineligible; do not
fabricate provenance or silently discard contributors to get a match. Both
snapshot versions must declare the same qualified materialization policy.

Canonicalization adds scene/view origin offsets before comparison, in metres;
it never normalizes to the bounding box of an object's entire line group.
Changed floating anchors with an unchanged world plane may compare. A genuinely
changed plane/storey elevation, orientation, depth, crop or source transform is
incomparable in this slice. Host XREF insertion transforms remain consumer state,
outside source-space stroke comparison.

## Comparison policy `unchanged-visible-line/1`

1. Validate finite geometry, table/binding integrity, unique persistent source
   scopes, snapshot version and trustworthy preparation/coverage. Failed or
   partial generation cannot replace the last accepted snapshot. Known affected
   objects are ineligible; an unlocalized preparation failure prevents automatic
   reuse for the whole view. Usable warning geometry may still be displayed by
   OCS under its existing warning policy, without invented continuity claims.
2. Require an explicit supported generation-semantics pair. Initially qualify
   SharedV2-to-SharedV2 only. The later #1 work separately qualifies
   SharedV2-to-object-scoped-v3 and v3-to-v3; no allow-all or version-number rule.
   Preparation/configuration equivalence is explicit: an opaque preparation
   revision containing the IFC digest is not a configuration identity.
   Source/scene revisions and invocation IDs may change and are audit fields.
3. Gate candidates by canonical view context, identical role, and identical
   complete source/occurrence/part/material/kind contributor sets. Ordering of
   contributor tables does not matter. Added/removed contributors are not a
   supported transfer even if the same UV stroke remains.
4. Compare both endpoint orientations, using Euclidean distance **at most
   0.000001 metres (1 micrometre)** per endpoint. This is a declared numerical
   equality tolerance, not a motion detector, raster-sized matching allowance,
   quantized-hash equality or topology repair. Reject non-finite/non-positive
   tolerances and lines too short to distinguish their endpoints (`length <=
   2 * tolerance`). Do not use raster pixel size as the equality tolerance.
5. Accept an edge in the candidate graph only when both vertices have degree
   exactly one. No nearest-neighbour tie break, output-order tie break or greedy
   assignment. Report endpoint orientation and residual distances. A spatial
   index may accelerate the search but cannot decide equality by bucket alone.
6. Report unique unchanged candidates, ineligible/ambiguous lines, and unmatched
   previous/current lines with reasons. Unmatched does not mean source deletion;
   do not label it a proven split, merge or addition in the source model. In OCS,
   unmatched current strokes receive fresh handles; old attachments remain
   explicitly unresolved unless another separately qualified rule applies.

Layer/style changes may preserve stroke identity, with updated presentation.
Changing kind, physical-support evidence, coordinate mapping or selection meaning
needs its own explicit policy. Numerically unchanged 2D strokes do not prove a
physical feature survived when the IFC changed.

## OCS handle and attachment reconciliation

Persist `SavedIfcXrefSnapshotV1` in the host drawing, binding the neutral snapshot
to the block token, the active stroke-to-source-handle table, endpoint order,
last source digest, policy IDs, and the set of all previously issued source
handles. The handle table keys are **snapshot-local line indices** only inside
that saved packet; the actual durable IDs remain OCS source handles.

Reserve retired/unresolved handles and never allocate them to another stroke.
Do not use the whole-object line-set hash for tracked-mode fresh identities.
Allocate collision-checked source handles in a separate namespace and validate
both source-document handle collisions and the reserved set. The host copies
still receive their normal session handles; existing source-path relinking
connects those copies through the preserved source handle.

Reuse a handle only for an accepted candidate under the consumer policy.
Materialize its new line in the old endpoint orientation (or explicitly remap
supported endpoint parameters) so start/end dimensions do not silently swap.
Qualify endpoint and midpoint references first. Intersection, extension,
perpendicular, nearest, support/depth-dependent and other attachment forms need
separate resolver qualification; do not transfer them merely because the entity
handle was reused. Preserve unresolved paths/last displayed values and report
their status instead of presenting stale values as updated measurements.

Build the new geometry, matches, handles, attachment decisions and saved packet
off-document. Commit them and the metadata/profile change as one undoable
operation after success. On generation, validation, allocation or storage failure,
keep the old accepted geometry, handles and snapshot. Undo/redo must restore the
whole state. A successful reload with unsupported correspondence may display
new geometry with fresh handles and unresolved old references; it is not a
failed projection and must be clearly reported.

### Persistence decision and qualification gate

Proposed transport: host named-object dictionary `OPENAEC_IFC_XREF_CONTINUITY`,
one block-bound entry using a real block reference plus the persistent token,
with compact JSON in ordered XRecord string chunks of at most 240 UTF-8 bytes.
Headers declare schema, byte length, chunk count and SHA-256 of exact JSON bytes;
handles inside JSON are source-scoped hexadecimal strings, not host pointers.
Use the existing document XRecord/ownership conventions. Do not pack the whole
snapshot into INSERT XDATA or a sidecar. A small versioned XDATA tag only selects
tracked mode and identifies its token; generation semantics are separate fields.

This is a proposed mapping, not a claimed proven codec capability. Prove chunk,
ownership and block-binding roundtrips in both DWG and DXF before enabling it. If
the pinned document codec cannot preserve it, stop this consumer step and make
the smallest reviewed codec fix; do not silently fall back to RAM or sidecars.
Validate at most 64 MiB decoded JSON and 1,000,000 strokes per snapshot; reject
oversize/truncated/duplicate/conflicting/unknown-version data before replacement.
No compression or full historical geometry archive is required in this slice.
Measure growth from retired handles as well as current lines.

## Existing files and the one-time v2 bootstrap

| Stored XREF state | Behavior |
| --- | --- |
| v1 / OcsLegacyV1 | Frozen existing interpretation; no automatic migration. |
| v2 / SharedV2, no snapshot | Remains usable through the frozen v2 route; may enter the controlled bootstrap. |
| tracked mode, valid saved snapshot | Compare the saved packet with the new result; no execution of an old algorithm is required for unchanged-line matching. |
| tracked tag, missing/corrupt snapshot or unsupported profile | Fail closed; do not invent a baseline or silently downgrade to a fresh XREF. |

Bootstrap uses **one frozen current IFC byte input** for both generation recipes:

1. Run frozen SharedV2 and its existing OCS source-key calculation to recover
   the keys that the current supported v2 interpretation can resolve. Bind them
   to an old comparison view in canonical coordinates.
2. Generate the target result from those same IFC bytes. Reuse prepared geometry
   only when old/target preparation recipes are equivalent. Before #1 the target
   is also SharedV2; after separate #1 qualification it may be v3.
3. Compare, reuse only qualified eligible old keys, allocate new keys for new
   strokes, and preserve/report unresolved saved paths. Snapshot-local fallback
   keys are never promoted to persistent correspondence evidence.
4. Persist the tracked snapshot, bindings and metadata in the same commit as the
   reload. Future reloads start from that snapshot, not another bootstrap.

This does **not** reconstruct the historical IFC revision or old geometry of a
saved v2 file. If the IFC already changed, a key absent from today's frozen-v2
result cannot be recovered by guessing. Validate matches against saved paths;
also validate supported dimension anchors from the saved reference data. The
current v2 line order does not prove a historical endpoint order; an endpoint
that cannot be resolved under the existing qualified v2 interpretation remains
unresolved. Report recoverable/unresolved counts. A zero-unresolved bootstrap may happen
automatically on reload under the qualified contract. Newly unresolved
attachments require an upgrade preview and an explicit choice to accept that
state or keep v2; a refusal leaves the whole XREF unchanged. No per-release
confirmation is required for later ordinary unique unchanged-line reloads.

The old v2 route is retained while non-migrated v2 files remain supported.
The recipe includes preparation, selection, geometry semantics, CAD
materialization and source-key calculation. In particular #19's precision fix
may require preserving the old f32 preparation for this bootstrap; merely
running SharedV2 on newly prepared coordinates does not reproduce old keys.
The same applies to a changed backend if its output affects those keys.
There is no promised removal date. New saved snapshots avoid a new frozen
implementation for every subsequent algorithm release, but do not guarantee
arbitrary future contract changes are compatible. Older OCS releases do not
understand tracked-mode tags; document this forward-compatibility boundary.

Existing moved-wall qualification remains a regression gate for non-migrated
v1/v2. Tracked mode deliberately does not follow moved lines in this slice;
test and disclose the unresolved outcome instead of claiming movement support.
This behavior and the upgrade preview must be accepted in the OCS PR before
making tracked mode the default.

## Release order and gate for #1

1. Implement and qualify the core comparison with synthetic independent fixtures.
2. Implement OCS saved snapshots, supported anchor transfer and v2 bootstrap
   against **unchanged SharedV2**, with separate headless/persistence tests.
3. Then implement #1 under explicit new semantics (`downward-plan/3`, proposed profile
   `ObjectScopedV3`) while retaining existing v1/v2 interpretation. Add only its
   tested comparison pairs. Use the same-input v2 bootstrap for old files.
4. Qualify both changes together in one real OCS integration round and submit
   **one OCS PR** pinned to a tested immutable core commit reachable from main.
   Keep independent commits/tests for comparison and #1. This combines the
   expensive host qualification, not their geometry/continuity assertions.

The user explicitly approved this combined OCS delivery on 7 December after
discussing build cost. It supersedes the earlier two-PR/sequential-upstream-merge
proposal. #2 and later issues are outside this round; do not await an intermediate
maintainer merge before implementing the already authorized #1 follow-up.

The #1 gate is: a persisted old v2 drawing can open, bootstrap, save/reopen and
reload with unchanged lines keeping their source handles; new corrected edges
get fresh handles; every unsupported old attachment is retained/reported rather
than redirected. No claim that every old dimension necessarily stays resolved.

## Delivery evidence required

Independent headless cases cover reorder, unrelated-line insertion, source
revision changes, presentation-only changes, reversed endpoints, contributor
changes, duplicate/local identities, rebasing, unsupported contexts/profiles,
near-tolerance ties, split/merge, missing/hidden output and preparation failures.
OCS tests additionally cover DWG/DXF fresh-session roundtrips, no cached copies,
multiple blocks/inserts/documents, migrated and unmodified v1/v2, dimensions,
undo/redo, collision/tombstone handling and bootstrap from an already changed IFC.
Measure snapshot bytes, comparison time, candidate-pair counts and peak memory
on representative drawings. Source inspection is not test or benchmark evidence.

## Roadmap compatibility review

The [issue-by-issue review](2026-12-07-continuity-roadmap-audit.md) distinguishes
old-schema readers/policy qualification, stronger comparison/attachment rules,
and retaining an old geometry recipe. The first slice absorbs additions while
preserving unchanged strokes, but does not automatically cover #9/#12
segmentation changes, #11/#16/#18 new entity kinds or #14 editable-view state.
#19 exposes the concrete snapshot-less v2 preparation/bootstrap constraint above.
Future optional evidence cannot be manufactured from old 2D-only snapshots.
This is a manual contract review, not an executed compatibility test.

See the [implementation plan](../plans/2026-12-07-bounded-xref-continuity.md).
