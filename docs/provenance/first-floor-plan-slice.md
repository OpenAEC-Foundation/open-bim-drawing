# First floor-plan slice provenance

Status: license route selected by the user on 1 December 2026: LGPL-3.0-or-later, matching Suite. Source-level verification/notices remain part of Task 0. No projection implementation has been imported or adapted.

## Selected source baseline

- Suite: 50bae3d24f4df55fe47ed739ac4cf4d2c826fa96; src/drawing.rs, repository manifest LGPL-3.0-or-later. Candidate stages: plane intersection, feature edges, slab clipping and depth-raster visibility.
- OCS: f50150bf4bda58d18b9e7376ae480d23ede67721; crates/ocs_io/src/ifc_plan/section.rs and mod.rs. The section source identifies adaptation from Suite v2026.46.5 and distribution under GPL-3.0. Use as a comparison baseline; do not assume its modifications can be imported under Suite's license.

## Agreement evidence checked

https://github.com/OpenAEC-Foundation/open-bim-suite/issues/333 remains a proposal. Its issue body describes future discussion and its comments collection was empty when checked. No explicit shared-library license choice or extraction agreement was found there. The repository README and approved implementation plan require this agreement before source extraction.

The chosen project license is LGPL-3.0-or-later. Existing license grants, source coverage and notice obligations must be verified for the selected Suite code; a new bespoke maintainer permission is not inherently required for use already permitted by its published license. Original-byte source hashes and final selected-function notices remain open before extraction.

## Concrete proposed route for decision

Base the kernel on the existing Suite source and retain LGPL-3.0-or-later and required notices; use the OCS adaptation as a reference for behavioral comparison, without importing its GPL adaptation code into that route. The user selected the same license as Suite. This records the user's project decision, not a claim that upstream maintainers made a new agreement. GPL-only adaptation code must not be relabeled LGPL.

Ruling: the earlier mandatory wait for a new maintainer agreement was too broad. Continue under the verified published license and the user's project-license choice, preserving per-source checks and required notices. If a selected component is not covered by that route, isolate it and resolve that concrete component rather than blocking all work on hypothetical incompatibility.

## User-authored OCS adaptations

The user stated that they implemented the OCS adaptation themselves. Together with their choice of LGPL-3.0-or-later for this project, their own contributions can be included under that route insofar as they hold the relevant copyright. Prior GPL distribution does not by itself prevent an additional license grant by the rightsholder. Preserve the Suite-origin notices and distinguish any other contributors or third-party components; this is not blanket permission to relicense the entire OCS repository.

The earlier categorical exclusion of all OCS adaptation code is superseded for the user's own contributions. Source-level authorship/coverage checks remain part of the extraction record, not a demand for a new blanket upstream agreement.
