# Current plan projection performance

20 December 2026. Comparison with 88c9cae10fb4b54e34da3976951a64d61b76df59.
The public API, downward-plan/4, output contract 2, tolerances, sample pitch,
transition refinement, nominal depth and silhouette policy are unchanged.

## Implementation and limits

Whole identity-placed f32 buffers within conservative coordinate bounds can
prove the extent checks in one scan. The general validation path remains for
other inputs. For a one-to-one batch/mesh layout, process adjacency partitions
in canonical order. Pack existing signed vertex keys only when all three
components fit. Retry that partition with full-width keys on overflow. Shared
meshes retain the original occurrence and contributor handling.

Native traversal shares one immutable index. Independent blocks use bounded
shares of the remaining query, work and reference budgets. Reconcile the
remembered occluder in order at checkpoints before using the rest of a block.
Retry unfinished steps with the correct state. The published visibility counts
describe the ordered trace. Discarded probes still consume work and query
budget, so pathological inputs near a ceiling can reach a resource error
earlier. A failed projection never returns a replacement view. WebAssembly
uses serial iteration. Older profiles retain their established algorithms.

## Checks

- Locked workspace tests on Windows MSVC, Rust 1.100.1. 311 passed, 5 ignored.
  Includes ordered vs parallel visibility across windows, worker exhaustion,
  median tree sizes, wide keys, diagnostic and contributor order, real IFC
  fixtures, stored correspondence and legacy profiles.
- Formatting, strict all-target Clippy for bim-drawing and a wasm32-unknown-unknown
  check of bim-drawing passed. Workspace-wide strict Clippy also encounters a
  pre-existing collapsible-if warning in bim-drawing-ifc/src/storeys.rs.
- Compared 11 cases using the cached desktop baseline and the changed sources
  with the same dependencies and desktop optimization level 2. Compared ordered
  endpoint bits and the entire debug representation of each projection report
  with only the implementation revision normalized. All hashes matched,
  including contributor data, visibility counts and existing Partial status.
  The regression check preserves existing model limitations.
- SampleHouse original and revised ground floor at two heights. Beatrix original
  on levels 01, 02, 05 with two level-01 heights and two depths at 1.20 m,
  plus the revised level 01 at both depths. Local IFCs are excluded from Git.

## Beatrix level 01

Four Rayon threads on one Windows laptop, 1.20 m above storey, depth selection,
2048 long side. Median of seven projections per cell from an already prepared
model through the complete report. The timing excludes loading IFC, hashing
the report, materializing CAD entities, rendering and persistence. The runner
admitted the benchmark exclusively among registered tasks. Memory is the peak
additional live Rust allocation over the prepared model in a separate run.

| Depth | Baseline | Updated | Baseline MiB | Updated MiB | Ordered segments |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1.50 m | 1,188 ms | 295 ms | 317.7 | 59.2 | 29,032 |
| 4.52 m | 2,408 ms | 645 ms | 591.2 | 211.0 | 36,894 |

The two cases also matched on one and eight workers. These are local kernel
measurements. The timing of an entire consumer workflow depends on its own
IFC preparation, drawing and storage work.
