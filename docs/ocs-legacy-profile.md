# Persisted OCS IFC references

New drawings use `ProjectionProfile::SharedV2` (also the default `project`).
Existing OCS `OPENAEC_IFC_XREF` v1 references use `OcsLegacyV1` through the same
borrowed scene interface and attributed `ProjectedView` output. Applications own
their CAD conversion, XREF metadata, handles and associations; projection stays
in this crate.

Legacy freezes the original OCS f32 geometry algorithm, triangle subdivisions,
depth raster and cut-first exact-endpoint deduplication. It does not merge
collinear spans. Its generator semantics are `ocs-legacy-plan` revision `1`;
projected attribution uses `LegacyFeatureEdge` because the original algorithm
did not retain the distinction between boundary and crease. Actual raster
parameters are recorded. No derivation evidence or general continuity matcher
is implemented.

The legacy profile accepts only downward views with zero view-plane offset,
evaluated f32 metre buffers, identity placements, full batch participation,
normal presentation, no part/material/seam overrides and the original fixed
20-degree/2048-pixel settings. Repeated overlapping triangle ranges of the same
mesh occurrence are rejected; separately supplied coincident meshes retain
the original behavior. Other requests fail explicitly. IFC callers must
prepare `GeometrySelection::All`: the original global adjacency and raster grid
can change even when removed geometry lies outside the visible depth.

Projection compatibility also assumes compatible evaluated input. The IFC route
currently uses `OcsCompatibleV1` preparation and pins IFClite 30.0.0. A future
tessellator/preparation upgrade must not silently change the input of persisted
v1 references: qualify that preparation separately or introduce an explicit
migration. Freezing only the projection algorithm cannot preserve handles when
its upstream mesh subdivision changes.

Strict IFC loading still rejects duplicate GlobalIds. Classification scans
source-schema IfcRoot instances before geometry exclusion, including products
without representations, without retaining their decoded records. An explicit
`IfcLoadPolicy` can retain them with a diagnostic. Both affected objects then
receive distinct snapshot-local projection identities; original IFC metadata
remains available to the CAD adapter. This does not confer persistent identity.
Applications must show load/projection warnings and treat these references as
ineligible for persistent correspondence.

The legacy kernel is adapted from OCS blob
`52de5264d356fe263ee2567141f8163c55999675`, unchanged between the recorded
f50150bf baseline and e766db75 upstream main. Geometry arithmetic and edge-hash
ordering remain frozen. Adaptations are borrowed buffers, source labels as
`usize`, and raster metadata capture. See `provenance/reference-sources.json`
for the source authorship and captured source. Bjorn Fidder, author of the OCS
adaptation, authorized its shared LGPL-3.0-or-later reuse in this project; the
original Suite algorithm is LGPL-3.0-or-later. The captured historical OCS file
retains its original license notice.

Compatibility is version-bound, not an automatic old-to-new migration. A host
must keep saving the legacy version on old references and reject unknown
profiles. It may remove this profile only after a deliberate supported migration
or an announced end to reading that persisted version.
