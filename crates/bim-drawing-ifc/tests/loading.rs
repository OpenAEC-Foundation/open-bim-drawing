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
