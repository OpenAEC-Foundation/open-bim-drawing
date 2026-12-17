#[path = "../examples/point_reload_support/capture.rs"]
mod capture;

use bim_drawing::{compare::*, output::PersistentId};
use bim_drawing_ifc::*;

fn load(bytes: &[u8]) -> PreparedIfc {
    load_ifc(
        bytes,
        &IfcLoadOptions {
            source: IfcSourceDescriptor {
                identity: id("source"),
                coordinate_system: id("world"),
            },
            profile: IfcPreparationProfile::OcsCompatibleV1,
        },
    )
    .unwrap()
    .model
}
fn id(s: &str) -> PersistentId {
    PersistentId {
        scheme: "test".into(),
        value: s.into(),
    }
}
const WALLS: &[u8] = include_bytes!("fixtures/two-walls.ifc");

#[test]
fn moving_a_single_swept_solid_within_its_product_keeps_its_shape_evidence() {
    let authored = std::str::from_utf8(WALLS)
        .unwrap()
        .replace(
            "#42=IFCRELCONTAINEDINSPATIALSTRUCTURE",
            "#80=IFCCARTESIANPOINT((0.,0.,0.));\n\
         #81=IFCAXIS2PLACEMENT3D(#80,#2,#3);\n\
         #82=IFCEXTRUDEDAREASOLID(#22,#81,#2,3.);\n\
         #83=IFCSHAPEREPRESENTATION(#7,'Body','SweptSolid',(#82));\n\
         #84=IFCPRODUCTDEFINITIONSHAPE($,$,(#83));\n\
         #42=IFCRELCONTAINEDINSPATIALSTRUCTURE",
        )
        .replace("#33,#25,$,.STANDARD.", "#33,#84,$,.STANDARD.");
    let moved = authored.replace(
        "#80=IFCCARTESIANPOINT((0.,0.,0.));",
        "#80=IFCCARTESIANPOINT((0.125,0.,0.));",
    );
    let feature = |ifc: &str| {
        capture::load(ifc.as_bytes())
            .unwrap()
            .model
            .feature_evidence(id("result"), id("xref"))
            .objects
            .into_iter()
            .find(|f| capture::object(&f.object.identity) == Some("0000000000000000000007"))
            .expect("one complete authored solid")
    };
    let before = feature(&authored);
    let after = feature(&moved);
    assert_eq!(
        before.normalized_shape_digest,
        after.normalized_shape_digest
    );
    assert_eq!(before.source_orientation, after.source_orientation);
    for (a, b) in before.bounds_metres.iter().zip(after.bounds_metres.iter()) {
        assert_eq!(*b, [a[0] + 0.125, a[1], a[2]]);
    }

    let reshaped = feature(&authored.replace(
        "#22=IFCRECTANGLEPROFILEDEF(.AREA.,$,#21,0.2,4.);",
        "#22=IFCRECTANGLEPROFILEDEF(.AREA.,$,#21,0.25,4.);",
    ));
    assert_ne!(
        before.normalized_shape_digest,
        reshaped.normalized_shape_digest
    );
}

