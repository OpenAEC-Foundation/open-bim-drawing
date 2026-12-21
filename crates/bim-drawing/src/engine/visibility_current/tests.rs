use super::*;
use crate::{engine::RawSegment, input::Participation, test_support::FixtureScene};

fn surface(slope: f64) -> FixtureScene {
    let mut s = FixtureScene::empty();
    s.view.depth_metres = 5.;
    s.options.visibility.long_side_pixels = 16;
    s.options.visibility.absolute_bias_metres = 1e-8;
    s.options.visibility.pixel_bias = 0.;
    s.add(
        vec![
            0.,
            0.,
            -1.,
            1.,
            0.,
            -1. - slope,
            1.,
            1.,
            -1. - slope,
            0.,
            1.,
            -1.,
        ],
        vec![0, 1, 2, 0, 2, 3],
        0,
    );
    s.batches[0].flags = Participation {
        cut: false,
        project: false,
        occlude: true,
    };
    s
}
fn line(ends: [[f64; 3]; 2]) -> RawSegment {
    RawSegment {
        ends,
        contributors: vec![crate::output::AttributionIndex(7)],
    }
}
#[test]
fn outer_boundary_hides_rear() {
    let s = surface(0.);
    let out = visible(
        &s.request("outer"),
        vec![line([[1., 0., 3.], [1., 1., 3.]])],
    )
    .unwrap();
    assert!(
        out.stage.segments.is_empty(),
        "rear boundary leaks despite covering front surface"
    );
}
#[test]
fn sloped_surface_uses_query_depth() {
    let s = surface(2.);
    let out = visible(
        &s.request("slope"),
        vec![line([[0.56, 0.1, 2.12], [0.56, 0.9, 2.12]])],
    )
    .unwrap();
    let length: f64 = out
        .stage
        .segments
        .iter()
        .map(|e| crate::engine::length(e.ends))
        .sum();
    assert!(
        (length - 0.8).abs() < 1e-8,
        "supporting edge must stay visible: {length}"
    );
}
#[test]
fn same_object_front_hides_rear() {
    let s = surface(0.);
    assert!(visible(
        &s.request("self"),
        vec![line([[0.5, 0.1, 3.], [0.5, 0.9, 3.]])]
    )
    .unwrap()
    .stage
    .segments
    .is_empty());
}
#[test]
fn supporting_surface_keeps_edge() {
    let s = surface(0.);
    let out = visible(
        &s.request("support"),
        vec![line([[1., 0., 1.], [1., 1., 1.]])],
    )
    .unwrap();
    assert_eq!(out.stage.segments.len(), 1);
    assert_eq!(out.stage.segments[0].contributors[0].0, 7);
}

