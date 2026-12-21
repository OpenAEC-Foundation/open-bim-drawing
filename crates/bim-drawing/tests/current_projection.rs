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

#[test]
fn crossing_ramps_have_nearest_depth_and_correct_contributors_outside_fixed_bands() {
    let s = support::current_cases::crossing();
    let v = project_with_profile(s.request("crossing"), ProjectionProfile::Current)
        .unwrap()
        .view;
    let VisibilityEvaluation::TriangleGrid(ref grid) = v.visibility else {
        panic!("missing grid metadata")
    };
    let band = 3. * grid.sample_pixel_metres + grid.sample_pixel_metres / 1.5;
    for segment in &v.segments {
        for c in &segment.contributors {
            let object = v.attributions[c.0].origin.object.0;
            for i in 0..=20 {
                let t = i as f64 / 20.;
                let x = segment.ends_metres[0][0]
                    + t * (segment.ends_metres[1][0] - segment.ends_metres[0][0]);
                if (x - 0.5).abs() <= band {
                    continue;
                }
                let own = if object == 0 { 1. + x } else { 2. - x };
                assert!(
                    own - (1. + x).min(2. - x) <= grid.depth_bias_metres + 1e-9,
                    "rear contribution at {x}"
                );
            }
        }
    }
    assert_eq!(support::sources_at(&v, [0.1, 0.]), ["S:A"]);
    assert_eq!(support::sources_at(&v, [0.9, 0.]), ["S:B"]);
}
#[test]
fn broad_occluder_preserves_independent_visible_intervals() {
    let s = support::current_cases::broad_shadow();
    let v = project_with_profile(s.request("shadow"), ProjectionProfile::Current)
        .unwrap()
        .view;
    let total: f64 = v
        .segments
        .iter()
        .map(|e| {
            (e.ends_metres[1][0] - e.ends_metres[0][0])
                .hypot(e.ends_metres[1][1] - e.ends_metres[0][1])
        })
        .sum();
    assert!((total - 3.).abs() < 1e-4, "visible length {total}");
    assert!(support::sources_at(&v, [0.5, 0.]).is_empty());
    assert!(!support::sources_at(&v, [0.1, 0.]).is_empty());
}
#[test]
fn wall_slab_keeps_cut_and_projected_geometry_separate() {
    let s = support::current_cases::wall_slab();
    let v = project_with_profile(s.request("junction"), ProjectionProfile::Current)
        .unwrap()
        .view;
    assert_eq!(v.completion, Completion::Complete);
    assert!(v.segments.iter().any(|e| e.role == ProjectionRole::Cut));
    assert!(v
        .segments
        .iter()
        .any(|e| e.role == ProjectionRole::Projected));
    assert_eq!(support::sources_at(&v, [0.1, 0.]), ["S:A"]);
    assert_eq!(support::sources_at(&v, [-1., 2.]), ["S:slab"]);
}

#[cfg(feature = "worker")]
#[test]
fn same_build_report_preserves_contributors_and_rejects_truncation() {
    let scene = FixtureScene::quad();
    let report = project_with_profile(scene.request("worker"), ProjectionProfile::Current).unwrap();
    let bytes = serde_json::to_vec(&report).unwrap();
    let copy: ProjectionReport = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        copy.view.generation.result_id,
        report.view.generation.result_id
    );
    assert_eq!(copy.view.attributions, report.view.attributions);
    assert_eq!(copy.view.segments.len(), report.view.segments.len());
    for (a, b) in copy.view.segments.iter().zip(&report.view.segments) {
        assert_eq!(a.ends_metres, b.ends_metres);
        assert_eq!(a.contributors, b.contributors);
        assert_eq!(a.role, b.role);
    }
    assert!(serde_json::from_slice::<ProjectionReport>(&bytes[..bytes.len() - 1]).is_err());
}