#[test]
fn authored_polyline_sweep_with_axis_proves_translation_and_detects_a_profile_edit() {
    let authored = std::str::from_utf8(WALLS)
        .unwrap()
        .replace("(6.,0.,0.)", "(216.,0.,0.)")
        .replace(
            "#22=IFCRECTANGLEPROFILEDEF(.AREA.,$,#21,0.2,4.);",
            "#70=IFCCARTESIANPOINT((-0.1,-2.));\n\
             #71=IFCCARTESIANPOINT((0.1,-2.));\n\
             #72=IFCCARTESIANPOINT((0.1,-0.2));\n\
             #73=IFCCARTESIANPOINT((0.,-0.2));\n\
             #74=IFCCARTESIANPOINT((0.,0.2));\n\
             #75=IFCCARTESIANPOINT((0.1,0.2));\n\
             #76=IFCCARTESIANPOINT((0.1,2.));\n\
             #77=IFCCARTESIANPOINT((-0.1,2.));\n\
             #78=IFCPOLYLINE((#70,#71,#72,#73,#74,#75,#76,#77,#70));\n\
             #79=IFCPOLYLINE((#70,#77));\n\
             #80=IFCSHAPEREPRESENTATION(#6,'Axis','Curve2D',(#79));\n\
             #22=IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,$,#78);",
        )
        .replace(
            "IFCPRODUCTDEFINITIONSHAPE($,$,(#24));",
            "IFCPRODUCTDEFINITIONSHAPE($,$,(#24,#80));",
        );
    let feature = |ifc: &str| {
        capture::load(ifc.as_bytes())
            .unwrap()
            .model
            .feature_evidence(id("result"), id("xref"))
            .objects
            .into_iter()
            .find(|f| capture::object(&f.object.identity) == Some("0000000000000000000007"))
            .expect("a closed source sweep has exact authored evidence")
    };
    let before = feature(&authored);
    let placed = authored.replace("(216.,0.,0.)", "(216.017,0.,0.)");
    let after = feature(&placed);
    assert_eq!(
        before.normalized_shape_digest,
        after.normalized_shape_digest
    );
    for side in 0..2 {
        assert!(
            (after.bounds_metres[side][0] - before.bounds_metres[side][0] - 0.017).abs() < 1e-10
        );
    }
    let edited = feature(&authored.replace("(0.,-0.2)", "(-0.02,-0.2)"));
    assert_eq!(before.bounds_metres, edited.bounds_metres);
    assert_ne!(
        before.normalized_shape_digest,
        edited.normalized_shape_digest
    );
}

#[test]
fn complete_boxes_and_source_translation_are_certified_from_real_ifc() {
    let a = load(WALLS).feature_evidence(id("old"), id("xref"));
    let b = load(include_bytes!("fixtures/wall-moved.ifc")).feature_evidence(id("new"), id("xref"));
    assert_eq!(a.objects.len(), 2);
    assert_eq!(b.objects.len(), 2);
    for (a, b) in a.objects.iter().zip(&b.objects) {
        assert_eq!(a.object, b.object);
        assert_eq!(a.normalized_shape_digest, b.normalized_shape_digest);
        assert!(matches!(
            a.class,
            GeometryFeatureClass::CompleteAxisAlignedBox { .. }
        ));
        assert_eq!(a.class, b.class);
    }
    assert_ne!(a.objects[1].bounds_metres, b.objects[1].bounds_metres);
}

#[test]
fn length_change_changes_digest_but_preserves_verified_box_class() {
    let old = load(WALLS).feature_evidence(id("old"), id("xref"));
    let changed = String::from_utf8(WALLS.to_vec())
        .unwrap()
        .replace("#21,0.2,4.)", "#21,0.2,4.5)");
    assert_ne!(changed.as_bytes(), WALLS);
    let new = load(changed.as_bytes()).feature_evidence(id("new"), id("xref"));
    for (a, b) in old.objects.iter().zip(&new.objects) {
        assert_ne!(a.normalized_shape_digest, b.normalized_shape_digest);
        assert_eq!(a.class, b.class);
    }
}

#[test]
fn opening_cannot_be_certified_as_a_box_with_the_same_outer_bounds() {
    let evidence = load(include_bytes!("fixtures/wall-with-opening.ifc"))
        .feature_evidence(id("result"), id("xref"));
    assert_eq!(evidence.objects.len(), 2);
    assert!(matches!(
        evidence.objects[0].class,
        GeometryFeatureClass::CompleteAxisAlignedBox { .. }
    ));
    assert_eq!(
        evidence.objects[1].class,
        GeometryFeatureClass::EvaluatedMesh
    );
}

