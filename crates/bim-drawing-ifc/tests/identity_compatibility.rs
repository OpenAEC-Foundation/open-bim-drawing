#[allow(dead_code)]
mod support;
use bim_drawing::output::*;
use bim_drawing_ifc::*;
fn options() -> IfcLoadOptions {
    let id = || PersistentId {
        scheme: "test".into(),
        value: "source".into(),
    };
    IfcLoadOptions {
        source: IfcSourceDescriptor {
            identity: id(),
            coordinate_system: id(),
        },
        profile: IfcPreparationProfile::OcsCompatibleV1,
    }
}
fn duplicate_with_one_representation() -> String {
    std::str::from_utf8(include_bytes!("fixtures/two-walls.ifc"))
        .unwrap()
        .replace("'0000000000000000000007'", "'0000000000000000000006'")
        .replace("#33,#25", "#33,$")
}
#[test]
fn strict_identity_checks_products_without_representation() {
    let text = duplicate_with_one_representation();
    assert!(text.contains("#33,$"));
    assert_eq!(
        load_ifc(text.as_bytes(), &options()).unwrap_err().code,
        "ifc.invalid_source"
    );
}
#[test]
fn no_persistent_identity_can_transfer_between_geometry_free_duplicates() {
    let a = duplicate_with_one_representation();
    let b = a.replace("#30,#25", "#30,$").replace("#33,$", "#33,#25");
    for (text, step) in [(&a, 40), (&b, 41)] {
        let report = load_ifc_with_policy(
            text.as_bytes(),
            &options(),
            IfcLoadPolicy {
                object_identity: IfcIdentityPolicy::AllowSnapshotLocal,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(report.model.objects().len(), 1);
        assert_eq!(report.model.objects()[0].step_id, step);
        let (projection, _) = support::run(&report.model, 1.2, 1.5, GeometrySelection::All);
        assert!(
            matches!(
                projection.view.objects[0].identity,
                Identity::SnapshotLocal(_)
            ),
            "a non-drawable duplicate still invalidates persistent identity for #{step}"
        );
        assert!(report
            .diagnostics
            .iter()
            .any(|d| d.code == "ifc.ambiguous_identity"));
    }
}
