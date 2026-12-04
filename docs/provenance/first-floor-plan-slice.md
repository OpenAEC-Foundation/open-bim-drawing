# First floor-plan slice provenance

Project license: LGPL-3.0-or-later, selected by the user on 1 December 2026 to match Suite. LICENSE contains the Suite license text, including the GPL terms incorporated by LGPL.

## Selected implementation origins

- Open BIM Suite, commit `50bae3d24f4df55fe47ed739ac4cf4d2c826fa96`, `src/drawing.rs`: cut-plane intersection, scene-level welded feature edges, slab clipping and depth-raster visibility. Suite publishes these sources under LGPL-3.0-or-later. Copyright remains with their original authors/Open BIM Suite Contributors.
- Open CAD Studio, commit `f50150bf4bda58d18b9e7376ae480d23ede67721`, `crates/ocs_io/src/ifc_plan/section.rs`: the sourced adaptation credits Suite v2026.46.5 and was originally distributed under GPL-3.0 using LGPL section 2(b). The user identifies this adaptation as their own implementation and selected LGPL-3.0-or-later for this extraction. Their rightsholder-owned adaptations are included under that additional grant, preserving Suite-origin credit. This does not relicense other OCS code or third-party contributions.
- Source tables, borrowed-scene adapters, validation, direct-attribution interval atomization, generation metadata and comparison tooling are new implementation work for this project. They are distributed under the project license.

`engine/cut.rs`, `edges.rs` and `visibility.rs` adapt the selected geometric stages to f64 calculations, neutral batches and owned attribution tables. They preserve the scene-level adjacency and raster sampling policy. Material/presentation handling and full-span contributor atomization are added around that kernel. This is modified source, not a byte-identical extraction.

Exact SHA256 hashes of the pinned original Git blobs and the selected test-only helper additions are recorded in [reference-sources.json](reference-sources.json). [The OCS snapshot](sources/ocs-section-f50150bf.rs.txt) preserves the original header and original blob bytes; it is provenance evidence, not a compiled module. Hashes are obtained from the pinned Git objects, not from connector-normalized line endings.

## License decision record

Suite issue 333 did not contain a bespoke extraction agreement when inspected. Such an agreement is not a prerequisite for use already permitted by the published license. The earlier blanket agreement blocker was withdrawn. The user's project-license choice and statement of authorship resolve the route for their own adaptations; existing third-party license and notice obligations remain applicable.

No code from the remaining GPL-only OCS application is imported into the core. Test-only helpers in each consumer retain the consumer repository's licensing context. No public issue message, push, publication or production consumer migration is performed by this slice.

## Source authorship verification

OCS `section.rs` was introduced by Bjorn Fidder in commit `58efbca8aa50391314f98a8d1454a8cc3b6723da` (Add IFC2PLAN for editable floor plans from IFC), at `src/ifc_plan/section.rs`. Hakan Seven moved it to `crates/ocs_io/src/ifc_plan/section.rs` in `b15b759b1dfb0ddd191a5e978fd58fc2367db9e0` (The file code becomes its own crate, ocs_io). GitHub path history lists these introduction/move events, and the original and selected pinned files have the identical Git blob `52de5264d356fe263ee2567141f8163c55999675` (12,023 bytes). Thus the selected adaptation has no additional intervening file modifications by another author. The Suite-origin notice and license obligations remain preserved.
