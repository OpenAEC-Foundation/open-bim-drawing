# Optional IFC space and property queries

Phase 1 of [the implementation plan](../superpowers/plans/2026-12-20-ifc-space-properties-and-relations.md) for [#27](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/27). Adapter only. No changes to the projection profiles, output contract, default loader or consumer pins.

## Using the index

See [inspect_semantics](../../crates/bim-drawing-ifc/examples/inspect_semantics.rs). Call `semantics::read_semantics` once for the admitted bytes, source and coordinate frame, off the UI thread. The default request includes spaces, storeys, element occurrences and the two authored room areas. Add exact set and field names with `with_property` before reading. Reuse this owned index for all cuts, depth changes and storey selections. The example drops the file buffer before any queries.

Use `matches` against prepared geometry. Also check the current session, source instance and requested field subset before publication. Keys are limited to the exact source, frame and SHA-256 revision. Use unique GlobalIds only in their source instance and check again after revision changes. A duplicated or malformed ID cannot support automatic reassignment. Preserve the accepted drawing on read failure.

- Storey membership follows explicit aggregation and spatial containment. The unresolved filter includes unassigned, cyclic and conflicting records. A valid local placement chain supplies a world transform in metres. A placement gives no assurance that a label lies inside the room.
- A room displays LongName then Name. No number is inferred. Select Name or the complete text from a configured property. A missing net value stays missing even when gross exists. No geometric areas are inferred.
- Area evidence includes occurrence, definition set, leaf, type when inherited, raw number and resolved unit. An explicit unit takes priority. Project fallback requires a unique project and declared area unit. No length-squared fallback. Only BaseQuantities and Qto_SpaceBaseQuantities are read for NetFloorArea and GrossFloorArea.
- A unique direct property wins over inheritance. Inspect the resolution and provenance before using a scalar. Unknown logical and textual values never provide a Boolean. IsExternal records an authored classification only.

## Coverage and limitations

The synthetic fixtures exercise IFC2X3, IFC4 and IFC4X3 reader slots, duplicate IDs, changed STEP numbering, ambiguous fields, type inheritance, explicit and missing units, damaged placement and storey graphs. They are targeted extraction controls, not general IFC conformance tests.

A 4 m wall is checked both alone and inside a larger IfcSpace. The control checks the cut interval, every contributor, selection, diagnostics, completion and equivalent coverage before and after the read. It covers Current and SharedV2 with All and DepthRange, and OcsLegacyV1 with All. A deliberately incorrect wall ID failed both projection and sketch tests before restoration. Native sketch comparisons reuse one index at 1.20 and 1.21 m with depths of 1.50 and 4.52 m, including side edges, cut roles and recovery after invalid depth. Test counters check that queries skip geometry preparation and ordinary loading and slider updates skip semantic reads.

Boundaries, opening relationships and adjacency belong to later work. Consumer acceptance remains open for #27, including actual tags and MCP agreement, positioning, persistence and revisions. No OCS desktop or browser qualification is claimed.

## Local model qualification on 20 December 2026

Tested [131f77a](https://github.com/OpenAEC-Foundation/open-bim-drawing/commit/131f77a2a6f39883a8d84eb72a6b699c3894188d) including cancellation baseline 3f6e7f1. Rust 1.100.1, x86_64-pc-windows-msvc, locked IFClite core, processing and geometry 30.0.0. No user files or machine-specific paths are stored in this repository.

| Check | IFC4 SampleHouse | Beatrix export, IFC2X3 |
|---|---:|---:|
| Original bytes | 2,273,870 | 81,063,739 |
| Source SHA-256 prefix | 7606dc4e96b5 | 9fd8ebdf5b44 |
| Spaces by storey, in STEP order | 3, 1 | 0, 0, 0, 0 |
| Number fields from Identity Data | 4 | 0 |
| Net / gross area values | 4 / 4 | 0 / 0 |
| Sum of declared net areas, including roof | 152.570628 m² | unavailable |
| Wall IsExternal true / false / unknown | 3 / 2 / 0 | 372 / 98 / 0 |
| Doors / windows | 3 / 4 | 25 / 6 |
| Semantic diagnostics | 0 | 0 |
| First semantic read | 304.6 ms | 10.14 s |
| 1,000 sweeps of the storey filters | 0.473 ms | 0.369 ms |
| Heap bytes released on index drop | 56,257 | 1,889,588 |
| Peak process working set | 12,959,744 B | 176,672,768 B |

The local harness checked full source hashes and expected aggregates against the prepared inspection example. A separate raw STEP scan counted spaces, summed net quantities and followed direct property links for wall flags. This export of Beatrix is a negative space control. A missing or incomplete room list gives no usable building area. The first example printed negative zero for an empty list. The corrected example reports an unavailable total and both checks passed.

These are single observations on unoptimized debug binaries, run with exclusive admission in the shared build runner. First read excludes file I/O and includes validation, hashing and indexing. Filter timings include the query allocations and equality checks. The Beatrix filter has no rooms to traverse. Peak working set comes from Windows process counters for the inspection example. A separate local allocation counter measured the decrease in requested heap bytes across dropping the index after dropping the input. This excludes allocator overhead and shared caches. Neither run performed geometry preparation, sketching or projection. These timings do not predict release performance.

## Checks

- `cargo test --workspace --locked` passed 332 tests with five ignored by default.
- The opt-in `sample_house_warning_load_can_project` passed separately with the local SampleHouse file. It checks the existing strict geometry rejection and projection under the explicit CSG warning policy. The other four ignored tests are unrelated artifact generators.
- `cargo check --locked -p bim-drawing-ifc --target wasm32-unknown-unknown`, formatting and Git whitespace checks passed.
- Clippy for the adapter library, tests and inspection example succeeded with one existing collapsible-if warning in `storeys.rs`.
- Review regressions cover unknown prefixes, conversion chains, incompatible property definitions, malformed explicit units, inherited evidence, currency and unrelated complex quantities. The adapter rejects uncertain units without guessing a scale.
