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
