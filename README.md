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
    I["STEP IFC / IFClite"] --> K["Shared projection core"]
    A["Already loaded BIM or IFCX geometry"] --> K
    K --> R["Projected view with provenance"]
    R --> P["Application preview / rendering"]
    R --> C["IFCCAD adapter"]
    C --> D["Editable IfccadDocument"]
```

### Proposed Rust crates

| Crate | Responsibility |
| --- | --- |
| `bim-drawing` | Model-independent projection core: cutting, visibility, occlusion, source-aware 2D geometry. |
| `bim-drawing-ifc` | Adapt STEP IFC models read through IFClite to the core's input. |
| `bim-drawing-ifccad` | Materialize projection results as native IFCCAD drawing content. |

Crate names and interfaces are provisional.

The core accepts already loaded, source-identified geometry and explicit view
parameters, rather than requiring a particular input file format. Its small
neutral geometry types are consistent with IFCCAD conventions, but do not
depend on a CAD document model, IFClite, a UI, or a renderer. For example, a
material region is a geometric result with a material relationship, not yet a
CAD Hatch with a chosen drawing pattern.

A projection API can supply a lightweight runtime preview or the input to an
adapter. An optional document API can produce an owned, typed
`ifccad::IfccadDocument` for a new editable drawing without serializing a
temporary file. The adapter supplies CAD-specific identities, layers,
appearance, patterns, and ownership. It must report unsupported or changed
semantics rather than silently flattening them.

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

## License and contributions

The project intends to be openly developed and jointly reviewed. Before
extracting code, agree the license and provenance with the maintainers of the
source implementations: Suite's original projection code and OCS's adaptation
have different license headers. This proposal does not select a final license
or import any existing implementation. Do not assume that a new repository
license can relicense previously published third-party code.


