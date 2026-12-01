# First floor-plan slice provenance

Status: Task 0 OPEN, checked 1 December 2026. No projection implementation has been imported or adapted.

## Selected source baseline

- Suite: 50bae3d24f4df55fe47ed739ac4cf4d2c826fa96; src/drawing.rs, repository manifest LGPL-3.0-or-later. Candidate stages: plane intersection, feature edges, slab clipping and depth-raster visibility.
- OCS: f50150bf4bda58d18b9e7376ae480d23ede67721; crates/ocs_io/src/ifc_plan/section.rs and mod.rs. The section source identifies adaptation from Suite v2026.46.5 and distribution under GPL-3.0. Use as a comparison baseline; do not assume its modifications can be imported under Suite's license.

## Agreement evidence checked

https://github.com/OpenAEC-Foundation/open-bim-suite/issues/333 remains a proposal. Its issue body describes future discussion and its comments collection was empty when checked. No explicit shared-library license choice or extraction agreement was found there. The repository README and approved implementation plan require this agreement before source extraction.

No new source license is asserted. Do not invent LICENSE contents or package license metadata. Original-byte source hashes and final selected-function notices remain open until the source route is agreed and frozen for implementation.

## Concrete proposed route for decision

Base the kernel on the existing Suite source and retain LGPL-3.0-or-later and required notices; use the OCS adaptation as a reference for behavioral comparison, without importing its GPL adaptation code into that route. This is a proposed project decision, not a recorded agreement or legal conclusion. Record the maintainer agreement or the user's applicable project decision and provenance evidence before proceeding.