#[test]
fn broad_shadow_refines_both_transitions_without_losing_depth_or_contributors() {
    let mut s = surface(0.);
    s.options.visibility.long_side_pixels = 128;
    for p in s.meshes[0].0.as_chunks_mut::<3>().0 {
        p[0] = 0.25 + p[0] * 0.5;
    }
    let out = visible(
        &s.request("transition"),
        vec![line([[0., 0.5, 2.], [1., 0.5, 4.]])],
    )
    .unwrap();
    let VisibilityEvaluation::TriangleGrid(ref rec) = out.evaluation else {
        panic!("wrong algorithm record")
    };
    assert_eq!(out.stage.segments.len(), 2);
    assert!((out.stage.segments[0].ends[1][0] - 0.25).abs() <= rec.sample_pixel_metres / 256.);
    assert!((out.stage.segments[1].ends[0][0] - 0.75).abs() <= rec.sample_pixel_metres / 256.);
    for e in out.stage.segments {
        assert_eq!(e.contributors[0].0, 7);
        for p in e.ends {
            assert!((p[2] - (2. + 2. * p[0])).abs() < 1e-12);
        }
    }
}
#[test]
fn gap_is_not_dilated() {
    let s = surface(0.);
    let out = visible(
        &s.request("gap"),
        vec![line([[1.001, 0., 3.], [1.001, 1., 3.]])],
    )
    .unwrap();
    assert_eq!(out.stage.segments.len(), 1);
    assert!((length(out.stage.segments[0].ends) - 1.).abs() < 1e-12);
}
#[test]
fn tile_corner_and_outer_max_are_covered_under_translation_and_reversal() {
    for shift in [0., -13., 1e6] {
        for reversed in [false, true] {
            let mut s = surface(0.);
            s.options.visibility.long_side_pixels = 64;
            for p in s.meshes[0].0.as_chunks_mut::<3>().0 {
                p[0] += shift;
                p[1] += shift;
            }
            if reversed {
                for t in s.meshes[0].1.as_chunks_mut::<3>().0 {
                    t.swap(0, 2);
                }
            }
            for x in [0., 0.25, 0.5, 0.75, 1.] {
                let out = visible(
                    &s.request("boundary"),
                    vec![line([[shift + x, shift, 3.], [shift + x, shift + 1., 3.]])],
                )
                .unwrap();
                assert!(
                    out.stage.segments.is_empty(),
                    "shift {shift}, x {x}, reversal {reversed}"
                );
            }
        }
    }
}
#[test]
fn occluder_only_batches_and_f32_match_reordered_f64() {
    for f32 in [false, true] {
        for reverse in [false, true] {
            let mut s = surface(0.);
            if reverse {
                s.meshes[0].1 = vec![0, 2, 3, 0, 1, 2];
            }
            if f32 {
                s.f32_meshes = Some(
                    s.meshes
                        .iter()
                        .map(|(p, i)| (p.iter().map(|x| *x as f32).collect(), i.clone()))
                        .collect(),
                );
            }
            assert!(visible(
                &s.request("positions"),
                vec![line([[1., 0., 3.], [1., 1., 3.]])]
            )
            .unwrap()
            .stage
            .segments
            .is_empty());
        }
    }
}
#[test]
fn out_of_band_and_edge_on_faces_do_not_occlude() {
    for z in [1., -6.] {
        let mut s = surface(0.);
        for p in s.meshes[0].0.as_chunks_mut::<3>().0 {
            p[2] = z;
        }
        assert_eq!(
            visible(
                &s.request("outside"),
                vec![line([[0.5, 0., 3.], [0.5, 1., 3.]])]
            )
            .unwrap()
            .stage
            .segments
            .len(),
            1
        );
    }
    let mut s = surface(0.);
    s.meshes[0] = (vec![0., 0., -1., 1., 0., -1., 0., 0., -2.], vec![0, 1, 2]);
    s.batches[0].range = 0..1;
    assert_eq!(
        visible(
            &s.request("edge-on"),
            vec![line([[0., 0., 3.], [1., 0., 3.]])]
        )
        .unwrap()
        .stage
        .segments
        .len(),
        1
    );
}
#[test]
fn depth_band_clips_surfaces_without_inventing_caps() {
    let mut s = surface(4.);
    s.view.depth_metres = 2.;
    let out = visible(
        &s.request("slab"),
        vec![line([[0.5, 0.1, 1.9], [0.5, 0.9, 1.9]])],
    )
    .unwrap();
    assert_eq!(out.stage.segments.len(), 1);
}
#[test]
fn each_private_budget_returns_failure_not_empty_success() {
    let s = surface(0.);
    for budget in 0..6 {
        let mut limits = VisibilityLimits::default();
        match budget {
            0 => limits.cells = 0,
            1 => limits.line_steps = 0,
            2 => limits.triangles = 0,
            3 => limits.references = 0,
            4 => limits.queries = 0,
            _ => limits.tests = 0,
        }
        let result = visible_with_limits(
            &s.request("budget"),
            vec![line([[0., 0.5, 3.], [1., 0.5, 3.]])],
            limits,
        );
        let Err(failure) = result else {
            panic!("budget {budget} returned a replacement")
        };
        assert_eq!(failure.result_id.value, "budget");
        assert_eq!(failure.diagnostics[0].code, "projection.resource_limit");
    }
}
#[test]
fn certified_skinny_foreground_triangle_can_occlude() {
    let mut s = surface(0.);
    s.meshes[0] = (
        vec![0., 0., -1., 1., 0., -1., 1., 1e-16, -1.],
        vec![0, 1, 2],
    );
    s.batches[0].range = 0..1;
    let result = visible(&s.request("thin"), vec![line([[0., 0., 2.], [1., 0., 2.]])]).unwrap();
    assert!(result.stage.segments.is_empty());
}
#[test]
fn subpixel_shadow_is_a_documented_sampling_limit() {
    let mut s = surface(0.);
    for p in s.meshes[0].0.as_chunks_mut::<3>().0 {
        p[0] = 0.51 + p[0] * 0.0001;
    }
    let out = visible(
        &s.request("subpixel"),
        vec![line([[0., 0.5, 3.], [1., 0.5, 3.]])],
    )
    .unwrap();
    assert_eq!(
        out.stage.segments.len(),
        1,
        "no general subpixel guarantee is claimed"
    );
}
#[test]
fn empty_candidates_need_no_index() {
    let s = surface(0.);
    let out = visible(&s.request("empty"), vec![]).unwrap();
    assert!(matches!(out.evaluation, VisibilityEvaluation::NotNeeded));
}

