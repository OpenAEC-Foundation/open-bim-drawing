# Bounded line comparison and OCS integration

Status on 8 December 2026: **core implemented, reviewed and published; frozen OCS
candidate locally qualified, including the actual web UI**. Upstream draft
PR #4380 remains subject to maintainer review, current-base integration and CI;
this report does not qualify an OCS release.

Core revision: `fd08f2dcd57a3315750121cae47b54e7d02b77de`, reachable from `main`.
Initial OCS baseline: `eb97af1986129c663dfe6afbd9d20124e1f0a6c2`. All executed
counts below refer to that baseline and Document `8742935e` unless stated
otherwise. Draft [OCS #4380](https://github.com/HakanSeven12/OpenCADStudio/pull/4380)
is published. A necessary one-time merge against upstream `970bf9364` adopts
Document `1f073d33` / acadrust `14042541`; native qualification of that
merged dependency graph is recorded below. All three drawing dependencies retain the
immutable core commit above. The obsolete web request was withdrawn before
admission; it supplies no build or drain result.

On merged commit `fa1a343a7`, GitHub's architecture, scripts and security jobs
reported success. The lint workflow is informational and is not a strict
whole-tree formatting/Clippy gate. The WASM check found an upstream native REST module included
without its target guard; those files were identical to the new baseline.
The subsequent upstream correction and final browser qualification are described
below.

8 December update: independent Windows CI on `fa1a343a7` passed all **4,165 app
tests**, **373 IO tests**, and **15 + 19 headless IFC/storage tests**. The total
Windows workflow failed on the unrelated civil icon sizing test. Linux's app
run passed 4,164 tests and failed the annotative dimension text-scale case;
Python drag-preview integration failed on both platforms. Those paths remain
outside this migration. These are CI results, not fabricated receipts for the
interrupted local command. The upstream REST guard was subsequently taken
from Hakan's `6634fcb42` with a provenance-preserving cherry-pick.

An optional synthetic DWG/DXF export was added to the existing native keep/
accept test to qualify the actual browser flow. Its first roundtrip correctly
exposed an omitted APPID in the in-memory test fixture. Registering the APPID
on the exported clone was the targeted correction. The final local gate on
`1c1a95937` subsequently passed all 17 IFC app tests, writing and reading both
synthetic formats with the expected v2 tag. Its receipt confirms exit 0 and
Job drain. Final local WASM/browser acceptance subsequently passed on
`b098b796ec98f5dc4fac8b6395f0715850475f37`, as detailed below. No user model is
exported or committed.
Suite integration remains deferred until the developer's modular build release.

The next CI run for head `1c1a95937` checks GitHub's synthetic merge
`14b2d5d2a3d8d1c220bb3b5be7b9d6848744d770` against upstream `85fc35155`;
this is a newer upstream graph than the local frozen candidate. Its
[WASM check passed](https://github.com/HakanSeven12/OpenCADStudio/actions/runs/48024011187/job/147331954686).
Windows passed all 4,284 app tests, 373 IO tests and the 15 + 19 adapter/storage
tests, then stopped at two MCP tests (105 passed): an unavailable render facade
and a pinned tool-schema digest mismatch. The MCP source files, action-name
list and plot schema inputs are byte-identical between this synthetic merge
and its upstream parent; the migration did not change those schema inputs.
This source attribution is not a separately executed upstream-baseline test.
Linux passed 4,283 app tests and failed the same annotative text-scale case.
Both Python jobs again passed 61 and failed the drag-preview case, with one
ignored. Consequently the whole CI is not green. The earlier civil icon failure
was not reached by this newer Windows run and must not be reported as its
failure. No additional upstream fixes are included.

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
IFC reloads. All 17 focused IFC cases passed locally on final source
`1c1a95937`. The earlier 97-case XREF gate and full 373-case IO gate used the
original dependency baseline; the independent merged-graph app/IO runs above
provide the subsequent coverage. Local successful commands have authoritative
exit and Job-drain receipts; CI successes come from the corresponding workflow
logs, not from the interrupted local commands.

An explicit probe used the user's SampleHouse IFC without copying it into the
repository. It reproduced its CSG fallback. An unqualified tracked initializer
was refused; the actual attachment factory retained usable geometry in frozen
v2 with a warning. Both DWG and DXF reopened that view. Removing only the faulty
product's representation in a private temporary copy then allowed a qualified
v2-to-v3 transition. No user source file was changed.

## Final web and browser qualification

The complete app, original release worker and publication chain succeeded on
OCS `b098b796e`, with separate authoritative exit-0 and Job-drain receipts for
all three phases. It uses Rust 1.98.0, Trunk 0.22.1 and wasm-bindgen 0.2.108,
the existing cache/profile choices and no explicit feature selection. A
process-local PATH filter excludes only the nonfunctional Windows Python Store
alias; no global environment or upstream worker script was changed.

Actual browser execution exposed a WASM archive-linkage problem missed by the
native tests and WASM type check: private command inventory registrations in
the blocks module were absent, making XRELOAD unknown. A small WASM-only module
linkage anchor retains those registrations without changing compiler profiles,
dependencies or invoking constructors manually. The existing web-save smoke
now asserts that XRELOAD is recognized in a new drawing. The final change is
WASM-only; the 17 native tests above were executed on `1c1a95937`, whose native
code and dependency graph are unchanged by this fix.

The real headless Edge acceptance passed on the complete `b098b796e` bundle:

- Typed XREF, XATTACH and XRELOAD work; new IFC attachment selects tracked v3.
- Opening the synthetic legacy DWG retains v2. Reload offers eight unchanged
  lines, zero new lines and one unresolved attachment; Keep retains v2.
- Upgrade selects v3; actual undo restores v2 and redo restores the accepted
  tracked token.
- DWG and DXF save/reopen retain that token and profile; typed reload succeeds
  without another transition dialog. A second visual pass confirmed the
  visible geometry after zoom-to-extents and roundtrip.
- Typed IFC2PLAN creates eight ordinary CAD lines, independently of XREF.

The deliberately unsupported anchor remains unresolved with a warning instead
of silently moving to another line. Detailed source-handle assertions belong
to the native tests; the browser checks UI, history, metadata roundtrip and
visible geometry. IFCCAD persistence remains unqualified.

Browser receipts `d10bb153edbc4a54a94263ba993f08c6` and
`577ee2236b73433d9e5c95bfb8a1e74c` both confirm exit 0 and Job drain.
Web phase receipts are `e5c46c32b02f4d50b7d8bd1b66e7df0b` (app),
`b409213a56304a0396f1ab1195ee406d` (worker) and
`8d4c849db3474d82b85e3411386ddedc` (publication). Selected synthetic fixtures,
screenshots and receipts are retained locally; no user IFC is committed.

Final PR head `b098b796e` is pushed. At the final audit, newer upstream main
`690dd3120` introduces one manifest conflict: keep the tested drawing pin
`fd08f2d` while adopting upstream's consistent Document pin across manifests
and lockfile. That would be a different dependency graph and is not qualified
by the frozen-candidate results above. No final-head CI checks were reported
at this audit; the earlier CI results remain attributed to their exact heads.

## Review fixes and upstream status

The independent review found one critical and seven important OCS lifecycle
issues. The single fix pass has reproduced and corrected the component-level
paths: live entity recording, unload paths, ancestor guards, ordinary v2 open,
unqualified initial snapshots and interference with another drawing's DWG copy
map. The copy-map regression includes a valid independent pre-reload save control.

The single fix pass also corrected actual UI flags/history, targeted upgrade
presentation, failed placement rollback and retention of failed IFC row state.
The final WASM build and browser flow passed as recorded above. The combined
upstream PR remains a draft pending current-base integration and maintainer
review; no OCS production adoption is claimed.

An earlier local broad app run on the original baseline/fix pass reported
4,128 passed, six failed and 16 ignored. Four failures concerned
`tool_windows` keyboard/dialog focus; one was
`variable_pages::every_variable_has_a_reference_page` (DYNPROMPT and
XREFOVERRIDE pages), and one is the 120-second
`model_import::damaged_sat_bodies_survive_mass_properties_and_a_save` timeout.
Those code paths were untouched. The exact upstream baseline's native CI was
cancelled, so this report does not claim independent proof that the failures
predated this change. The subsequent full Windows app CI on the merged source
passed as recorded above; no unrelated fixes were bundled in this migration.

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
