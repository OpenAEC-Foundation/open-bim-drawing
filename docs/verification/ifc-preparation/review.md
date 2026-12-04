# Independent whole-change review

One fresh read-only review of `7d50161..6d9a4bb`, including the subsequent XREF
error-message bridge. No Critical findings. Seven Important findings were accepted
and addressed in one fix pass; no second reviewer or re-review.

1. STEP trivia/schema/section consumption: public regression first failed on
   legal header trivia; now passes. Complete ordered sections, bounded backend
   declared-schema selection, comments excluded, suffix families recognized.
2. Far-plane rounding: a nondegenerate horizontal f32 triangle at Z -1e-17,
   cut/depth 1 and margin 0 produced three full-mode edges and zero filtered
   edges. Regression observed RED, then GREEN after matching the kernel's
   view-space subtraction order for conservative AABB depth comparisons.
3. Decoded admission-record retention: test instrument observed 27 iterations
   retaining record #1 in the backend cache; now zero using `decode_at_uncached`.
   The one-way scan retains record identities, not parsed property objects.
4. Source/frame keys: directory-qualified input produced the full path in the
   actual projected source snapshot; regression RED then GREEN after both load
   callers preserve the previous basename policy. Actual source and frame values
   are checked. An initial test-field compile mistake was corrected before the
   observed assertion failure; it is not RED evidence.
5. Incomplete pristine lock bootstrap: Python tests first failed on the missing
   reader entry/reference and an accepted partial graph. Both are now enforced.
   A real pinned lock transformed by the installer exactly matches the actual
   Cargo-produced working lock. Unknown upstream graph changes are rejected.
6. Backend diagnostics: regression first failed on discarded refused-unit identity
   and failure counts. Error codes remain stable; messages retain backend counts
   and unit identity. Nonfatal degenerate loss and available geometry diagnostic
   detail surface through load warnings rather than disappearing silently.
7. Missing reader-level occlusion coverage: added an actual geometry test where
   an in-range upper face hides the lower object's projected edges, a third
   object is excluded, and removing the occluder reveals the target. Full and
   filtered output agree. This was a missing-test finding; the existing behavior
   passed its first characterization run, so no fictitious RED is claimed.

Reader suite after this pass: 38/38; Clippy with warnings denied and WASM library
check passed. Installer suite: 20/20. Enabled OCS IFC-plan group: 6 passed/1
explicit exporter ignored. The XREF reload test passed separately. Default legacy
group remains separately checked. Receipts are adjacent.

## Deferred minors

- The randomness test compares standalone generated IDs; it does not intercept
  IDs from two drawing calls. The implementation uses a fresh ID at each call,
  but this particular regression assertion can be strengthened. Its invalid-depth
  case also does not exercise a valid but empty OCS drawing request.
- CAD tests verify known source STEP identities; they do not independently assert
  a terrain example's layer plus every persistent GlobalId/type field. Existing
  conversion is retained; expand representative assertions in a later test change.

## Scope decisions

- Browser startup/IFC interaction and runtime replacement follow this review;
  their actual results must be recorded before delivery. Cost if skipped: the
  native comparisons alone do not prove a usable browser viewer.
- Broad OCS/Suite qualification, performance benchmarks, selective tessellation,
  federation identity and publication remain outside this slice. Old interrupted
  application gates stay OPEN. Cost: no claim of general application CI or
  quantified speed improvement.
- Full EXPRESS certification and new projection features remain excluded. The
  admission fixes cover the agreed bounded supported-input boundary. Cost:
  supported load success is not whole-file semantic certification.