#[test]
fn review_fragment_contributors_have_a_request_wide_budget() {
    let s = FixtureScene::empty();
    let mut candidate = line([[0., 0., 1.], [1., 0., 1.]]);
    candidate.contributors.push(AttributionIndex(8));
    let limits = VisibilityLimits {
        references: 1,
        ..VisibilityLimits::default()
    };
    let Err(failure) = visible_with_limits(&s.request("contributors"), vec![candidate], limits)
    else {
        panic!("unbounded contributor allocation")
    };
    assert_eq!(failure.diagnostics[0].code, "projection.resource_limit");
}

#[test]
fn overflowing_extent_returns_resource_failure() {
    let s = surface(0.);
    let Err(failure) = visible(
        &s.request("overflow"),
        vec![line([[-f64::MAX, 0., 1.], [f64::MAX, 0., 1.]])],
    ) else {
        panic!("overflow returned a replacement")
    };
    assert_eq!(failure.diagnostics[0].code, "projection.resource_limit");
}

#[test]
fn dense_tile_skips_triangles_outside_the_query_within_budget() {
    let mut scene = surface(0.);
    for p in scene.meshes[0].0.as_chunks_mut::<3>().0 {
        p[0] = 0.25 + 0.5 * p[0];
    }
    for i in 0..192 {
        let x = 0.02 + 0.025 * (i % 16) as f64;
        let y = 0.02 + 0.012 * (i / 16) as f64;
        scene.add(
            vec![x, y, -0.5, x + 0.01, y, -0.5, x, y + 0.006, -0.5],
            vec![0, 1, 2],
            0,
        );
        scene.batches.last_mut().unwrap().flags = Participation {
            cut: false,
            project: false,
            occlude: true,
        };
    }
    let output = visible_with_limits(
        &scene.request("dense tile"),
        vec![line([[0., 0.5, 2.], [1., 0.5, 2.]])],
        VisibilityLimits {
            tests: 512,
            ..VisibilityLimits::default()
        },
    )
    .expect("triangles elsewhere in the tile must not exhaust the visibility budget");
    let VisibilityEvaluation::TriangleGrid(record) = output.evaluation else {
        panic!("wrong algorithm record")
    };
    assert_eq!(output.stage.segments.len(), 2);
    assert!(
        (output.stage.segments[0].ends[1][0] - 0.25).abs() <= record.sample_pixel_metres / 256.
    );
    assert!(
        (output.stage.segments[1].ends[0][0] - 0.75).abs() <= record.sample_pixel_metres / 256.
    );
}

#[test]
fn dense_tile_can_ignore_deeper_faces_and_stop_at_a_proven_occluder() {
    let mut scene = surface(0.);
    for _ in 0..192 {
        scene.add(
            vec![0., 0., -3., 1., 0., -3., 1., 1., -3., 0., 1., -3.],
            vec![0, 1, 2, 0, 2, 3],
            0,
        );
        scene.batches.last_mut().unwrap().flags = Participation {
            cut: false,
            project: false,
            occlude: true,
        };
    }
    let output = visible_with_limits(
        &scene.request("dense stacked faces"),
        vec![
            line([[0., 0.25, 1.], [1., 0.25, 1.]]),
            line([[0., 0.5, 2.], [1., 0.5, 2.]]),
        ],
        VisibilityLimits {
            tests: 512,
            ..VisibilityLimits::default()
        },
    )
    .expect("deeper faces must not exhaust the visibility budget");
    assert_eq!(output.stage.segments.len(), 1);
    assert_eq!(
        output.stage.segments[0].ends,
        [[0., 0.25, 1.], [1., 0.25, 1.]]
    );
}

