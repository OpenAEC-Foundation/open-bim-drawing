mod support;
use bim_drawing_ifc::GeometrySelection::{All, DepthRange};
use support::*;
#[test]
fn filtered_matches_full_for_real_ifc_views() {
    for bytes in [
        include_bytes!("fixtures/two-walls.ifc").as_slice(),
        include_bytes!("fixtures/wall-moved.ifc"),
        include_bytes!("fixtures/wall-with-opening.ifc"),
    ] {
        let m = load(bytes);
        for cut in [0.8, 1.2, 2.4] {
            let (a, _) = run(&m, cut, 3., All);
            let (b, _) = run(&m, cut, 3., DepthRange);
            equivalent(&a, &b).unwrap();
        }
    }
}
#[test]
fn different_anchors_and_units_keep_selection() {
    for bytes in [
        include_bytes!("fixtures/millimetre-walls.ifc").as_slice(),
        include_bytes!("fixtures/placed-walls.ifc"),
        include_bytes!("fixtures/cross-storey.ifc"),
    ] {
        let m = load(bytes);
        for cut in [1.2, 4.2, 102.4] {
            let (a, _) = run(&m, cut, 3., All);
            let (b, _) = run(&m, cut, 3., DepthRange);
            equivalent(&a, &b).unwrap();
        }
    }
}
#[test]
fn filter_really_excludes_geometry_and_empty_output_agrees() {
    let m = load(include_bytes!("fixtures/placed-walls.ifc"));
    let (a, full) = run(&m, 1.2, 3., All);
    let (b, selected) = run(&m, 1.2, 3., DepthRange);
    assert!(selected > 0 && selected < full);
    equivalent(&a, &b).unwrap();
    let (a, full) = run(&m, 50., 1., All);
    let (b, selected) = run(&m, 50., 1., DepthRange);
    assert!(full > 0);
    assert_eq!(selected, 0);
    equivalent(&a, &b).unwrap();
    assert!(b.view.segments.is_empty());
}
#[test]
fn comparator_rejects_changed_geometry_source_and_role() {
    let m = load(include_bytes!("fixtures/two-walls.ifc"));
    let (a, _) = run(&m, 1.2, 3., All);
    assert!(!a.view.segments.is_empty());
    let mut b = a.clone();
    b.view.segments[0].ends_metres[0][0] += 0.5;
    assert!(equivalent(&a, &b).is_err());
    let mut b = a.clone();
    b.view.sources[0].identity.value.push_str("-other");
    assert!(equivalent(&a, &b).is_err());
    let mut b = a.clone();
    b.view.segments[0].role = bim_drawing::output::ProjectionRole::Projected;
    assert!(equivalent(&a, &b).is_err());
}
