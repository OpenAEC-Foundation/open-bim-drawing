# Compatibility review of the planned drawing roadmap

Status: source/contract review, 7 December 2026. All 15 currently open issues were
reviewed: #1, #2, #3, #4, #7, #8, #9, #11, #12, #14, #15, #16, #17, #18, #19.
This evaluates the [bounded comparison proposal](2026-12-07-bounded-xref-continuity-design.md),
not an implemented matcher. The examples below are manual reasoning with specified
expected decisions, not executed tests or consumer qualification.

## Answer to the compatibility question

Saved results remove the routine need to run an old projection algorithm merely
to identify unchanged visible strokes. They do **not** make every future change
automatically compatible, or make v2 bootstrap the last compatibility work ever.

Distinguish three costs:

1. **Old-data readers and supported policy pairs.** New code must read supported
   snapshot schemas and qualify old/new generation pairs. This is compatibility
   code/testing even when no old geometry engine is retained.
2. **Better comparison and attachment rules.** Splits, merges, corrected endpoints,
   physical support and region identity need additional rules/evidence for
   automatic reassociation. Otherwise the bounded comparer reports unresolved
   references. Keeping an old algorithm is not itself a safe matcher.
3. **Geometry reproduction for files without snapshots.** Existing v1/v2 files
   depend on their supported generation recipe: preparation, selection, geometry
   semantics, materialization and source-key calculation. Keep that route, or
   separately agree migration/support end before removing it.

An old packet cannot acquire newly required support/depth evidence by a schema
version change. Neither can running an old algorithm on today's IFC reconstruct
an unavailable historical IFC revision.

## Issue-by-issue assessment

