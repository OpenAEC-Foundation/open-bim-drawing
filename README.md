# Open BIM Drawing

**An open, shared library for generating 2D drawings from BIM models.**

Open BIM Drawing is a proposed headless Rust library for model-derived drawings,
intended to be developed within the [OpenAEC Foundation](https://github.com/OpenAEC-Foundation)
ecosystem and shared by [Open BIM Suite](https://github.com/OpenAEC-Foundation/open-bim-suite)
and [Open CAD Studio](https://github.com/HakanSeven12/OpenCADStudio). It should
also be useful to other BIM, CAD, and publishing tools.

> **Status:** project proposal. The library, its API, and the downstream
> integrations have not yet been implemented. The scope and code-extraction
> approach are open for review.

## Motivation

Open BIM Suite already generates floor plans, sections, and elevations from
model geometry. Open CAD Studio's IFC2PLAN command and IFC XREF workflow use
an adaptation of that projection code. Maintaining independent implementations
makes it harder to share geometry improvements and regression tests.

The aim is one reusable generator with application-independent output, including
the BIM provenance needed to identify, inspect, and later update derived
drawing geometry. This is not a new CAD editor or a new file format.

## Proposed architecture

```mermaid
flowchart TD
    I["STEP IFC file"] --> IA["IFClite adapter"]
    X["IFCX file"] --> XA["IFCX adapter (proposed)"]
    A["Application runtime BIM model"] --> N["Source-identified projection input"]
    IA --> N
    XA --> N
    N --> K["Shared projection core"]
    K --> R["Projected view with provenance"]
    R --> P["Application preview / rendering"]
    R --> C["IFCCAD adapter"]
    C --> D["IfccadDocument"]
```

### Proposed Rust crates

| Crate | Responsibility |
| --- | --- |
| `bim-drawing` | Model-independent projection core: cutting, visibility, occlusion, source-aware 2D geometry. |
| `bim-drawing-ifc` | Adapt STEP IFC models read through IFClite to the core's input. |
| `bim-drawing-ifcx` | Future adapter for IFCX files, preferably reusing `ifcx-rs` and shared composition/geometry extraction. |
| `bim-drawing-ifccad` | Materialize projection results as native IFCCAD drawing content. |

Crate names and interfaces are provisional.

The core accepts already loaded, source-identified geometry and explicit view
parameters, rather than requiring a particular input file format. Its small
neutral geometry types are consistent with IFCCAD conventions, but do not
depend on a CAD document model, IFClite, a UI, or a renderer. For example, a
material region is a geometric result with a material relationship, not yet a
CAD Hatch with a chosen drawing pattern.

### Input routes

The project distinguishes file parsing and BIM model evaluation from projection.
Three input routes ultimately supply the same source-identified geometry,
placements, units and explicit view parameters to the core:

- **STEP IFC file:** use the native Rust IFClite processing pipeline to read
  the IFC and evaluate its geometry, retaining source identities.
- **IFCX file:** provide a future adapter for composed IFCX models, preferably
  following the shared [`ifcx-rs`](https://github.com/OpenAEC-Foundation/ifcx-rs)
  route. Resolve composition, imports, occurrence placements, and supported
  geometry before projecting. IFClite also offers IFCX support through its
  `@ifc-lite/ifcx` package; this is distinct from the native Rust STEP
  processing API and is not assumed to be a drop-in Rust IFCX loader.
- **Already loaded BIM model:** accept geometry directly from a caller's
  in-memory model, for example Open BIM Suite's runtime `Model`, whether it
  was loaded from IFC or IFCX, another supported format, or constructed and
  edited in the Modeller. No export to IFC or second parsing pass is required.

Open BIM Suite currently uses IFClite for STEP IFC and `ifcx-core` for IFCX
parsing, with its own composition and scene extraction. The ongoing
[Suite #220](https://github.com/OpenAEC-Foundation/open-bim-suite/issues/220)
work proposes sharing more of the IFCX composition through `ifcx-rs`.
The IFCX file adapter should build on a qualified shared route rather than
introducing a third independent IFCX reader. Its implementation and coverage
are follow-up work, not prerequisites for extracting the projection core or
using the existing application runtime models.

A projection API can supply a lightweight runtime preview or the input to an
adapter. An optional document API can produce an owned, typed
`ifccad::IfccadDocument` for a new editable drawing without serializing a
temporary file. The adapter supplies CAD-specific identities, layers,
appearance, patterns, and ownership. It must report unsupported or changed
semantics rather than silently flattening them.

For standalone drawings, prefer materializing an `IfccadDocument` once and
using the existing typed OpenCADDocument conversion when a CAD runtime needs
`Document`. This reuses one CAD mapping, without an intermediate file.
The trade-offs are an additional in-memory conversion, compatible dependency
versions, and the need to explicitly preserve provenance and report any
unsupported semantics. An optional direct mapping from the projection result
to OpenCADDocument remains possible for live references or other workloads
where measured cost or a demonstrated semantic gap justifies it. Do not
require document materialization for a projection-only preview.

An existing drawing is not replaced on every regeneration. The consuming
application owns editing, stable CAD identities, local overrides, associativity,
collision and split/merge handling, and undo/redo. The shared generator returns
source-aware geometry and evidence of continuity to support those updates.

## Development direction

### First contribution: shared floor-plan generation

- Select the currently applicable common projection code from Suite and OCS,
  keeping each application's existing behavior within the agreed scope.
- Accept meshes with explicit units, placements and source occurrence identities,
  and a bounded orthographic floor-plan definition (cut height and view depth).
- Generate cut and visible projection line segments, retaining the contributing
  source object(s) and the projection role through clipping and deduplication.
- Keep the projection output independent of DWG handles and IFCCAD allocation.
- Add shared, small regression fixtures and compare semantic results with both
  applications before dependency adoption.

### Follow-up contributions

- Improve visible silhouettes while preserving depth-based occlusion.
- Add direct IFCX file input through the agreed shared IFCX reader and
  composition route; verify the result against equivalent already-loaded input.
- Support the existing vertical sections, elevations, ceiling/structural views
  and hidden-line behavior where agreed with consumers.
- Preserve material-part boundaries and closed cut-face loops, including holes.
- Carry native line-pattern and hatch intent where supported; keep material-to-
  pattern choices and scale-dependent drawing rules explicit, rather than
  reducing all patterns to rendered strokes.
- Extend to analytic curves, polylines and symbols where their source semantics
  can be established.
- Investigate reusable drawing rules and automatic annotation separately from
  the initial projection extraction.

These are directions, not claims of implemented support. Select and qualify
each increment against real consumer requirements.

## Identity and interoperability

A generated line or region can derive from more than one BIM object. A
source relationship should include the source dataset/occurrence, a persistent
object identity when available, and an explicit generation role; file paths,
STEP entity numbers and runtime CAD handles alone are not durable identities.

The generator should preserve this provenance from the model through projection
and clipping, and report ambiguous correspondence rather than guessing.
Project/view ownership, the persistent generation recipe, and local CAD edits
are defined by the application's shared documentation and IFCCAD contracts.
DWG/DXF exchange remains the responsibility of the consuming application
and its CAD document layer.

## Adoption and compatibility

Suite and OCS should explicitly pin reviewed commits or releases of the shared
library. Changes to this repository's main branch do not automatically change
a consumer's build. Each consumer updates its selected revision and runs its
own regressions. Keep cross-consumer fixtures in the shared library, including
tests for source provenance, occlusion, and numerical correctness.

Initial cooperation and migration are discussed in:

- [Open BIM Suite #333 - shared floor-plan and CAD conversion library](https://github.com/OpenAEC-Foundation/open-bim-suite/issues/333).
- [Open CAD Studio #3338 - IFC2PLAN](https://github.com/HakanSeven12/OpenCADStudio/pull/3338).
- [Open CAD Studio #3662 - IFC floor plans as external references](https://github.com/HakanSeven12/OpenCADStudio/pull/3662).
- [Open BIM Suite #329 - visible silhouettes and occlusion](https://github.com/OpenAEC-Foundation/open-bim-suite/issues/329).
- [IFCCAD #13 - associative updates and stable generated-geometry identity](https://github.com/OpenAEC-Foundation/ifccad/issues/13).

## Design proposals

The current input/output proposals are documented separately from implementation:

- [Projection input interface and Rust types](docs/superpowers/specs/2026-12-01-projection-input-design.md).
- [ProjectedView output and optional derivation evidence](docs/superpowers/specs/2026-12-01-projected-view-design.md).
- [Manual continuity examples and information limits](docs/superpowers/specs/2026-12-01-projected-view-continuity-examples.md).
- [Compatibility with existing Suite and OCS implementations](docs/superpowers/specs/2026-12-01-projection-consumer-compatibility.md).
- [First floor-plan slice implementation plan](docs/superpowers/plans/2026-12-01-first-floor-plan-slice.md).

The concrete first output uses straight segments with source attribution.
Retained derivations are optional; analytic curves and correspondence algorithms
remain future work. These documents are proposals, not claims of implemented support.

## License and contributions

The project intends to be openly developed and jointly reviewed. Before
extracting code, agree the license and provenance with the maintainers of the
source implementations: Suite's original projection code and OCS's adaptation
have different license headers. This proposal does not select a final license
or import any existing implementation. Do not assume that a new repository
license can relicense previously published third-party code.
