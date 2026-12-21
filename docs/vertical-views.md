# Vertical views, first slice of #15

Current accepts a vertical frame with a unit horizontal right axis (x, y, 0), up (0, 0, 1) and forward (−y, x, 0). The default and frozen profiles still reject vertical frames. The view origin is local to the rebased scene, in metres. A point is placed in the scene first. Its displacement from the view origin is dotted with right, up and forward to give paper X, paper Y and depth. Reversing both horizontal axes at a fixed origin preserves height and reverses paper X.

Use PreparedIfc::prepare_vertical with cut participation for sections. For elevations place the plane outside the building and disable cut participation. All mesh batches retain object order, placements and attribution. No horizontal storey filter applies. Only geometry at the near plane contributes cuts. Edges and occluders use the existing Current clipping interval from zero to the requested depth, including the usual boundary tolerances. The frame defines an infinite plane, without any implicit crop. Weld keys recover the scene coordinates before snapping. The guide and fast sketch are approximate. Their signed slider coordinate increases towards the viewer from the chosen pivot.

The generator uses vertical-view/1 and output contract 2. Existing downward-plan/4, SharedV2 and legacy generation keep their meanings. No new saved reference recipe, crop, reflected ceiling, oblique projection, hidden-line or sheet-layout support is included here.

The IFC plan tests use a sloping asymmetric triangle in a rebased scene, independent cut coordinates, reversed sight, a rotated 3-4-5 basis, depth exclusion, provenance and explicit rejection by older profiles.

A 64-bit vertical Current view admits at most 2,097,152 nondegenerate clipped visibility triangles. The downward and wasm32 limit remains 1,048,576. The other visibility budgets remain unchanged. The additional million triangles can cost about 112 MiB for the triangle and bounds arrays, plus indexing overhead. Exceeding any budget still fails explicitly. Do not silently shorten the requested sight depth.
