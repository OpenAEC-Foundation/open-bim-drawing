Original synthetic IFC4 for semantic tests. Two rooms without geometry (#15 and #16) share a boundary wall. #15 has mm² net and m² gross. #16 has only m² gross. #25 has no area. Wall #20 overrides the type inherited by #21.

#16 is nested in #15 on storey #12. #25 has the same LongName on storey #19 with a rotated parent and translation (1, 2, 3) m. Both storeys must be queryable even without usable placement.

In rooms-revised.ifc room #15 is now #115, renamed to Study with 14 m² net, same GlobalId. #47 intentionally has no wall classification.

In room-solid.ifc a space spans the whole 4 m wall and rises above it. At a 1.2 m cut the wall alone must supply the interval from x = −2 to +2 at y = 0.1 m. Schema variants exercise reader slots only and are not validation examples.

In boundaries.ifc, #23 and #24 name opposite rooms at a common wall. #31 is virtual. #32 and #33 are corresponding second-level records, one on an external spatial element. Only #32 supplies connection geometry. Synthetic controls test data extraction only.

In openings.ifc, host #20 has three explicit openings. A door and a window on another storey fill two of them. The third is unfilled. All endpoints lack geometry. The test introduces shared openings, repeats and a non-door filling.

The combined read test generates 512 repeated void and 512 repeated fill relationships at one opening. Each link has its own STEP identity. All host rows must share the same slice of fillings. A smaller requested relationship budget must reject the entire read.
