# IFClite contour surface/depth integration probe

4 December 2026. **Decision: proceed with a qualified subset in a later production design.**
The existing IFClite helper can supply useful contour candidates. In this bounded
experiment those candidates can be associated with actual source triangles,
split where their nearest support changes, and processed by the existing core
visibility function. This does not qualify a general replacement for projection.
No production backend, public input/output contract, OCS dependency or frozen
`OcsLegacyV1` behavior changes here.

## What was executed

Code revision `1c53a3c8361904e08ae0580c7360d1775db1d6ad`, based on
`83f3fe797e7acb3021bafd9735d5ca33e91cae51`; IFClite 30.0.0 from the existing
Cargo.lock, test-only serde_json 1.0.154. The dependency implementation is called,
not copied. Package version alone does not establish equivalence with another fork.

The producer validates a complete borrowed scene, catalogues a selected compatible
source/object/batch group, calls the real IFClite outline helper and recovers
triangle support over contour parameter intervals. Original mesh coordinates,
placements, source revisions, frame, batch declarations, support alternatives and
barycentric evidence travel in separate bounded packets. The consumer reconstructs
the original scene, checks the certificates and invokes the real private
`visibility::visible` with all candidates together and all original occluders,
including self-occluders. Private support slots are test bookkeeping, not public
attribution kinds or persistent line identities.

Here, the original scene means the **probe fixture scene**. Synthetic cases retain
multiple objects and occluders. The four IFC cases adapt #10's already prepared
per-object mesh fixture; they do not replay all sibling objects/occluders from the
original IFC file. Full-file IFC occlusion is therefore not qualified by them.

Frozen run **C**, UUID `fee82d53-dcd0-4050-9399-8a18f16daaa5`, contains 24 cases.
Both runner invocations were admitted, exited 0 and confirmed Job drain. Source
and packet hashes were checked before/after consumption; the separate acceptance
step succeeded. The [archive](evidence/) retains all 24 bounded packets (less than
1 MiB altogether), manifest, freeze, actual consumer results, runner receipts and
the [producer measurements](evidence/producer-report.md). The freeze records the fixed case roster and
actual requested argv/cwd. Each consumer row retains the exact evaluated packet
UTF-8 bytes; acceptance hashes these against the manifest and checks schema and
per-row run identity. A smaller roster or post-consumption packet replacement
cannot reuse earlier results. Runner receipts do not themselves attest argv/cwd.
Historical absolute paths in these records identify the original execution;
copying the archive is not a new successful execution.

## Results

| Cases | Actual outcome | Meaning |
| --- | --- | --- |
| 20 helper-contour cases | Complete support; actual visibility matches the independent expectations within declared raster boundary tolerance | Qualified for these fixtures, not arbitrary geometry |
| Subpixel occluder | Support complete; `RasterLimit` | Current raster misses a 0.1 mm shadow; not physically qualified visibility |
| Clipped shell without caps | IFClite `Empty`; consumer `NotAttempted` | No contour available; not a successful empty drawing or deletion |
| Exact edge-on control | Helper `Empty`; direct lifting yields a depth range; consumer `NotAttempted` | Isolated lifting mathematics only |
| Near-edge-on control | Helper `Empty`; explicit unresolved interval; consumer `NotAttempted` | No arbitrary nearest-depth choice |

The ordinary unit/integration suite passes **149 tests, 4 ignored**. The two
ignored probe stages were then run explicitly and each passed. Strict all-target
Clippy, formatting, diff checks and all 10 Python integrity tests pass. Relevant
receipts are in [evidence/gates](evidence/gates/). No OCS or Suite build was needed.

For supported intervals the maximum independent depth error is
`5.2261996064117966e-8 m` (about **0.0000523 mm**, tessellated cylinder); other
matrix cases with a computed depth oracle have zero reported error. The largest
reported reconstructed UV residual is about `1.34e-15 m`. These are recovery
measurements, not claims about the source IFC's absolute accuracy.

Surface recovery uses UV tolerance **0.1 mm** and independent depth tolerance
**0.01 mm**. The conversion residual actually measured from helper f32 input
bounds support correction; tolerance is not a license to weld nearby geometry.
Affinely supported intervals split at triangle boundaries and depth crossings.
Tied nearest surfaces remain sets. The real 1 mm gap is preserved. Reordered and
retessellated inputs, repeated placements and equal object IDs in different
sources have regression coverage.

Visibility is tested separately. The broad 0.5 m occluder and self-occluder each
have total boundary discrepancy about **1.302 mm**, entirely inside the declared
boundary bands. Pixel size is about **0.977 mm**, depth bias about **23.906 mm**,
and the boundary tolerance about **3.581 mm** in the ramp scene. Acceptance unions
coverage by original contour edge, with fixed bands around actual expected
boundaries; subdividing a candidate does not enlarge the error allowance. A
regression proves a missing 0.5 m shadow still fails after 200 subdivisions.
These are scene-specific raster parameters, not universal accuracy guarantees.

