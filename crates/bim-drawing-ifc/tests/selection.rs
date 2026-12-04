use bim_drawing::output::PersistentId;
use bim_drawing_ifc::*;
fn load() -> PreparedIfc {
    let id = || PersistentId {
        scheme: "test".into(),
        value: "source".into(),
    };
    load_ifc(
        include_bytes!("fixtures/cross-storey.ifc"),
        &IfcLoadOptions {
            source: IfcSourceDescriptor {
                identity: id(),
                coordinate_system: id(),
            },
            profile: IfcPreparationProfile::OcsCompatibleV1,
        },
    )
    .unwrap()
    .model
}
fn request(cut: f64, depth: f64) -> PlanPreparation {
    PlanPreparation {
        cut_elevation_metres: cut,
        depth_metres: depth,
        boundary_margin_metres: 1e-4,
        selection: GeometrySelection::DepthRange,
    }
}
#[test]
fn cross_storey_object_is_selected() {
    let m = load();
    let plan = m.prepare_plan(&request(4.2, 1.)).unwrap();
    assert_eq!(plan.selection_report().selected_objects, 2);
}
#[test]
fn touching_near_and_far_planes_are_included() {
    let m = load();
    assert_eq!(
        m.prepare_plan(&request(0., 1.))
            .unwrap()
            .selection_report()
            .selected_objects,
        2
    );
    assert_eq!(
        m.prepare_plan(&request(7., 1.))
            .unwrap()
            .selection_report()
            .selected_objects,
        2
    );
}
#[test]
fn beyond_margin_is_excluded() {
    let m = load();
    let p = m.prepare_plan(&request(8., 1.)).unwrap();
    assert_eq!(p.selection_report().selected_objects, 0);
    assert_eq!(p.selection_report().selected_batches, 0);
    assert_eq!(p.selection_report().excluded_outside_depth.len(), 2);
}
#[test]
fn all_bypasses_spatial_selection() {
    let m = load();
    let mut r = request(8., 1.);
    r.selection = GeometrySelection::All;
    assert_eq!(
        m.prepare_plan(&r)
            .unwrap()
            .selection_report()
            .selected_objects,
        2
    );
}
#[test]
fn invalid_range_and_overflow_fail() {
    let m = load();
    for r in [
        request(1., 0.),
        request(f64::NAN, 1.),
        request(-f64::MAX, f64::MAX),
        request(1., -1.),
    ] {
        let e = m.prepare_plan(&r).err().expect("invalid request accepted");
        assert_eq!(e.code, "ifc.invalid_view");
    }
}
