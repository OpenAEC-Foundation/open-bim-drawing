mod support;
use bim_drawing::{input::*, output::*, project_with_profile};
use support::FixtureScene;
#[test]
fn current_route_stamps_actual_semantics_and_output_contract() {
    let s = FixtureScene::quad();
    let report = project_with_profile(s.request("current"), ProjectionProfile::Current).unwrap();
    assert_eq!(report.view.generation.generator.semantics.revision, "4");
    assert_eq!(report.view.generation.generator.output_contract_version, 2);
    assert!(matches!(
        report.view.visibility,
        VisibilityEvaluation::TriangleGrid(_)
    ));
    assert_eq!(report.view.segments.len(), 4);
    assert_eq!(report.view.completion, Completion::Complete);
}
#[test]
fn ambiguous_topology_is_partial_for_only_the_affected_object() {
    let mut s = FixtureScene::quad();
    s.meshes[0].1 = vec![0, 1, 2, 3, 2, 0];
    s.ids.push("B".into());
    s.add(
        vec![2., 0., -1., 3., 0., -1., 3., 1., -1., 2., 1., -1.],
        vec![0, 1, 2, 0, 2, 3],
        1,
    );
    s.batches[1].flags = Participation {
        cut: false,
        project: true,
        occlude: false,
    };
    let report = project_with_profile(s.request("partial"), ProjectionProfile::Current).unwrap();
    assert_eq!(report.view.completion, Completion::Partial);
    assert_eq!(report.view.coverage[0].projection, WorkStatus::Incomplete);
    assert_eq!(report.view.coverage[1].projection, WorkStatus::Complete);
}

#[test]
fn cylinder_hole_and_roof_match_independent_line_expectations() {
    use support::current_cases::*;
    for (name, s, expected) in [
        ("cylinder", cylinder(), 8.),
        ("ring", ring(), 24.),
        ("roof", roof(), 20.),
    ] {
        let report = project_with_profile(s.request(name), ProjectionProfile::Current).unwrap();
        assert_eq!(report.view.completion, Completion::Complete, "{name}");
        let length: f64 = report
            .view
            .segments
            .iter()
            .map(|e| {
                (e.ends_metres[1][0] - e.ends_metres[0][0])
                    .hypot(e.ends_metres[1][1] - e.ends_metres[0][1])
            })
            .sum();
        assert!(
            (length - expected).abs() < 0.0001,
            "{name}: {length} expected {expected}"
        );
        if name == "ring" {
            assert!(support::sources_at(&report.view, [0., 0.]).is_empty());
        }
        if name == "roof" {
            assert!(!support::sources_at(&report.view, [0., 0.]).is_empty());
        }
        if name == "cylinder" {
            for p in [[0., 0.], [2., 0.], [1., -1.], [1., 1.]] {
                assert!(!support::sources_at(&report.view, p).is_empty());
            }
        }
    }
}
#[test]
fn full_pipeline_rejects_rear_sources_at_outer_boundaries() {
    let s = support::current_cases::stacked();
    let report = project_with_profile(s.request("stacked"), ProjectionProfile::Current).unwrap();
    for segment in &report.view.segments {
        for c in &segment.contributors {
            assert_eq!(report.view.attributions[c.0].origin.object.0, 0);
        }
    }
    assert_eq!(report.view.segments.len(), 4);
}
#[test]
fn empty_current_still_records_contract_two() {
    let s = FixtureScene::empty();
    let report = project_with_profile(s.request("empty"), ProjectionProfile::Current).unwrap();
    assert_eq!(report.view.generation.generator.output_contract_version, 2);
    assert!(matches!(
        report.view.visibility,
        VisibilityEvaluation::NotNeeded
    ));
}