#[test]
fn edge_on_faces_keep_bounds_without_consuming_index_slots() {
    let mut scene = surface(0.);
    scene.add(
        vec![2., 0., -1., 2., 1., -1., 2., 0., -2.],
        vec![0, 1, 2],
        0,
    );
    scene.batches.last_mut().unwrap().flags.occlude = true;
    let out = visible_with_limits(
        &scene.request("zero area"),
        vec![line([[0., 0.25, 2.], [1., 0.25, 2.]])],
        VisibilityLimits {
            triangles: 2,
            ..VisibilityLimits::default()
        },
    )
    .unwrap();
    let VisibilityEvaluation::TriangleGrid(rec) = out.evaluation else {
        panic!()
    };
    assert_eq!(rec.clipped_triangles, 3);
    assert_eq!(rec.sample_pixel_metres, 2. / 16.);
    assert!(out.stage.segments.is_empty());
}

#[test]
fn remembered_occluder_must_cover_the_new_point_and_be_in_front() {
    let scene = surface(0.);
    let r = scene.request("local depth");
    let edges = [line([[0., 0., 2.], [1., 1., 2.]])];
    let index = TriangleGrid::build(&r, &edges, VisibilityLimits::default()).unwrap();
    let mut grid = index.cursor();
    assert!(grid.is_hidden(&r, [0.8, 0.2, 2.]).unwrap());
    assert!(grid.is_hidden(&r, [0.8, 0.3, 2.]).unwrap());
    assert!(!grid.is_hidden(&r, [0.8, 0.3, 0.5]).unwrap());
    assert!(grid.is_hidden(&r, [0.8, 0.3, 2.]).unwrap());
    assert!(grid.is_hidden(&r, [0.2, 0.8, 2.]).unwrap());
    assert!(!grid.is_hidden(&r, [1.1, 0.8, 2.]).unwrap());
}

#[test]
fn adjacent_queries_recheck_depth_and_do_not_charge_a_miss_twice() {
    let scene = surface(2.);
    let r = scene.request("sloping plane");
    let index = TriangleGrid::build(
        &r,
        &[],
        VisibilityLimits {
            tests: 5,
            ..VisibilityLimits::default()
        },
    )
    .unwrap();
    let mut grid = index.cursor();
    // Two checks to find the second triangle, then one to prove it again.
    assert!(grid.is_hidden(&r, [0.2, 0.8, 2.]).unwrap());
    assert!(grid.is_hidden(&r, [0.3, 0.8, 2.]).unwrap());
    // Still inside that triangle, now in front of it. Two checks left.
    assert!(!grid.is_hidden(&r, [0.6, 0.8, 2.]).unwrap());
    assert_eq!(grid.record().triangle_tests, 5);
    assert_eq!(
        grid.is_hidden(&r, [0.3, 0.8, 2.]).unwrap_err().diagnostics[0].code,
        "projection.resource_limit"
    );
}

#[test]
fn crossing_the_diagonal_finds_the_other_occluder_within_budget() {
    let scene = surface(0.);
    let r = scene.request("shared edge");
    let index = TriangleGrid::build(
        &r,
        &[],
        VisibilityLimits {
            tests: 3,
            ..VisibilityLimits::default()
        },
    )
    .unwrap();
    let mut grid = index.cursor();
    assert!(grid.is_hidden(&r, [0.8, 0.2, 2.]).unwrap());
    assert!(grid.is_hidden(&r, [0.2, 0.8, 2.]).unwrap());
    assert_eq!(grid.record().triangle_tests, 3);
}