| Issue | What survives under the first policy | Limits and further compatibility |
| --- | --- | --- |
| [#1 adjacency](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/1) | Unique unchanged strokes with identical full attribution | Qualify v2/v3 pairs and the existing bootstrap. Corrected contributors/kinds or segmentation do not inherit handles. No extra old engine for tracked unchanged strokes; untracked v2 still needs its recipe. |
| [#2 silhouettes](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/2) | Unaffected existing boundaries/creases | New silhouettes get new handles. Truthful new kinds need reader/policy support; do not relabel them as creases. Changed tessellation/visibility endpoints remain unresolved. No inherent extra old-engine requirement. |
| [#3 ambiguous topology](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/3) | Unaffected qualified strokes | Ambiguous supports/kinds become ineligible; add typed eligibility/schema mapping if required. A diagnostic is not proof of unchanged topology. No need to preserve the old first-normal heuristic for tracked strokes. |
| [#4 invocation IDs](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/4) | Correspondence ignores invocation IDs | No geometry compatibility route. Still open, although inspected adoption code creates fresh IDs; confirm current native/WASM tests before deciding closure. |
| [#7 fuller correspondence](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/7) | First slice handles unchanged whole visible strokes | Movement, interval relations, hidden resurrection and physical features require new comparison/anchor policies and possibly optional support/depth evidence. Keep old 2D packets usable on their supported subset; do not invent evidence. |
| [#8 fixtures](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/8) | Independent qualification for later changes | Adding fixtures needs no runtime compatibility layer. Each producer change must add old/new saved-result cases. |
| [#9 overlaps/joins](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/9) | Unchanged whole strokes; style-only changes under the same materialization policy | **Likely next substantial comparison extension:** interval relations and anchor decisions for splits/merges/contributor changes. A different materialization policy needs its own qualified pair; current policy equality otherwise rejects it. No automatic whole-object handle replacement. |
| [#11 cut regions](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/11) | Old lines if regions are added alongside them without changing them | New optional output and a separate region/HATCH binding contract. No loop/hole identity or hatch-override transfer from a line match. A region never borrows its boundary line's handle. Cut-face masking also invokes the #12 limits. |
| [#12 visibility](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/12) | Unchanged visible fragments with equal contributors | Corrected clipping changes endpoints/fragmentation/support. Automatic transfer needs interval/support/visibility evidence. Old visible-only packets lack hidden supports and depths; no raster-sized matching tolerance. Safe unresolved fallback needs no old engine. |
| [#14 editable generated views](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/14) | Reusable baseline/match input for unchanged lines | **Separate consumer state/persistence transition** for three-way reconciliation, overrides, suppression, detach and conflicts. The XREF block snapshot is not the whole editable-entity binding model; no third projection engine is needed. |
| [#15 view directions](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/15) | Existing downward plans keep their own context | A new section/elevation is a new binding, so adding it needs no plan migration. Generalize frame storage/normalization at that step. Correcting an existing view convention needs explicit transform/attachment compatibility or reviewed reset; same IFC IDs are insufficient. |
| [#16 hidden lines](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/16) | Unchanged visible lines in unchanged ordinary plan mode | Optional visibility/mode data and a new comparison policy. Existing packets remain the visible-only subset; absent lines do not prove old hidden geometry. A mode switch may be explicitly incomparable. Dashes/halftone alone do not define visibility. |
| [#17 Suite rollout](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/17) | Reusable qualified line comparison where Suite needs it | Suite-specific generation/persistence/attachment qualification; OCS handles/storage do not transfer. Not another core old algorithm by definition. Wait for the agreed modular baseline; all of #7/#14 is not a prerequisite for existing Suite capability parity. |
| [#18 terrain closure](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/18) | Unchanged observed strokes, with unchanged kind/contributors | Inferred sides/base/fills need distinct inference-policy/origin metadata and region bindings. They are not old observed IFC boundaries; changing a model-derived base can move many lines. New inferred entities get new identities. |
| [#19 precision](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/19) | Numerically unchanged strokes within 1 micrometre | **Concrete bootstrap risk:** old v2 source keys may require old f32 preparation even with the same projector. Preserve/reproduce the full v2 recipe while untracked v2 is supported. Tracked snapshots need no old preparation rerun, but corrected lines need review or a later trustworthy correction mapping. |

## Manually specified compatibility scenarios

These expected outcomes become regression requirements, not claimed executed
results. They do not require implementing the future producers in this slice.

| Scenario | Expected decision | Old engine needed? |
| --- | --- | --- |
| #2 adds cylinder silhouettes; an existing ridge stays unchanged with equal kind/contributors | Retain ridge handle; new silhouette handles, after generation-pair qualification | No, if the ridge baseline was saved. |
| #9 splits `[0,10]` into `[0,4]`, `[4,6]`, `[6,10]` with a contributor transition | No whole-line handle transfer; an anchor at x=2 does not automatically pick fragment one | No for safe fallback; automatic transfer needs interval/anchor rules. |
| #12 changes visible `[0,10]` into `[0,4]` and `[6,10]` | No automatic old-handle reuse; middle absence is not source deletion | No for fallback; stronger conclusions require support evidence. |
| #11 adds a fill while old boundary strokes remain identical | Old qualified line bindings may survive; HATCH/region gets its own binding | No, provided the old line subset/context remains supported. |
| #12 changes physical depth/support but UV and the same object's attribution stay identical | Only a visible-stroke candidate; no support-dependent anchor transfer | Today's old-engine run cannot prove unavailable historical support. |
| #19 corrects width 0.25 m to 0.20 m, moving sides by 0.025 m | Do not widen equality tolerance to absorb 25 mm; no automatic match of those sides | Tracked baseline: no. Snapshot-less v2: old preparation may be needed to recover keys. |
| #15 introduces a vertical section of the same wall | Separate view/binding, not the plan handle reused by GlobalId | No. |
| A future policy needs depth but saved snapshot v1 has only 2D strokes | Read/preserve old subset or report unsupported; never manufacture evidence | Not inherently; reconstruction needs retained source/evidence and qualification, otherwise manual resolution. |

## Necessary plan adjustments

Keep the first matcher small and add only these prerequisites:

- Record effective generation recipe, materialization policy, comparison policy
  and snapshot schema independently; qualify generation pairs explicitly.
- Normal tracked reloads compare saved strokes directly. Snapshot-less v2 uses
  the old generation recipe on the same frozen IFC **bytes** as the target;
  differently prepared geometry may be necessary. Share a prepared model only
  when the preparation recipes are actually equivalent.
- Require a continuity impact note for every algorithm/policy/output change:
  unchanged subset, changed entity kinds/segmentation/support, reader mapping,
  tested pair and affected anchor behavior. Do not promise universal preservation.
- Keep schema readers/migrations explicit. Additive capabilities leave known
  old line data readable; unknown critical versions/kinds fail closed. Optional
  absent evidence means unavailable, not an empty valid result.
- Add the manual scenarios as unchanged/refusal cases in the current comparison
  fixtures. Do not implement all roadmap capabilities in advance.

## Sequencing advice

Proceed with #1 after the current consumer transition is qualified. #2/#3 can
use the unchanged-line subset with explicit limitations. Before large #9/#12
segmentation changes, choose interval/anchor continuity or reviewed unresolved
attachments; keeping another old engine is not the default solution. Design
#11/#16/#18 payloads at their capability step and #14's local-edit state separately.
Audit #19's v2 preparation recipe **before** changing precision/backend behavior.

The accurate promise is **one initial snapshot transition, followed by bounded
compatibility work as needed, usually without retaining another complete old
projection algorithm**. It is not "one final compatibility upgrade ever".
