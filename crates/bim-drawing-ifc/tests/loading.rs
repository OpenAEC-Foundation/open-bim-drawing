use bim_drawing::output::PersistentId;
use bim_drawing_ifc::*;
use sha2::{Digest, Sha256};
fn options() -> IfcLoadOptions {
    let id = |value: &str| PersistentId {
        scheme: "fixture".into(),
        value: value.into(),
    };
    IfcLoadOptions {
        source: IfcSourceDescriptor {
            identity: id("source"),
            coordinate_system: id("frame"),
        },
        profile: IfcPreparationProfile::OcsCompatibleV1,
    }
}
const WALLS: &[u8] = include_bytes!("fixtures/two-walls.ifc");
#[test]
fn metres_and_millimetres_preserve_world_geometry() {
    let a = load_ifc(WALLS, &options()).unwrap().model;
    let b = load_ifc(include_bytes!("fixtures/millimetre-walls.ifc"), &options())
        .unwrap()
        .model;
    for (x, y) in a.objects().iter().zip(b.objects()) {
        assert_eq!(x.step_id, y.step_id);
        for k in 0..3 {
            let x = x.bounds_local_metres.as_ref().unwrap();
            let y = y.bounds_local_metres.as_ref().unwrap();
            assert!(
                (x.min_metres[k] + a.frame_origin_metres()[k]
                    - y.min_metres[k]
                    - b.frame_origin_metres()[k])
                    .abs()
                    < 1e-4
            );
            assert!(
                (x.max_metres[k] + a.frame_origin_metres()[k]
                    - y.max_metres[k]
                    - b.frame_origin_metres()[k])
                    .abs()
                    < 1e-4
            );
        }
    }
}
#[test]
fn large_placement_and_cross_storey_geometry_survive() {
    let p = load_ifc(include_bytes!("fixtures/placed-walls.ifc"), &options())
        .unwrap()
        .model;
    let b = p.objects()[1].bounds_local_metres.as_ref().unwrap();
    assert!((b.min_metres[0] + p.frame_origin_metres()[0] - 1_000_005.9).abs() < 0.1);
    let c = load_ifc(include_bytes!("fixtures/cross-storey.ifc"), &options())
        .unwrap()
        .model;
    assert_eq!(c.storeys().len(), 2);
    assert_eq!(c.storeys()[1].elevation_metres, 3.);
    assert_eq!(c.objects()[0].ifc_type, "IFCCOLUMN");
    assert!(
        (c.objects()[0]
            .bounds_local_metres
            .as_ref()
            .unwrap()
            .max_metres[2]
            + c.frame_origin_metres()[2]
            - 6.)
            .abs()
            < 1e-4
    );
}
#[test]
fn missing_globalid_remains_snapshot_local() {
    let s = String::from_utf8(WALLS.to_vec())
        .unwrap()
        .replace("'0000000000000000000006'", "$");
    let p = load_ifc(s.as_bytes(), &options()).unwrap().model;
    assert_eq!(p.objects()[0].global_id, None);
    assert_eq!(p.objects()[0].step_id, 40);
}
#[test]
fn duplicate_globalid_is_error() {
    let s = String::from_utf8(WALLS.to_vec())
        .unwrap()
        .replace("'0000000000000000000007'", "'0000000000000000000006'");
    assert_eq!(
        load_ifc(s.as_bytes(), &options()).unwrap_err().code,
        "ifc.invalid_source"
    );
    let report = load_ifc_with_policy(
        s.as_bytes(),
        &options(),
        IfcLoadPolicy {
            object_identity: IfcIdentityPolicy::AllowSnapshotLocal,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(report.model.objects().len(), 2);
    assert_eq!(
        report.model.objects()[0].global_id,
        report.model.objects()[1].global_id
    );
    assert!(report
        .diagnostics
        .iter()
        .any(|d| d.code == "ifc.ambiguous_identity"));
}
#[test]
fn invalid_step_is_error() {
    assert_eq!(
        load_ifc(b"not IFC", &options()).unwrap_err().code,
        "ifc.invalid_step"
    );
}
#[test]
fn stray_data_records_and_duplicate_step_ids_are_errors() {
    let text = String::from_utf8(WALLS.to_vec()).unwrap();
    let end = text.rfind("ENDSEC;").unwrap();
    for junk in ["GARBAGE;", "#1=IFCCARTESIANPOINT((0.,0.,0.));"] {
        let bad = format!("{}\n{junk}\n{}", &text[..end], &text[end..]);
        assert_eq!(
            load_ifc(bad.as_bytes(), &options()).unwrap_err().code,
            "ifc.invalid_step"
        );
    }
}
#[test]
fn header_only_and_truncated_data_are_errors() {
    for data in [b"ISO-10303-21;".as_slice(), &WALLS[..WALLS.len() / 2]] {
        assert_eq!(
            load_ifc(data, &options()).unwrap_err().code,
            "ifc.invalid_step"
        );
    }
}
#[test]
fn malformed_record_is_error() {
    let broken = String::from_utf8(WALLS.to_vec()).unwrap().replace(
        "#1=IFCCARTESIANPOINT((0.,0.,0.));",
        "#1=IFCCARTESIANPOINT((0.,0.,0.);",
    );
    assert_ne!(broken.as_bytes(), WALLS);
    assert_eq!(
        load_ifc(broken.as_bytes(), &options()).unwrap_err().code,
        "ifc.invalid_step"
    );
}
#[test]
fn raw_bytes_determine_revision() {
    let base = load_ifc(WALLS, &options()).unwrap();
    let mut bom = vec![0xef, 0xbb, 0xbf];
    bom.extend_from_slice(WALLS);
    let other = load_ifc(&bom, &options()).unwrap();
    assert_eq!(
        base.model.source_revision(),
        Sha256::digest(WALLS)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    assert_eq!(
        other.model.source_revision(),
        Sha256::digest(&bom)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    assert_ne!(base.model.source_revision(), other.model.source_revision());
    assert_eq!(base.model.objects().len(), other.model.objects().len());
}
#[test]
fn placed_model_preserves_anchor_and_storeys() {
    let r = load_ifc(WALLS, &options()).unwrap();
    assert_eq!(r.model.storeys().len(), 1);
    assert_eq!(r.model.storeys()[0].elevation_metres, 0.);
    assert_eq!(r.model.project_global_id(), Some("0000000000000000000001"));
    assert_eq!(
        r.model
            .objects()
            .iter()
            .map(|o| o.step_id)
            .collect::<Vec<_>>(),
        [40, 41]
    );
    let anchor = r.model.frame_origin_metres();
    let bounds = r.model.objects()[1].bounds_local_metres.as_ref().unwrap();
    assert!((bounds.min_metres[0] + anchor[0] - 5.9).abs() < 1e-5);
    assert!((bounds.max_metres[2] + anchor[2] - 3.).abs() < 1e-5);
}
#[test]
fn empty_model_is_valid() {
    let text = String::from_utf8(WALLS.to_vec()).unwrap();
    let data = text
        .lines()
        .filter(|l| !l.starts_with("#40=") && !l.starts_with("#41=") && !l.starts_with("#42="))
        .collect::<Vec<_>>()
        .join("\n");
    let model = load_ifc(data.as_bytes(), &options()).unwrap().model;
    assert!(model.objects().is_empty());
    assert_eq!(model.storeys().len(), 1);
}

#[test]
fn step_section_trivia_and_declared_schema_are_respected() {
    let text = std::str::from_utf8(WALLS).unwrap();
    for (from, to) in [
        ("HEADER;", "HEADER /* header */ ;"),
        ("DATA;", "DATA /* data */ ;"),
        ("ENDSEC;", "ENDSEC ;"),
        ("ISO-10303-21;", "ISO-10303-21 ;"),
    ] {
        assert!(
            load_ifc(text.replace(from, to).as_bytes(), &options()).is_ok(),
            "{to}"
        );
    }
    for bad in [
        text.replace("'IFC4'", "'OTHER' /* 'IFC4' */"),
        text.replace("END-ISO-10303-21;", "GARBAGE; END-ISO-10303-21;"),
    ] {
        assert_eq!(
            load_ifc(bad.as_bytes(), &options()).unwrap_err().code,
            "ifc.invalid_step"
        );
    }
}

#[test]
fn csg_policy_is_in_preparation_revision_without_changing_source() {
    let strict = load_ifc(WALLS, &options()).unwrap().model;
    let warn = load_ifc_with_csg_policy(WALLS, &options(), IfcCsgFailurePolicy::Warn)
        .unwrap()
        .model;
    assert_eq!(strict.source_revision(), warn.source_revision());
    let request = PlanPreparation {
        cut_elevation_metres: 1.2,
        depth_metres: 1.5,
        boundary_margin_metres: 1e-4,
        selection: GeometrySelection::DepthRange,
    };
    let projection_options = bim_drawing::input::ProjectionOptions {
        identity_policy: bim_drawing::input::IdentityPolicy::RequirePersistentObjects,
        tolerances: bim_drawing::input::GeometryTolerances {
            edge_snap_metres: 1e-4,
            min_segment_metres: 1e-4,
            crease_angle_radians: 20f64.to_radians(),
        },
        visibility: bim_drawing::input::DepthRasterOptions {
            long_side_pixels: 2048,
            min_pixel_metres: 1e-4,
            absolute_bias_metres: 0.02,
            pixel_bias: 4.,
        },
    };
    let a = strict
        .prepare_plan(&request)
        .unwrap()
        .project(
            bim_drawing::input::PersistentIdRef {
                scheme: "test",
                value: "strict-policy",
            },
            None,
            &projection_options,
        )
        .unwrap();
    let b = warn
        .prepare_plan(&request)
        .unwrap()
        .project(
            bim_drawing::input::PersistentIdRef {
                scheme: "test",
                value: "warning-policy",
            },
            None,
            &projection_options,
        )
        .unwrap();
    assert_ne!(
        a.view.generation.preparation.revision,
        b.view.generation.preparation.revision
    );
    assert_eq!(a.view.segments.len(), b.view.segments.len());
    assert_eq!(
        load_ifc_with_csg_policy(b"broken", &options(), IfcCsgFailurePolicy::Warn)
            .unwrap_err()
            .code,
        "ifc.invalid_step"
    );
}
#[test]
#[ignore = "requires explicitly supplied local SampleHouse file; never copied into repository"]
fn sample_house_warning_load_can_project() {
    let bytes = std::fs::read(
        std::env::var("BIM_DRAWING_SAMPLE_HOUSE_PATH").expect("explicit fixture path"),
    )
    .unwrap();
    assert_eq!(
        load_ifc(&bytes, &options()).unwrap_err().code,
        "ifc.geometry_failed"
    );
    let report = load_ifc_with_csg_policy(&bytes, &options(), IfcCsgFailurePolicy::Warn).unwrap();
    assert!(report
        .diagnostics
        .iter()
        .any(|d| d.code == "ifc.csg_fallback"));
    assert!(report
        .diagnostics
        .iter()
        .any(|d| d.object_step_id == Some(2327)));
    assert!(report.model.objects().iter().any(|o| o.step_id == 2327));
    let plan = report
        .model
        .prepare_plan(&PlanPreparation {
            cut_elevation_metres: report.model.storeys()[0].elevation_metres + 1.2,
            depth_metres: 1.5,
            boundary_margin_metres: 1e-4,
            selection: GeometrySelection::DepthRange,
        })
        .unwrap();
    let options = bim_drawing::input::ProjectionOptions {
        identity_policy: bim_drawing::input::IdentityPolicy::AllowSnapshotLocalObjects,
        tolerances: bim_drawing::input::GeometryTolerances {
            edge_snap_metres: 1e-4,
            min_segment_metres: 1e-4,
            crease_angle_radians: 20f64.to_radians(),
        },
        visibility: bim_drawing::input::DepthRasterOptions {
            long_side_pixels: 2048,
            min_pixel_metres: 1e-4,
            absolute_bias_metres: 0.02,
            pixel_bias: 4.,
        },
    };
    let output = plan
        .project(
            bim_drawing::input::PersistentIdRef {
                scheme: "test",
                value: "sample-house-warnings",
            },
            None,
            &options,
        )
        .unwrap();
    assert!(!output.view.segments.is_empty());
}