#[test]
fn explicit_representation_rotations_are_not_certified_as_box_deformation() {
    let old = load(WALLS).feature_evidence(id("old"), id("xref"));
    let text = std::str::from_utf8(WALLS).unwrap();
    for (needle, replacement, records) in [
        (
            "#22,#4,#2,3.)",
            "#22,#91,#2,3.)",
            "#90=IFCDIRECTION((0.,1.,0.));\n#91=IFCAXIS2PLACEMENT3D(#1,#2,#90);\n",
        ),
        (
            "#22,#4,#2,3.)",
            "#22,#91,#2,3.)",
            "#90=IFCDIRECTION((-1.,0.,0.));\n#91=IFCAXIS2PLACEMENT3D(#1,#2,#90);\n",
        ),
        (
            "#21=IFCAXIS2PLACEMENT2D(#20,$)",
            "#21=IFCAXIS2PLACEMENT2D(#20,#90)",
            "#90=IFCDIRECTION((0.,1.));\n",
        ),
        (
            "#21=IFCAXIS2PLACEMENT2D(#20,$)",
            "#21=IFCAXIS2PLACEMENT2D(#20,#90)",
            "#90=IFCDIRECTION((-1.,0.));\n",
        ),
    ] {
        let changed = text
            .replace(needle, replacement)
            .replace("ENDSEC;\nEND-ISO", &format!("{records}ENDSEC;\nEND-ISO"));
        assert_ne!(text, changed);
        let new = load(changed.as_bytes()).feature_evidence(id("new"), id("xref"));
        for a in &old.objects {
            if let Some(b) = new.objects.iter().find(|b| b.object == a.object) {
                assert_ne!(
                    a.source_orientation, b.source_orientation,
                    "explicit representation rotation must refuse the unchanged source frame"
                );
            }
        }
    }
}

#[test]
fn faceted_body_uses_verified_source_bounds_for_sub_millimetre_roundoff() {
    use std::fmt::Write as _;

    let vertices = [
        [0., 0., 0.],
        [1.2, 0., 0.],
        [1.2, 0.8, 0.],
        [0., 0.8, 0.],
        [0., 0., 3.],
        [1.2, 0., 3.],
        [1.2, 0.8, 3.],
        [0., 0.8, 3.],
    ];
    let mut records = String::new();
    for (i, [x, y, z]) in vertices.into_iter().enumerate() {
        writeln!(
            records,
            "#{}=IFCCARTESIANPOINT(({x:?},{y:?},{z:?}));",
            100 + i
        )
        .unwrap();
    }
    let faces = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ];
    for (i, [a, b, c, d]) in faces.into_iter().enumerate() {
        let edge = 110 + 3 * i;
        writeln!(
            records,
            "#{edge}=IFCPOLYLOOP((#{},#{},#{},#{}));",
            100 + a,
            100 + b,
            100 + c,
            100 + d
        )
        .unwrap();
        writeln!(records, "#{}=IFCFACEOUTERBOUND(#{edge},.T.);", edge + 1).unwrap();
        writeln!(records, "#{}=IFCFACE((#{}));", edge + 2, edge + 1).unwrap();
    }
    records.push_str(
        "#130=IFCCLOSEDSHELL((#112,#115,#118,#121,#124,#127));\n\
         #131=IFCFACETEDBREP(#130);\n\
         #24=IFCSHAPEREPRESENTATION(#7,'Body','Brep',(#131));",
    );
    let authored = std::str::from_utf8(WALLS)
        .unwrap()
        .replace(
            "#24=IFCSHAPEREPRESENTATION(#7,'Body','SweptSolid',(#23));",
            &records,
        )
        .replace("(6.,0.,0.)", "(44.628039,123.593913,0.)")
        .replace(
            "#32=IFCAXIS2PLACEMENT3D(#31,#2,#3);",
            "#99=IFCDIRECTION((0.996194698091745,-0.0871557427476695,0.));\n\
             #32=IFCAXIS2PLACEMENT3D(#31,#2,#99);",
        );
    let capture = |ifc: &str| {
        capture::load(ifc.as_bytes())
            .unwrap()
            .model
            .feature_evidence(id("result"), id("xref"))
            .objects
            .into_iter()
            .find(|f| capture::object(&f.object.identity) == Some("0000000000000000000007"))
            .expect("one complete faceted body")
    };
    let before = capture(&authored);
    let after = capture(&authored.replace("44.628039", "44.828039"));
    assert_eq!(
        before.normalized_shape_digest,
        after.normalized_shape_digest
    );
    assert_eq!(before.source_orientation, after.source_orientation);
    for (old, new) in before.bounds_metres.iter().zip(after.bounds_metres.iter()) {
        assert!((old[0] + 0.2 - new[0]).abs() < 1e-10, "{old:?} -> {new:?}");
        assert_eq!(old[1..], new[1..]);
    }
}

