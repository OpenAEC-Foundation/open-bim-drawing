# Optional bounded source-feature comparison

`compare_views` retains the strict `unchanged-visible-line/1` contract.
`compare_feature_views` is an additional `source-features/1` policy; it does not
change projection or promise general physical edge identity.

A `FeatureEvidenceSet` is bound to a comparison result and producer revision.
Each record identifies the full source/object occurrence, world bounds, source
placement orientation, a complete normalized geometry digest and a verified class.
It is optional. Old snapshots without evidence can only use unchanged strokes.
Dense indices, digest values and box face locations are not persistent CAD IDs.

The first source rules are:

- Planar translation: the complete evaluated mesh digest and extents agree,
  source orientation and world Z bounds agree, and the final whole stroke exists
  under the same translation with a mutually unique full contributor set.
- Box face deformation: both producers certify the whole object as a single
  closed axis-aligned rectangular prism with matching winding and orientation.
  Only full plan perimeter sides between adjacent corners may follow changed
  XY bounds. Partial spans, opening edges, diagonals and arbitrary meshes do not
  gain an affine bounding-box correspondence.

The object rule takes precedence over positional equality. If a box moves by
its own width, the old right face must not match the new left face occupying
its former position. Known changed orientation or unsupported deformation
therefore also excludes tempting coincident strokes. All contributors must
support the same endpoint transformation. Splits, merges and ambiguous strokes
remain unmatched. END/MID semantics and persistent source handles belong to the
consumer, which also applies the returned endpoint orientation.

The IFC producer hashes complete cyclically canonicalized triangles at one
micrometre precision, preserving winding and multiplicity. Reordering triangles
does not matter; retriangulation can conservatively lose a non-box proof. The
box certificate uses exact evaluated corners, independently of digest rounding:
eight corners, twelve distinct triangles, six complete faces and consistently
closed edges. It does not repair even a submicrometre dent into a box. Thin,
unsupported or unqualified geometry simply lacks optional evidence.

These are geometric policies over evaluated data. They do not prove that IFC
modelling intent survived a semantically indistinguishable symmetric edit.
IFClite placement must be resolvable; missing/invalid orientation evidence is
not inferred from a symmetric bounding box. F32 preparation, micrometre digest
bins, changed tessellation, changed depth and visibility splits can cause safe
refusals. Broader motion/deformation and source-feature policies need separate
qualification.

The IFC producer accepts single rectangular extrusions, identity-mapped
faceted BRep bodies, and bodies made of multiple valid rectangular extrusions.
The latter can be direct or reached through one identity mapping. A compound
body's digest combines its evaluated triangles with the sorted complete local
records of its components. Each record includes the solid and profile
positions and orientations, extrusion direction, and dimensions. Reordering
the items or renumbering STEP records preserves the proof. Moving or rotating a
component invalidates it, including a symmetric rotation that leaves the triangle
mesh or exterior bounds identical. The shape proof supports a translation of the
whole body. Its class remains an evaluated mesh.

The new digest domain covers bodies that previously supplied no evidence. The
existing digest for other bodies and the evidence and projection contracts
remain compatible with saved records. Compound bodies need usable preparation
coverage, unambiguous records, and a valid product placement. Unsupported or
invalid representations still project without the optional motion proof.

Snapshots retain actual preparation and completion state. The new comparison
can report all lines unmatched for usable uncertain output; it never relabels
that output qualified. Fully localized preparation failures exclude the known
objects; incomplete top-N diagnostics cannot certify localization. Structural
corruption and unsupported comparison context still return errors. Consumers
own the separate decision to regenerate usable output with fresh keys, retire
unproven bindings and preserve last displayed dimension values.

Package version, snapshot/evidence contracts, producer revision, generation
semantics and comparison policy are distinct. A version label never establishes
correspondence. Future projection changes can reuse the same source evidence
without archiving every historical projection algorithm; they may still require
explicit reader/context-policy extensions and fresh keys for unproven strokes.
