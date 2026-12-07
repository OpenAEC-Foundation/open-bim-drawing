# Bounded line comparison and OCS integration

Status on 7 December 2026: **core implemented, reviewed and published; OCS
integration qualification in progress**. This report does not qualify an OCS
release or claim that the consumer integration is complete.

Core revision: `fd08f2dcd57a3315750121cae47b54e7d02b77de`, reachable from `main`.
Initial OCS baseline: `eb97af1986129c663dfe6afbd9d20124e1f0a6c2`. All executed
counts below refer to that baseline and Document `8742935e` unless stated
otherwise. Draft [OCS #4380](https://github.com/HakanSeven12/OpenCADStudio/pull/4380)
is published. A necessary one-time merge against upstream `970bf9364` adopts
Document `1f073d33` / acadrust `14042541`; fresh native qualification of that
merged dependency graph is **OPEN**. All three drawing dependencies retain the
immutable core commit above. The obsolete web request was withdrawn before
admission; it supplies no build or drain result.

On merged commit `fa1a343a7`, GitHub's architecture, scripts, lint and security
checks passed. The WASM check found an upstream native REST module included
without its target guard; those files are identical to the new baseline. A
separate minimal guard fix is required before the actual browser bundle can be
qualified. This is not a full native-suite or WASM success claim.
Suite integration remains deferred until the developer's modular build release.

## Implemented core

`compare_views` accepts independent, format-neutral snapshots of final visible
strokes. Policy `unchanged-visible-line/1` uses a fixed 1 micrometre endpoint
tolerance, checks both endpoint orientations, requires mutual uniqueness and
preserves full source-scoped contributors. Source revision changes are audit
data. Changes to contributors, moved or split strokes, unsupported contexts,
ambiguous identity and incomplete preparation do not receive guessed matches.
The correspondence indices are local to the two snapshots; the consumer owns
persistent source handles and attachment decisions.

Four coordinate indexes bound candidate searches, including vertical runs and
shared first endpoints. The 10,000-line horizontal, vertical and radial controls
each examine no more than 20,000 candidate pairs. Resource exhaustion fails the
comparison atomically. This is a bounded test result, not a speedup benchmark.

`ObjectScopedV3` explicitly scopes feature adjacency and repeated face delivery
to object occurrences. An optional `AdjacencyGroup` expresses known internal
separation. Buffer boundaries are not inferred shells, and `SeamGroup` is not
reinterpreted. Frozen V1/V2 and the core's default SharedV2 remain unchanged.
This delivery does not implement silhouettes, joins or a new visibility engine.

The unchanged core passed `cargo test --workspace --locked`, strict
`cargo clippy --workspace --all-targets --locked -- -D warnings`, formatting and
diff checks. A fresh whole-change source review found no core must-fix issue.
Ignored external-model/experimental probes were not implicitly run by that gate.

## Executed consumer checks

The adapter captures final CAD materialization rather than assuming one core
segment equals one CAD entity. The headless gate passed 15 library tests with
one explicit local-model probe ignored, plus 19 persistence/staging tests.
The actual `ocs_io` gate on the final immutable Git pin passed 21 tests with
one explicit user-model probe ignored. These component results do not replace
the app's command/history tests or a candidate browser flow.

Executed cases include DWG/DXF packet roundtrips, actual fresh-session tracked
reload, unrelated IFC additions, reversed endpoints, corrupt/missing metadata,
unload/reload and unload/save/reopen, two placed instances, obsolete parent
INSERT guards, and recording of removed, changed and added live entities.
Actual native application tests now exercise keep/accept, undo/redo, failed
placement rollback, obsolete preview guards, legacy open, and invalid/missing
IFC reloads. All 17 focused IFC cases and all 97 broader XREF cases passed on
the final production source. The complete `ocs_io` library suite passed
373 tests with three explicit probes ignored. Each command has an authoritative
successful exit and Job-drain receipt; these are not inferred from compilation.

An explicit probe used the user's SampleHouse IFC without copying it into the
repository. It reproduced its CSG fallback. An unqualified tracked initializer
was refused; the actual attachment factory retained usable geometry in frozen
v2 with a warning. Both DWG and DXF reopened that view. Removing only the faulty
product's representation in a private temporary copy then allowed a qualified
v2-to-v3 transition. No user source file was changed.

## Review fixes and remaining gates

The independent review found one critical and seven important OCS lifecycle
issues. The single fix pass has reproduced and corrected the component-level
paths: live entity recording, unload paths, ancestor guards, ordinary v2 open,
unqualified initial snapshots and interference with another drawing's DWG copy
map. The copy-map regression includes a valid independent pre-reload save control.

The single fix pass also corrected actual UI flags/history, targeted upgrade
presentation, failed placement rollback and retention of failed IFC row state.
The final WASM build, browser flow and final source/cache cleanup remain
**OPEN**. The combined upstream PR is a draft; no OCS production adoption is claimed.

The broad native app suite is not green: 4,128 passed, six failed and 16 were
ignored. Four failures concern `tool_windows` keyboard/dialog focus; one is
`variable_pages::every_variable_has_a_reference_page` (DYNPROMPT and
XREFOVERRIDE pages), and one is the 120-second
`model_import::damaged_sat_bodies_survive_mass_properties_and_a_save` timeout.
Those code paths were untouched. The exact upstream baseline's native CI was
cancelled, so this report does not claim independent proof that the failures
predate this change. They remain outside the agreed migration scope.

## Executed indicative measurements

The two-wall control retains all eight lines and examines 24 candidate pairs;
its packet is 8,737 bytes. The original warning-bearing SampleHouse emits
2,664 lines through frozen-v2 fallback and deliberately persists no tracked
packet. A private repaired byte copy emits 2,611 lines: 2,264 retain handles,
with 5,231 candidate pairs. The 347 unmatched lines comprise 342 uncertain
supports, four unqualified materializations and one indistinguishable endpoint.
This is conservative refusal, not evidence that these lines disappeared.
Initial/next packets are 1,424,478/1,430,030 JSON bytes. Bare comparisons were
approximately 0.04 ms and 5.8 ms respectively in one diagnostic run; these are
indicative timings, not exclusive benchmarks or performance guarantees.

The broad OCS locale source-catalog script reports pre-existing missing command
strings in untouched files. The five added semantic dialog attributes were
independently checked in all 24 bundles, including variables and retention of
all existing translations. Unrelated upstream checks are not reported as green.

## Compatibility choices

- Snapshot structure validation is separate from permission to reassociate.
- New ordinary IFC2PLAN selects v3. Comparison evidence remains opt-in.
- New unqualified IFC attachments use disclosed frozen v2, so saving cannot
  create a tracked baseline that is impossible to reload. Preparation and
  projection completion both participate in that decision.
- Ordinary opening of old v2 retains its usable frozen display; an explicit
  preview-aware reload may transition it. Frozen v1 never upgrades automatically.
- During bootstrap, today's supported v2 recipe recovers only reproducible keys
  from the same frozen current IFC input. It cannot reconstruct missing history.
- An unprovable supported old endpoint retires the whole source key. This may
  leave other attachments on that line unresolved, but prevents silent later
  reconnection to an uncertain endpoint.
- Keep cancels the offered transition. `IFCXREFRELOADV2` remains the explicit
  frozen route for untracked v2; tracked views cannot downgrade through it.
- Old OCS releases do not understand tracked tags. There is no removal date for
  supported frozen compatibility routes and no promise of automatic migration
  for every future algorithm, schema or attachment change.

See the [design](../../superpowers/specs/2026-12-07-bounded-xref-continuity-design.md),
[plan](../../superpowers/plans/2026-12-07-bounded-xref-continuity.md) and
[future-change audit](../../superpowers/specs/2026-12-07-continuity-roadmap-audit.md).
