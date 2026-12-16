# Open BIM Drawing

**Open BIM Drawing generates 2D CAD drawings from IFC models.** The library
currently supports floor plans viewed from above.

<p align="center">
  <a href="https://www.youtube.com/watch?v=p3Qmz3xxpWk">
    <img src="https://i.ytimg.com/vi/p3Qmz3xxpWk/maxresdefault.jpg" width="640" alt="A 3D IFC house model beside its 2D CAD floor plan in Open CAD Studio">
  </a>
  <br>
  <a href="https://www.youtube.com/watch?v=p3Qmz3xxpWk">Watch the IFC to CAD demo by SPB Production on YouTube</a>
</p>

Choose a storey, a cut height and a viewing depth. The plan distinguishes
**cut lines**, such as the outline of a wall at the cut height, from
**visible lines** below the cut, such as the edge of a table. Each line records which
model objects contributed to it, even where several objects share an edge.

[Open CAD Studio](https://github.com/HakanSeven12/OpenCADStudio) uses this
library to generate plans in two ways. The links below jump to each workflow
in the video.

| Goal | Use |
| --- | --- |
| Edit the generated lines directly in CAD | [IFC2PLAN](https://www.youtube.com/watch?v=p3Qmz3xxpWk&t=49s) to create ordinary CAD entities in your drawing. |
| Draw against a model that will change | [IFC external reference (XREF)](https://www.youtube.com/watch?v=p3Qmz3xxpWk&t=340s) to reload the plan when you receive a new IFC revision and keep your own drafting separate. |

Open BIM Drawing calculates the linework. The CAD application turns it into
drawing entities, assigns layers, manages dimensions and saves files such as
DWG or DXF.

## Roadmap

### Keep drawings useful when the model changes

If a wall moves 200 mm, a dimension snapped to its face should follow that
face. If the wall was replaced, the drafter should be able to check the
attachment before accepting a new one.

- **Associative dimensions** ([#21](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/21)) — find the same point on a moved object when regenerating an XREF or an editable view. This builds on work to match lines across revisions ([#7](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/7)).
- **Revision review** ([#25](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/25)) — show what changed in a reloaded plan and which IFC objects caused the change.
- **Editable views** ([#14](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/14)) — keep the link to the IFC model while allowing local CAD edits and resolving conflicts on reload.

### Use more of the information in the IFC

- Put walls, doors and other elements on configurable CAD layers by element type and by whether they are cut or seen below ([#26](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/26)).
- Label rooms with names, numbers and areas from IFC spaces ([#27](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/27)).
- Draw door swings and conventional door and window symbols ([#28](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/28)).
- Identify cut regions, openings and material boundaries so CAD applications can hatch them correctly ([#11](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/11)).

### Improve drawing quality and add more views

| Area | Work to follow |
| --- | --- |
| Line quality | Investigate long diagonals across rooms ([#22](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/22)), ambiguous mesh edges ([#3](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/3)) and visibility near outlines ([#12](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/12)). Test wall junctions ([#8](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/8)) and define how overlapping lines should meet ([#9](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/9)). |
| Model diagnostics | Trace geometry warnings to objects and lines ([#23](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/23)) and preserve precision across large models ([#19](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/19)). |
| More drawing types | Generate sections, elevations and reflected ceiling plans ([#15](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/15)) and support hidden lines in structural plans ([#16](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/16)). |
| Terrain | Distinguish terrain from building elements ([#24](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/24)) and define when terrain sections can be closed ([#18](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/18)). |
| Integrations | Give each Open CAD Studio preview a unique result ID ([#4](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/4)) and verify which [Open BIM Suite](https://github.com/OpenAEC-Foundation/open-bim-suite) drawing workflows can use the shared library ([#17](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/17)). |

[Browse all issues or suggest an improvement](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues). For unexpected
linework, a screenshot, the cut height and viewing depth, and a small IFC
example you can share will help us reproduce the problem.

## For developers

### Run the examples

From the repository root, use stable Rust and Cargo. On the shared Windows
development machine, run build and test commands through the [build coordinator](AGENTS.md).

```sh
cargo run --locked -p bim-drawing-ifc --example prepare_ifc -- crates/bim-drawing-ifc/tests/fixtures/two-walls.ifc demo 1.2 1.5
```

The [IFC example](crates/bim-drawing-ifc/examples/prepare_ifc.rs) loads the
file once and prints storeys, selection statistics and segment counts for
both full and depth-filtered projections. The arguments are the IFC path,
a source key you assign, the **absolute cut elevation** in metres and the
viewing depth in metres. The example writes its results to the console.

To project an [in-memory box](crates/bim-drawing/examples/floor_plan.rs)
without an IFC file, run the core example.

```sh
cargo run --locked -p bim-drawing --example floor_plan
```

### Integrate the library

1. **Prepare geometry.** [`bim-drawing-ifc`](crates/bim-drawing-ifc) reads STEP IFC with IFClite. Call `load_ifc` once, then `PreparedIfc::prepare_plan` for each view. `GeometrySelection::DepthRange` filters whole objects after tessellation, so an object spanning multiple storeys can still appear in the plan. See [IFC preparation](docs/verification/ifc-preparation.md).
2. **Project a view.** [`bim-drawing`](crates/bim-drawing) is a headless Rust library with only the standard library at runtime. Applications with evaluated meshes can provide a borrowed `input::ProjectionScene` directly. `project` returns an owned report or an explicit failure. Keep the cut and projected roles and all contributors when creating CAD entities.
3. **Compare revisions.** `compare_views` matches unambiguous unchanged visible lines. With optional `FeatureEvidenceSet` records, `compare_feature_views` also handles verified translations and certain changes to rectangular boxes. See [line comparison](docs/verification/bounded-continuity/report.md) and [source feature comparison](docs/design/source-feature-comparison.md).

Keep source identity, revision, object occurrence and projection result ID
separate. One IFC GlobalId can contribute to many lines. A line may disappear
because it is hidden or filtered. Keep the last accepted view on failure and
review partial results before replacing it. The host application owns snap
intent, persistent CAD handles, dimension updates and undo.

### Projection profiles and compatibility

| Profile | When to use it |
| --- | --- |
| `SharedV2` | The frozen default used by `project` and the IFC example. |
| `Current` | Select explicitly with `project_with_profile` for object-scoped edges ([#1](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/1)), curved surface silhouettes ([#2](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/2)) and local depth tests. It reports `bim-drawing:downward-plan/4` and output contract 2. |
| `OcsLegacyV1` | Reproduce existing [legacy OCS references](docs/ocs-legacy-profile.md) using the full scene. Never silently upgrade a saved reference. |

Saved V3 snapshots can still be compared. The V3 generator has been retired.
Applications pin and test a library revision independently. See the
[visibility and silhouette checks](docs/verification/visibility-silhouettes/report.md)
for the scope and limitations of the current profile.

### Run the tests

The parity tests use frozen reference exports from Open CAD Studio and Open
BIM Suite. They require Python 3 available as `python` to check the reference files.

```sh
cargo test -p bim-drawing --locked
cargo test --workspace --locked
```

See the [floor plan verification](docs/verification/first-floor-plan-slice.md)
and [IFClite contour evaluation](docs/verification/ifclite-contour/report.md)
([#10](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/10)) for the fixtures and comparison methods.

## License

[LGPL-3.0-or-later](LICENSE). Open BIM Suite copyright notices are retained.
The author's Open CAD Studio adaptations are included under a separate grant
for this project. Other Open CAD Studio code remains under its original terms.
See the [source provenance record](docs/provenance/first-floor-plan-slice.md).