#[test]
fn remembered_triangle_is_rechecked_across_tiles() {
    let mut scene = surface(0.);
    scene.options.visibility.long_side_pixels = 256;
    let r = scene.request("separate tiles");
    let index = TriangleGrid::build(
        &r,
        &[],
        VisibilityLimits {
            tests: 3,
            ..VisibilityLimits::default()
        },
    )
    .unwrap();
    let mut grid = index.cursor();
    // The second triangle spans both tiles. Two checks, then one.
    assert!(grid.is_hidden(&r, [0.1, 0.9, 2.]).unwrap());
    assert!(grid.is_hidden(&r, [0.6, 0.9, 2.]).unwrap());
    assert_eq!(grid.record().triangle_tests, 3);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn ordered_parallel_trace_preserves_occluder_history_across_windows() {
    let s = surface(0.25);
    let r = s.request("ordered");
    // A long hidden run crosses both chunk and window boundaries. Other
    // chunks converge partway through and include refined visible fragments.
    let edges: Vec<_> = (0..parallel::WINDOW + 1209)
        .map(|i| {
            if (700..8100).contains(&i) && i % 5 == 1 {
                line([[-0.1, 0.65, 3.], [1.1, 0.65, 3.]])
            } else if i % 19 == 0 {
                line([[0.7, 0.1, 3.], [0.8, 0.1, 3.]])
            } else {
                line([[0.1, 0.7, 3.], [0.2, 0.7, 3.]])
            }
        })
        .collect();
    let index = TriangleGrid::build(&r, &edges, VisibilityLimits::default()).unwrap();
    let mut serial = index.cursor();
    let mut expected = Fragments::default();
    trace(&r, &edges, &mut serial, &mut expected).unwrap();
    let mut parallel = index.cursor();
    let mut got = Fragments::default();
    parallel::project(&r, &edges, &index, &mut parallel, &mut got).unwrap();
    assert_eq!(
        format!("{:?}", serial.record),
        format!("{:?}", parallel.record)
    );
    assert_eq!(serial.last_occluder, parallel.last_occluder);
    assert_eq!(serial.work_checks, parallel.work_checks);
    assert_eq!(expected.references, got.references);
    assert_eq!(expected.segments.len(), got.segments.len());
    for (a, b) in expected.segments.iter().zip(got.segments) {
        assert_eq!(a.ends, b.ends);
        assert_eq!(a.contributors, b.contributors);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn exhausted_worker_share_retries_in_order_and_enforces_request_limit() {
    let s = surface(0.);
    let r = s.request("shares");
    let run = |queries| {
        let edges = (0..768)
            .map(|_| line([[0., 0.3, 0.5], [1., 0.3, 0.5]]))
            .collect();
        visible_with_limits(
            &r,
            edges,
            VisibilityLimits {
                queries,
                ..VisibilityLimits::default()
            },
        )
    };
    // Exactly 25 queries per line. A worker runs out of budget after
    // 24 complete steps. Retrying them would exceed the request ceiling.
    let ok = run(25 * 768).unwrap();
    assert_eq!(ok.stage.segments.len(), 768);
    let VisibilityEvaluation::TriangleGrid(rec) = ok.evaluation else {
        panic!()
    };
    assert_eq!(rec.point_queries, 25 * 768);
    let Err(f) = run(18_000) else {
        panic!("budget bypassed")
    };
    assert_eq!(f.diagnostics[0].code, "projection.resource_limit");
}

#[test]
fn full_height_native_budget_is_bounded_and_does_not_change_plan_limits() {
    let scene = surface(0.);
    let plan = VisibilityLimits::for_frame(&scene.view.frame);
    assert_eq!(plan.triangles, 1_048_576);
    let frame = crate::input::ViewFrame::vertical([0.; 3], [3., 4.]).unwrap();
    let upright = VisibilityLimits::for_frame(&frame);
    let expected = if cfg!(target_pointer_width = "64") {
        2_097_152
    } else {
        plan.triangles
    };
    assert_eq!(upright.triangles, expected);
    assert_eq!(upright.cells, plan.cells);
    assert_eq!(upright.references, plan.references);
    assert_eq!(upright.queries, plan.queries);
    assert_eq!(upright.tests, plan.tests);
    assert_eq!(upright.line_steps, plan.line_steps);
}
