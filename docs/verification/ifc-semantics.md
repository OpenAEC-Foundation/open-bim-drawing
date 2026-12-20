# Optional IFC space, property and relationship queries

Phases 1 and 2 of [the implementation plan](../superpowers/plans/2026-12-20-ifc-space-properties-and-relations.md) for [#27](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/27). Adapter only. No changes to the projection profiles, output contract, default loader or consumer pins.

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

Adjacency inference remains outside this adapter. Consumer acceptance remains open for #27, including actual tags and MCP agreement, positioning, persistence and revisions. No OCS desktop or browser qualification is claimed.

## Phase 1 model qualification on 20 December 2026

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

### Phase 1 checks

- `cargo test --workspace --locked` passed 332 tests with five ignored by default.
- The opt-in `sample_house_warning_load_can_project` passed separately with the local SampleHouse file. It checks the existing strict geometry rejection and projection under the explicit CSG warning policy. The other four ignored tests are unrelated artifact generators.
- `cargo check --locked -p bim-drawing-ifc --target wasm32-unknown-unknown`, formatting and Git whitespace checks passed.
- Clippy for the adapter library, tests and inspection example succeeded with one existing collapsible-if warning in `storeys.rs`.
- Review regressions cover unknown prefixes, conversion chains, incompatible property definitions, malformed explicit units, inherited evidence, currency and unrelated complex quantities. The adapter rejects uncertain units without guessing a scale.

## Phase 2 — explicit IFC relationships

Opt in with `SemanticRequest::with_relationships()` on the same request as any phase 1 fields. The inspection example now does this. A cache entry must cover the selected property names, relationship request and limit, as well as the source, frame and exact revision. An earlier index that skipped relationships cannot answer these queries.

- `boundaries(space)` and `boundaries_for_element(element)` return explicit IFC space boundaries ordered by relationship STEP number. Each result preserves both endpoints, physical/virtual and internal/external flags, level and optional references to connection geometry, parent and corresponding boundary. An external spatial endpoint can be queried with its key from the reverse lookup and remains separate from the room list. IFC2X3 permits omission of the related element. The IFC4 family requires it.
- `openings(host)` follows voids to opening elements and their fillings across storeys. All supplied filling classes survive. Multiple voids and fills retain distinct relationship keys and diagnostics. Filling lists are shared across candidate hosts. An empty filling list means no filling relationship was supplied.
- `relationship_counts()` counts authored instances, including damaged and orphaned links. `incomplete_links()` and `diagnostics()` preserve evidence for review. A query returns `NotRequested` for a skipped group, an empty slice when no links are present, and `Incomplete` for an affected group with damaged links. A caller must check diagnostics for records with no usable group key.
- `with_relationship_limit(n)` opts in and caps authored boundary, void and fill records together. Exceeding the ceiling fails the entire read. It does not cap input size or replace IFC admission checks. Parent chains are iterative and memoized. A test checks shared evidence for 512 host links and 512 fills at one opening, including refusal one below the required limit.

These references do not establish closed boundaries, geometric contact, adjacency, traversability, door swing or the shape of an opening. Consumers remain responsible for retaining their accepted state on a failed or incomplete read, and for checking the session and selected fields before publishing a result.

### Phase 2 model verification on 20 December 2026

Tested [72d1875](https://github.com/OpenAEC-Foundation/open-bim-drawing/commit/72d187543004bf675d9a83d546e611260534da46) on top of 3a014a9 with the same compiler, platform, IFClite 30.0.0, model hashes and measurement method as phase 1. This was a combined semantic read with the two phase 1 properties and the new relationships enabled. The prebuilt debug example and a separate instrumented executable ran under exclusive benchmark admission. No geometry preparation is included in these numbers.

| Check | IFC4 SampleHouse | Beatrix export, IFC2X3 |
|---|---:|---:|
| Explicit space boundaries | 0 | 0 |
| Hosts with openings | 3 | 112 |
| Void links / distinct openings | 7 / 7 | 321 / 321 |
| Filling links to doors / windows | 3 / 4 | 25 / 0 |
| Openings with no declared filling | 0 | 296 |
| Incomplete groups / semantic diagnostics | 0 / 0 | 0 / 0 |
| First semantic read | 306.1 ms | 9.72 s |
| 1,000 sweeps of the storey filters | 0.409 ms | 0.370 ms |
| Heap bytes released on index drop | 57,810 | 1,936,299 |
| Peak process working set | 13,090,816 B | 176,648,192 B |

An independent STEP scan verified the relationship ID and both endpoint IDs of every void and fill in these exports, plus every filling class. The Beatrix file has 320 openings in walls and one in a slab. Its six window records have no filling link. The missing links do not establish that openings are physically empty. Neither model supplies space boundaries.

Two additional public [opensourceBIM TestFiles](https://github.com/opensourceBIM/TestFiles) controls verified both lookup directions and each connection geometry reference. No model contents were added to this repository.

- [example.ifc](https://github.com/opensourceBIM/TestFiles/blob/master/TestData/data/example.ifc), IFC2X3, Git blob `77066c0b2d2c3a685aee812961929762fefdf409`. Eight boundaries across four spaces, 13 voids and 13 fills.
- [ifc4.ifc](https://github.com/opensourceBIM/TestFiles/blob/master/TestData/data/ifc4.ifc), original Git blob `db822d17fa6c2446f3862fb6cbfcf5a0e3c69b78`. Six second-level boundaries for one space. The local test copy normalized line endings and the legacy header spelling `IFC4RC4` to `IFC4_RC4` for IFClite. This checks the relationships with the normalized header only.

A positive boundary on the solid room fixture leaves the same wall interval and contributors after a combined query. Additional regressions cover duplicate GlobalIds on unsupported schema variants, malformed flags, cycles, broken corresponding boundaries, cross-storey fillings, multiple hosts, orphan links and a source replacement that must leave the accepted index intact.

### Phase 2 checks

- `cargo test --workspace --locked` passed 345 tests, with five ignored by default. The opt-in SampleHouse geometry test passed separately. The remaining four generate unrelated artifacts.
- `cargo check --locked -p bim-drawing-ifc --target wasm32-unknown-unknown`, formatting and Git whitespace checks passed. Clippy passed for the adapter library, tests and inspection example with the existing warning in `storeys.rs`.
- The parallel [OCS preview PR](https://github.com/HakanSeven12/OpenCADStudio/pull/5287) used the earlier 3a014a9 pin during verification. Neither the pin nor the preview implementation was modified here. These checks cover Open BIM Drawing only.