#[test]
fn repaired_parallel_axes_supply_no_optional_source_feature_proof() {
    let text = std::str::from_utf8(WALLS).unwrap().replace(
        "IFCAXIS2PLACEMENT3D(#1,#2,#3)",
        "IFCAXIS2PLACEMENT3D(#1,#2,#2)",
    );
    assert_ne!(text.as_bytes(), WALLS);
    let evidence = load(text.as_bytes()).feature_evidence(id("new"), id("xref"));
    assert!(
        evidence.objects.is_empty(),
        "a repaired frame cannot be a source feature certificate"
    );
}
#[test]
fn identity_mapped_rectangular_occurrence_retains_a_motion_certificate() {
    let original = std::str::from_utf8(WALLS).unwrap();
    let mapped = original.replace(
        "#25=IFCPRODUCTDEFINITIONSHAPE($,$,(#24));",
        "#25=IFCPRODUCTDEFINITIONSHAPE($,$,(#93));\n\
         #90=IFCREPRESENTATIONMAP(#4,#24);\n\
         #91=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#1,1.,$);\n\
         #92=IFCMAPPEDITEM(#90,#91);\n\
         #93=IFCSHAPEREPRESENTATION(#7,'Body','MappedRepresentation',(#92));",
    );
    let moved = mapped.replace("(6.,0.,0.)", "(6.25,0.,0.)");
    let a = load(mapped.as_bytes()).feature_evidence(id("previous"), id("xref"));
    let b = load(moved.as_bytes()).feature_evidence(id("current"), id("xref"));
    assert_eq!(a.objects.len(), 2);
    assert_eq!(b.objects.len(), 2);
    assert_eq!(
        a.objects[1].normalized_shape_digest,
        b.objects[1].normalized_shape_digest
    );
    assert_eq!(
        a.objects[1].source_orientation,
        b.objects[1].source_orientation
    );
    assert!(
        (b.objects[1].bounds_metres[0][0] - a.objects[1].bounds_metres[0][0] - 0.25).abs() < 1e-6
    );
    let offset = |source: &str| {
        source.replace(
            "#5=IFCLOCALPLACEMENT($,#4);",
            "#5=IFCLOCALPLACEMENT($,#89);
\
             #88=IFCCARTESIANPOINT((16384.,-8192.,0.));
\
             #89=IFCAXIS2PLACEMENT3D(#88,#2,#3);",
        )
    };
    let shifted_a = load(offset(&mapped).as_bytes()).feature_evidence(id("offset old"), id("xref"));
    let shifted_b = load(offset(&moved).as_bytes()).feature_evidence(id("offset new"), id("xref"));
    assert_eq!(shifted_a.objects.len(), 2);
    assert_eq!(shifted_b.objects.len(), 2);
    let left = &shifted_a.objects[1];
    let right = &shifted_b.objects[1];
    assert_eq!(left.normalized_shape_digest, right.normalized_shape_digest);
    assert!((left.bounds_metres[0][0] - a.objects[1].bounds_metres[0][0] - 16384.).abs() < 1e-6);
    assert!((right.bounds_metres[0][0] - left.bounds_metres[0][0] - 0.25).abs() < 1e-6);

    let rotated = mapped.replace(
        "IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#1,1.,$);",
        "IFCCARTESIANTRANSFORMATIONOPERATOR3D(#94,$,#1,1.,$);\n#94=IFCDIRECTION((0.,1.,0.));",
    );
    assert!(load(rotated.as_bytes())
        .feature_evidence(id("rotated"), id("xref"))
        .objects
        .is_empty());
}

#[test]
fn unchanged_outer_bounds_are_not_whole_shape_evidence() {
    let a = load(WALLS).feature_evidence(id("without opening"), id("xref"));
    let b = load(include_bytes!("fixtures/wall-with-opening.ifc"))
        .feature_evidence(id("with opening"), id("xref"));
    assert_eq!(a.objects[1].object, b.objects[1].object);
    assert_eq!(a.objects[1].bounds_metres, b.objects[1].bounds_metres);
    assert_ne!(
        a.objects[1].normalized_shape_digest,
        b.objects[1].normalized_shape_digest
    );
}