Missing certified candidates, skipped required visibility, stale source/packet
hashes, wrong/missing receipts and missing final case results reject the evidence.
Work-budget refusal is separate from empty geometry. An uncertainty or failure
never establishes source deletion.

## Figures and source accuracy

All nine retained SVGs were rendered and visually inspected. Gray is the nominal
helper contour; teal shows supported intervals. Depth diagrams show all triangle
alternatives in pale lines, the independent oracle in black, and certified nearest
support in teal. The UV panel shows recovered candidates, not post-visibility
linework; actual visibility is recorded separately in `consumer/result.json`.

![Crossing support depths](evidence/crossing.svg)

Identical UV outlines do not mean one depth: the crossing ramps switch nearest
support halfway along an edge. Their nearest depth is 1, 2, 1 m at t=0, 0.5, 1.

Other inspected figures: [ramp](evidence/ramp.svg), [occluder](evidence/occluder.svg),
[cylinder](evidence/horizontal-cylinder-24.svg), [hole](evidence/ring-hole.svg),
[whole-object band](evidence/box-whole-band.svg),
[clipped shell without caps](evidence/box-clipped-no-caps.svg),
[edge-on control](evidence/edge-on-control.svg), and
[placed IFC wall](evidence/ifc-placed-walls-40.svg).

The large-extent IFC negative case remains a failure of source preparation (#19):
an intended 0.8 m² wall footprint becomes 1.0 m² in the prepared mesh. Support
reconstruction can be exact on that distorted mesh while independent boundary
coverage remains below 10%. `faithful_mapping_does_not_claim_ifc_accuracy`
guards this distinction. This probe cannot recover precision already absent in
its input, or prove that the correct source boundary was generated.

## Production implications and boundaries

The source-triangle catalogue and interval recovery provide a plausible adapter
around the existing helper for well-conditioned, compatible object groups. They
establish **geometric support**, not which triangle caused an opaque polygon
overlay edge. All coincident contributors must remain available. No persistent
correspondence can use the local mesh/triangle/support slots as stable IDs (#7).

The current borrowed model contract is sufficient for this experiment. A later
production proposal should separately define optional contour evidence: exact
source/occurrence scope, per-span support sets and endpoint depth or depth range,
conversion/error bounds, completeness and explicit uncertainty. Do not overload
an existing mesh-edge derivation kind or make this payload mandatory for ordinary
line generation. Evidence retention requests are not implemented here.

Whole-object footprints do not replace folds, internal ridges or cut boundaries
(#2). A shell clipped to a depth band may contain only edge-on side faces and
produce no projected area. Capping or cut regions require their own defined
semantics (#11), with no inferred solid/closure from a closed footprint. Near
edge-on conditioning, mixed styles/parts and work budgets need explicit fallback
or refusal policies. Architectural join/overlap rules remain separate (#8/#9).
The current raster depth bias and subpixel limitations remain in #12. A helper
extension carrying causal metadata might avoid some recovery ambiguity, but is
not required to reproduce the supported geometric associations shown here.

No performance speedup is established: the small runs are ordinary coordinated
checks, not exclusive benchmarks. The probe caps source triangles at 4096,
contour edges at 512, support intervals at 8192, split spans at 4096, depth-pair
checks at 131072 and contour/triangle pairs at 2097152. It does not qualify
large IFCs, arbitrary section frames, analytic curves, open-shell repair,
architectural inference, persistent continuity or application migration.

## Execution and retention

To repeat, use a fresh direct child of `compat-runs`: run
`python tools/verify_contour_support_probe.py freeze compat-runs/NAME`, execute
the two recorded Cargo invocations sequentially through the shared runner with
`--wait-seconds 3600 --compiler-jobs 1 --memory-gib 4` and their distinct fresh
receipt paths, setting `BIM_DRAWING_CONTOUR_SUPPORT_RUN_DIR` to the absolute run
directory. Run `check` before/after consumption and `accept` with both receipts.
Do not edit source between the two stages or reuse an earlier payload directory.
Ordinary workspace tests alone do not execute the ignored handoff stages.

The project-local worktree is retained for unique `outputs/` explainers and this
chat's working directory; its existing `target/` is reused for further kernel
qualification. No new compiler cache/profile or consumer checkout was created.
OCS sources remain needed for open upstream PR #4146 and its tested immutable
core pin; Suite has unique uncommitted evaluation work and awaits smaller builds
in its next release. Temporary renderer/PNGs/briefs are removed after the final
review. Selected JSON/SVG/receipt evidence is retained, no compiler outputs.

Integration/cleanup and final review are recorded in [qualification.md](qualification.md).
