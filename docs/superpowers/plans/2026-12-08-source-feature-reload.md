# Source-feature IFC reload implementation plan

> Execute inline with superpowers:executing-plans. Tests precede implementation;
> request one whole-change review before integration, not a reviewer per task.

**Goal:** Useful bounded dimension following and the agreed explicit reload UX
in the existing OCS draft, qualified before a user-reviewed compiled viewer.

**Architecture:** Add optional source geometry evidence and a separate bounded
matcher to the format-neutral core. IFC produces verified evidence; OCS owns
packets, legacy preference, binding decisions, transactions, UI and repair.

**Tech stack:** Existing Rust workspace, IFClite 30.0.0, OCS/Document, Iced and
the existing Trunk/worker pipeline. Keep existing caches and compiler policies.

**Spec:** ../specs/2026-12-08-source-feature-reload-design.md

## Constraints and review focus

- Required finite heavy checks use the shared runner, wait3600 and honest peaks.
- No OCS app/WASM build until focused core and adapter gates pass. No dependency
  substitutions in final gates. One final upstream integration freeze, not a chase.
- Preserve the current app runtime and unique outputs; no new cache variants.
- Source/occurrence ambiguity, holes, depth changes, source-orientation change and
  incomplete geometry must not masquerade as a deformation/translation proof.
- Old packets gain no fabricated evidence; unqualified baselines remain recorded.
- Decisions, warnings and affected-anchor scope must survive DWG/DXF and undo.
- Failed/stale/cancelled candidate leaves original geometry and choice untouched.
- No silent reactivation of retired bindings; labels distinguish anchors/dimensions.
- Fit the existing XREF Details/Preview, rows, kit controls and localization.

## Task 1 — optional evidence and core comparison

Files: new `crates/bim-drawing/src/compare/features.rs` and focused tests;
`compare/mod.rs`, optional IFC evidence producer module and `load.rs`/metadata.
Interfaces: independent feature snapshot plus `compare_feature_views`; leave
`ComparisonView` and `compare_views` unchanged. The producer qualifies full
evaluated geometry and source orientation, not projection bounding boxes alone.

- [x] Write and run failing translation/box-extension and refusal tests.
- [x] Implement producer proof and bounded mutually unique feature matches.
- [x] Run focused core/IFC tests, then workspace tests and strict Clippy/fmt.
- [ ] Commit; integrate reviewed core on main and pin its immutable commit only
  after consumer-facing contract validation. Do not claim physical generality.

## Task 2 — OCS capture, persistence and reconciliation

Files: `crates/ocs_ifc/src/{prepared_loader,comparison,shared_projection}.rs`;
`ocs_io/src/io/xref/ifc_slice/continuity/{wire,reconcile,anchors,runtime,storage}.rs`.
Interfaces: capture actual final CAD strokes with optional feature evidence;
versioned reader preserves old packets, handles, endpoint orientation and flags.

- [ ] RED/GREEN real IFC translation/extension, orientation reversal, duplicate
  identity, opening and warning cases through the existing headless adapter gate.
- [ ] Persist evidence and actual qualification; allow fresh-key regeneration for
  usable unqualified geometry without weakening corruption/stale guards.
- [ ] Qualify retained/moved END/MID binding and permanent unresolved fallback,
  source-handle retirement, old packets and actual DWG/DXF codec roundtrip.

## Task 3 — one reload policy and transactional host operations

Files: IFC reload policy/storage helper, `ifc_slice.rs`, `xref.rs`, actual app
IFC command/history tests. Reuse existing frozen legacy generation unchanged.
Interfaces: per-block saved method decision independent of projection version;
one target-scoped Apply and Reload operation with a frozen guard/candidate.

- [ ] RED/GREEN undecided legacy blocks explicit reload but not ordinary open;
  explicit keep reloads and persists, explicit current upgrades once.
- [ ] Test zero dimensions, usable warnings, failed preparation, mixed references,
  unload/reopen, undo/redo, stale target and source change before applying.
- [ ] Remove automatic zero-unresolved upgrades and popup dependency from every
  app/palette/control reload path. Existing script compatibility is not the UI.
- [ ] Return distinct affected dimensions and anchors, retaining unresolved
  metadata for ANNOMONITOR; scope selection to the selected XREF.

## Task 4 — native OCS overview UI and diagnostics

Files: `crates/ocs_ui/src/ui/window/xref_manager.rs`, associated Xref messages;
app panel refresh/update/actions and localized resources. Retire the draft-only
IFC upgrade popup flow. Keep the exact private command linkage fix and take
upstream XREF palette fix during the final baseline merge.

- [ ] Use existing Details pane for current method, method decision and diagnostics;
  compact warning + details, no command-area choices or technical-only labels.
- [ ] Add Show affected dimensions via ordinary selection, reuse DIMREASSOCIATE
  and existing ANNOMONITOR; do not silently change global display preferences.
- [ ] Test actual host actions, counts, flags, localization and a hatch regression.

## Task 5 — integrated gates, viewer and user review

- [ ] After focused gates pass, merge one current upstream baseline, resolve only
  related manifest/pin conflicts consistently, and rerun affected focused gates.
- [ ] Request one final whole-change review and fix important findings with tests.
- [ ] Run actual app focused native tests, required checks and a frozen complete
  app/worker web chain using the installed no-feature route and honest budgets.
- [ ] Real background browser check: XREF/XRELOAD/attach, choices only in overview,
  translation/extension, uncertain badges/selection/manual repair, DWG/DXF reopen,
  warning-bearing input, failure preservation and undo/redo.
- [ ] Keep old served app until complete candidate passes; provide viewer link.
  New OCS commits remain local, PR remains draft until the user's acceptance.
- [ ] Update verification, issue scope and cleanup inventory accurately; remove
  own obsolete refs/artifacts while retaining active pins/source/viewer/evidence.

## Accepted execution update — 9 December

The user chose a compiled desktop development app for the first interactive
review, followed by one web qualification before publication. Keep the existing
web runtime while preparing that native candidate; do not build a new web bundle
merely to show the same UI again. Core/adapter/UI component gates precede the
actual native app tests and executable.

Whole-change review corrections include certifying representation-local frames,
reserving all historical keys, re-resolving source paths at Apply, refusing empty
unusable current output, retaining bounded accepted diagnostics, and coalescing
source inspections. These do not broaden geometric correspondence beyond the
approved translation and verified-box cases.