fn compound_rectangles(mapped: bool) -> String {
    let source = std::str::from_utf8(WALLS).unwrap();
    // A wide upper body fixes all XY extrema. The square lower body can
    // change its dimensions, location, or local frame without changing them.
    let assembly = source
        .replace(
            "#22=IFCRECTANGLEPROFILEDEF(.AREA.,$,#21,0.2,4.);",
            "#22=IFCRECTANGLEPROFILEDEF(.AREA.,$,#21,2.0,1.4);",
        )
        .replace(
            "#23=IFCEXTRUDEDAREASOLID(#22,#4,#2,3.);",
            "#23=IFCEXTRUDEDAREASOLID(#22,#86,#2,0.2);\n\
         #85=IFCCARTESIANPOINT((0.,0.,0.8));\n\
         #86=IFCAXIS2PLACEMENT3D(#85,#2,#3);\n\
         #87=IFCRECTANGLEPROFILEDEF(.AREA.,$,#21,0.2,0.2);\n\
         #88=IFCCARTESIANPOINT((0.5,0.25,0.));\n\
         #89=IFCAXIS2PLACEMENT3D(#88,#2,#3);\n\
         #90=IFCEXTRUDEDAREASOLID(#87,#89,#2,0.8);\n\
         #95=IFCDIRECTION((-1.,0.,0.));",
        )
        .replace("'Body','SweptSolid',(#23)", "'Body','SweptSolid',(#23,#90)");
    if mapped {
        assembly.replace(
            "#25=IFCPRODUCTDEFINITIONSHAPE($,$,(#24));",
            "#25=IFCPRODUCTDEFINITIONSHAPE($,$,(#94));\n\
             #91=IFCREPRESENTATIONMAP(#4,#24);\n\
             #92=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#1,1.,$);\n\
             #93=IFCMAPPEDITEM(#91,#92);\n\
             #94=IFCSHAPEREPRESENTATION(#7,'Body','MappedRepresentation',(#93));",
        )
    } else {
        assembly
    }
}

fn moving_assembly(source: &str) -> ObjectFeatureEvidence {
    load(source.as_bytes())
        .feature_evidence(id("result"), id("xref"))
        .objects
        .into_iter()
        .find(|f| f.bounds_metres[0][0] > 4.)
        .expect("complete rectangular assembly should supply optional motion evidence")
}

#[test]
fn compound_rectangles_certify_whole_translation_for_direct_and_mapped_bodies() {
    for mapped in [false, true] {
        let source = compound_rectangles(mapped);
        let before = moving_assembly(&source);
        let moved = source
            .replace("(6.,0.,0.)", "(6.25,0.,0.)")
            .replace("(#23,#90)", "(#90,#23)");
        let after = moving_assembly(&moved);
        assert_eq!(before.object, after.object);
        assert_eq!(before.class, GeometryFeatureClass::EvaluatedMesh);
        assert_eq!(before.source_orientation, after.source_orientation);
        assert_eq!(
            before.normalized_shape_digest,
            after.normalized_shape_digest
        );
        for side in 0..2 {
            assert!(
                (after.bounds_metres[side][0] - before.bounds_metres[side][0] - 0.25).abs() < 1e-6
            );
            assert_eq!(
                before.bounds_metres[side][1..],
                after.bounds_metres[side][1..]
            );
        }
    }
}

