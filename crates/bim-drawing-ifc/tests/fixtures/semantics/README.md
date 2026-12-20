Original synthetic IFC4 for semantic tests. Two rooms without geometry (#15 and #16) share a boundary wall. #15 has mm² net and m² gross. #16 has only m² gross. #25 has no area. Wall #20 overrides the type inherited by #21.

#16 is nested in #15 on storey #12. #25 has the same LongName on storey #19 with a rotated parent and translation (1, 2, 3) m. Both storeys must be queryable even without usable placement.

In rooms-revised.ifc room #15 is now #115, renamed to Study with 14 m² net, same GlobalId. #47 intentionally has no wall classification.
