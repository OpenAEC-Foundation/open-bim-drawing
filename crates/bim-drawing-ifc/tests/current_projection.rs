#[allow(dead_code)]
mod support;
use bim_drawing::{input::*, output::*};
use bim_drawing_ifc::*;
#[test]
fn prepared_ifc_reuses_geometry_for_current_views_and_range_selection() {
    for bytes in [
        include_bytes!("fixtures/two-walls.ifc").as_slice(),
        include_bytes!("fixtures/wall-with-opening.ifc").as_slice(),
        include_bytes!("fixtures/placed-walls.ifc").as_slice(),
    ] {
        let model = support::load(bytes);
        let mut views = vec![];
        for selection in [GeometrySelection::All, GeometrySelection::DepthRange] {
            let plan = model
                .prepare_plan(&PlanPreparation {
                    cut_elevation_metres: 1.2,
                    depth_metres: 3.,
                    boundary_margin_metres: 1e-4,
                    selection,
                })
                .unwrap();
            let report = plan
                .project_with_profile(
                    ProjectionProfile::Current,
                    PersistentIdRef {
                        scheme: "test",
                        value: if selection == GeometrySelection::All {
                            "all"
                        } else {
                            "range"
                        },
                    },
                    None,
                    &support::options(),
                )
                .unwrap();
            assert_eq!(report.view.generation.generator.semantics.revision, "4");
            assert_eq!(report.view.generation.generator.output_contract_version, 2);
            assert_eq!(
                report.view.completion,
                Completion::Complete,
                "{:?}",
                report.diagnostics
            );
            assert!(!report.view.segments.is_empty());
            views.push(report);
        }
        // Compare geometry/contributors as intervals, independently of stroke order.
        support::equivalent(&views[0], &views[1]).unwrap();
    }
}

#[test]
fn door_opening_is_not_closed_by_a_cut_line() {
    let model = support::load(include_bytes!("fixtures/wall-with-opening.ifc"));
    let plan = model
        .prepare_plan(&PlanPreparation {
            cut_elevation_metres: 1.2,
            depth_metres: 3.,
            boundary_margin_metres: 1e-4,
            selection: GeometrySelection::All,
        })
        .unwrap();
    let view = plan
        .project_with_profile(
            ProjectionProfile::Current,
            PersistentIdRef {
                scheme: "test",
                value: "opening",
            },
            None,
            &support::options(),
        )
        .unwrap()
        .view;
    let covers = |point: [f64; 2]| {
        view.segments
            .iter()
            .filter(|s| s.role == ProjectionRole::Cut)
            .any(|s| {
                let [a, b] = s.ends_metres.map(|p| {
                    [
                        p[0] + view.generation.scene_frame.origin_metres[0],
                        p[1] + view.generation.scene_frame.origin_metres[1],
                    ]
                });
                let d = [b[0] - a[0], b[1] - a[1]];
                let len = d[0].hypot(d[1]);
                let u = ((point[0] - a[0]) * d[0] + (point[1] - a[1]) * d[1]) / (len * len);
                let distance = ((point[0] - a[0]) * d[1] - (point[1] - a[1]) * d[0]).abs() / len;
                (-1e-6..=1. + 1e-6).contains(&u) && distance < 1e-4
            })
    };
    assert!(!covers([5.9, 0.]));
    assert!(!covers([6.1, 0.]));
    assert!(covers([6., -0.5]));
    assert!(covers([6., 0.5]));
}