#[test]
fn ifc_revision_regression_auxiliary_box_keeps_body_evidence() {
    let evidence = |source: &str| {
        capture::load(source.as_bytes())
            .unwrap()
            .model
            .feature_evidence(id("result"), id("xref"))
    };
    let moving_body = |source: &str| {
        evidence(source)
            .objects
            .into_iter()
            .find(|f| f.bounds_metres[0][0] > 4.)
            .expect("one complete body plus a bounding representation")
    };
    for (mapped, body) in [(false, 24), (true, 94)] {
        let authored = compound_rectangles(mapped).replace(
            &format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{body}));"),
            &format!(
                "IFCPRODUCTDEFINITIONSHAPE($,$,(#98,#{body}));\n\
                      #97=IFCBOUNDINGBOX(#1,2.,1.4,1.);\n\
                      #98=IFCSHAPEREPRESENTATION(#7,'Box','BoundingBox',(#97));"
            ),
        );
        let before = moving_body(&authored);
        let after = moving_body(&authored.replace("(6.,0.,0.)", "(6.25,0.,0.)"));
        assert_eq!(
            before.normalized_shape_digest,
            after.normalized_shape_digest
        );
        assert_eq!(before.source_orientation, after.source_orientation);
        assert!((after.bounds_metres[0][0] - before.bounds_metres[0][0] - 0.25).abs() < 1e-6);

        let changed = moving_body(&authored.replace("(0.5,0.25,0.)", "(0.625,0.25,0.)"));
        assert_eq!(before.bounds_metres, changed.bounds_metres);
        assert_ne!(
            before.normalized_shape_digest,
            changed.normalized_shape_digest
        );
        let second_body = authored.replace(
            "IFCSHAPEREPRESENTATION(#7,'Box','BoundingBox',(#97));",
            "IFCSHAPEREPRESENTATION(#7,'Body','SweptSolid',(#23));",
        );
        assert!(evidence(&second_body).objects.is_empty());
    }
}

#[test]
fn compound_internal_shape_placement_and_rotation_refuse_a_coincident_anchor() {
    let source = compound_rectangles(true);
    let before = capture::capture(source.as_bytes(), "assembly-old", 1.2, 1.5).unwrap();
    let owner = "0000000000000000000007";
    let is_side = |line: &ComparisonLine| {
        line.contributors
            .iter()
            .all(|c| capture::object(&c.object.identity) == Some(owner))
            && line.ends_metres.iter().all(|p| (p[0] - 5.).abs() < 1e-6)
            && line.ends_metres.iter().any(|p| (p[1] - 0.7).abs() < 1e-6)
            && line.ends_metres.iter().any(|p| (p[1] + 0.7).abs() < 1e-6)
    };
    let (index, line) = before
        .view
        .lines
        .iter()
        .enumerate()
        .find(|(_, line)| is_side(line))
        .unwrap_or_else(|| panic!("missing baseline side: {:?}", before.warnings));
    let end = usize::from(line.ends_metres[0][1] > 0.);
    let query = PointQuery {
        previous_result_id: before.view.result_id.clone(),
        previous_line: ComparisonLineIndex(index),
        point_metres: line.ends_metres[end],
        snap: PointSnap::Endpoint(if end == 0 {
            LineEnd::Start
        } else {
            LineEnd::End
        }),
    };
    let feature = |sets: &FeatureEvidenceSet| {
        sets.objects
            .iter()
            .position(|o| capture::object(&o.object.identity) == Some(owner))
            .expect("compound fixture has a certificate")
    };
    let old = &before.features.objects[feature(&before.features)];
    for (needle, replacement) in [
        ("#21,0.2,0.2);", "#21,0.3,0.2);"),
        ("(0.5,0.25,0.)", "(0.625,0.25,0.)"),
        (
            "IFCAXIS2PLACEMENT3D(#88,#2,#3);",
            "IFCAXIS2PLACEMENT3D(#88,#2,#95);",
        ),
    ] {
        let changed = source.replace(needle, replacement);
        assert_ne!(changed, source, "{needle}");
        let after = capture::capture(changed.as_bytes(), "assembly-edited", 1.2, 1.5).unwrap();
        let new = &after.features.objects[feature(&after.features)];
        assert!(after.view.lines.iter().any(is_side), "{needle}");
        assert_eq!(old.bounds_metres, new.bounds_metres, "{needle}");
        assert_eq!(old.source_orientation, new.source_orientation, "{needle}");
        assert_ne!(
            old.normalized_shape_digest, new.normalized_shape_digest,
            "{needle}"
        );
        let mut comparison = AssociationComparison::new(
            &before.view,
            &after.view,
            Some(&before.features),
            Some(&after.features),
            &capture::policy(),
        )
        .unwrap();
        assert_eq!(
            comparison.resolve_point(&query).unwrap(),
            PointOutcome::Unresolved(PointRefusal::ChangedObject),
            "{needle}"
        );
    }
}
