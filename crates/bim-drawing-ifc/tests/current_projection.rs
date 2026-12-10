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
