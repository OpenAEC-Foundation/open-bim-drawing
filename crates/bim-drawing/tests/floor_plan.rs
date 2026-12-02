mod support;
#[test]
fn nearby_bin_collision_does_not_invent_contributors() {
    let mut s = FixtureScene::empty();
    s.ids.push("B".into());
    s.add(
        vec![1e7, 0., -1., 1e7, 0., 1., 1e7 + 20., 0., 1.],
        vec![0, 1, 2],
        0,
    );
    s.add(
        vec![
            1e7,
            0.0004,
            -1.,
            1e7,
            0.0004,
            1.,
            1e7 + 20.,
            0.0004000008,
            1.,
        ],
        vec![0, 1, 2],
        1,
    );
    let v = project(s.request("bin-collision")).unwrap().view;
    assert_eq!(v.segments.len(), 2);
    assert!(v.segments.iter().all(|s| s.contributors.len() == 1));
    assert_eq!(sources_at(&v, [1e7 + 5., 0.]), ["S:A"]);
    assert_eq!(sources_at(&v, [1e7 + 5., 0.0004000002]), ["S:B"]);
}
#[test]
fn panning_and_rebasing_do_not_change_adjacency() {
    let mut s = FixtureScene::empty();
    s.add(
        vec![0., 0.00004, -1., 1., 0.00004, -1., 0., 1., -1.],
        vec![0, 1, 2],
        0,
    );
    s.add(
        vec![1., 0.00006, -1., 0., 0.00006, -1., 0., -1., -1.],
        vec![0, 1, 2],
        0,
    );
    for b in &mut s.batches {
        b.flags = Participation {
            cut: false,
            project: true,
            occlude: false,
        };
    }
    let original = project(s.request("original-grid")).unwrap().view;
    assert_eq!(sources_at(&original, [0.5, 0.00004]), ["S:A"]);
    s.view.frame.origin_metres[1] = 0.00004;
    let panned = project(s.request("panned-grid")).unwrap().view;
    assert_eq!(sources_at(&panned, [0.5, 0.]), ["S:A"]);
    s.origin[1] += 0.00003;
    s.view.frame.origin_metres[1] -= 0.00003;
    for b in &mut s.batches {
        b.placement.translation_metres[1] -= 0.00003;
    }
    let rebased = project(s.request("rebased-grid")).unwrap().view;
    let world = |v: &ProjectedView| {
        lines(v, ProjectionRole::Projected)
            .into_iter()
            .map(|l| {
                l.map(|p| {
                    std::array::from_fn::<_, 2, _>(|k| {
                        p[k] + v.generation.view.frame.origin_metres[k]
                            + v.generation.scene_frame.origin_metres[k]
                    })
                })
            })
            .collect::<Vec<_>>()
    };
    let base = world(&original);
    for view in [&panned, &rebased] {
        let transformed = world(view);
        for (a, b) in [(&base, &transformed), (&transformed, &base)] {
            for line in a {
                for t in [0.25, 0.5, 0.75] {
                    let p = std::array::from_fn::<_, 2, _>(|k| {
                        line[0][k] + t * (line[1][k] - line[0][k])
                    });
                    assert!(b.iter().any(|[a, b]| {
                        let d = [b[0] - a[0], b[1] - a[1]];
                        let len = d[0].hypot(d[1]);
                        let q = [p[0] - a[0], p[1] - a[1]];
                        let along = (q[0] * d[0] + q[1] * d[1]) / len;
                        ((q[0] * d[1] - q[1] * d[0]) / len).abs() <= 1e-4
                            && along >= -1e-4
                            && along <= len + 1e-4
                    }));
                }
            }
        }
    }
}
#[test]
fn cut_plane_occluder_hides_the_back_edge() {
    let mut s = occlusion_scene();
    for p in s.meshes[1].0.chunks_mut(3) {
        p[2] = 0.;
    }
    let v = project(s.request("near-plane-occluder")).unwrap().view;
    assert!(sources_at(&v, [5., 0.]).is_empty());
    assert_eq!(sources_at(&v, [2., 0.]), ["S:A"]);
}
#[test]
fn inconsistent_winding_is_diagnosed_without_silent_repair() {
    let mut s = FixtureScene::quad();
    s.meshes[0].1[3..6].copy_from_slice(&[0, 3, 2]);
    let r = project(s.request("winding")).unwrap();
    assert!(r
        .diagnostics
        .iter()
        .any(|d| d.code == "derivation.ambiguous_topology"));
    assert_eq!(
        r.view.segments.len(),
        5,
        "retain the declared legacy crease policy"
    );
}
#[test]
fn signed_zero_does_not_duplicate_one_occurrence() {
    let mut s = FixtureScene::quad();
    let mut p = placement();
    p.translation_metres[1] = -0.;
    p.linear[0][1] = -0.;
    s.batches.push(Batch {
        mesh: 0,
        range: 0..2,
        object: 0,
        material: None,
        placement: p,
        flags: s.batches[0].flags.clone(),
        style: None,
        seam: None,
    });
    let v = project(s.request("signed-zero")).unwrap().view;
    assert_eq!(v.segments.len(), 4);
    assert_eq!(sources_at(&v, [0.5, 0.]), ["S:A"]);
}
#[test]
fn coincident_distinct_objects_follow_legacy_face_counting() {
    let mut s = FixtureScene::quad();
    s.ids.push("B".into());
    s.batches.push(Batch {
        mesh: 0,
        range: 0..2,
        object: 1,
        material: None,
        placement: placement(),
        flags: s.batches[0].flags.clone(),
        style: None,
        seam: None,
    });
    let r = project(s.request("coincident-facets")).unwrap();
    // Two separately attributed coincident faces are distinct occurrences. Legacy
    // scene-level counting suppresses their equal-normal edges; do not silently
    // replace this known limitation with per-object contour extraction.
    assert!(r.view.segments.is_empty());
    assert!(r
        .diagnostics
        .iter()
        .any(|d| d.code == "derivation.ambiguous_topology"));
}
#[test]
fn hidden_candidates_are_not_retained_as_attributions() {
    let mut s = occlusion_scene();
    s.meshes[1].0 = vec![-2., -2., -0.1, 12., -2., -0.1, 12., 2., -0.1, -2., 2., -0.1];
    let v = project(s.request("fully-hidden")).unwrap().view;
    assert!(v.segments.is_empty());
    assert!(v.attributions.is_empty());
    assert!(v.derivations.is_none());
    assert!(matches!(v.visibility, VisibilityEvaluation::DepthRaster(_)));
}
fn overlap() -> FixtureScene {
    let mut s = FixtureScene::triangle();
    s.ids.push("B".into());
    s.add(vec![4., 0., -1., 4., 0., 1., 16., 0., 1.], vec![0, 1, 2], 1);
    s
}
#[test]
fn partial_overlap_has_exact_sources() {
    let s = overlap();
    let v = project(s.request("overlap")).unwrap().view;
    assert_eq!(sources_at(&v, [2., 0.]), ["S:A"]);
    assert_eq!(sources_at(&v, [5., 0.]), ["S:A", "S:B"]);
    assert_eq!(sources_at(&v, [8., 0.]), ["S:B"]);
    assert_eq!(v.segments.len(), 3);
    for segment in &v.segments {
        assert!(
            segment.contributors.len()
                == if segment.ends_metres[0][0] == 4. {
                    2
                } else {
                    1
                }
        );
    }
    assert!(v.derivations.is_none());
}
#[test]
fn coincident_cut_collects_both_sources() {
    let mut s = overlap();
    s.meshes[1] = s.meshes[0].clone();
    let v = project(s.request("same")).unwrap().view;
    assert_eq!(v.segments.len(), 1);
    assert_eq!(v.segments[0].contributors.len(), 2);
}
#[test]
fn conflicting_styles_are_retained_and_diagnosed() {
    let mut s = overlap();
    s.batches[0].style = Some("heavy".into());
    s.batches[1].style = Some("light".into());
    let r = project(s.request("conflict")).unwrap();
    assert!(r
        .diagnostics
        .iter()
        .any(|d| d.code == "presentation.conflict"));
    assert_eq!(r.view.attributions.len(), 2);
}
#[test]
fn cut_and_projected_roles_do_not_collapse() {
    let mut s = FixtureScene::cube();
    s.batches[0].flags.project = true;
    let v = project(s.request("roles")).unwrap().view;
    assert!(!lines(&v, ProjectionRole::Cut).is_empty());
    assert!(!lines(&v, ProjectionRole::Projected).is_empty());
}
#[test]
fn reordered_input_handles_keep_source_keys() {
    let mut s = overlap();
    s.sources.push(("T".into(), "2".into()));
    s.object_sources = vec![0, 1];
    s.materials.clear();
    let a = project(s.request("first")).unwrap().view;
    assert_eq!(sources_at(&a, [5., 0.]), ["S:A", "T:B"]);
    s.sources.swap(0, 1);
    s.ids.swap(0, 1);
    s.object_sources.swap(0, 1);
    for source in &mut s.object_sources {
        *source = 1 - *source;
    }
    s.meshes.swap(0, 1);
    s.batches.swap(0, 1);
    for b in &mut s.batches {
        b.object = 1 - b.object;
        b.mesh = 1 - b.mesh;
    }
    let b = project(s.request("second")).unwrap().view;
    for x in [2., 5., 8.] {
        assert_eq!(sources_at(&a, [x, 0.]), sources_at(&b, [x, 0.]));
    }
}
#[test]
fn rebasing_and_units_preserve_world_lines() {
    let mut s = FixtureScene::triangle();
    s.origin = [1e6, 2e6, 0.];
    let a = project(s.request("metres")).unwrap().view;
    for p in &mut s.meshes[0].0 {
        *p *= 1000.;
    }
    s.batches[0].placement.metres_per_unit = 0.001;
    s.f32_meshes = Some(
        s.meshes
            .iter()
            .map(|(p, i)| (p.iter().map(|x| *x as f32).collect(), i.clone()))
            .collect(),
    );
    let b = project(s.request("mm")).unwrap().view;
    assert_eq!(
        lines(&a, ProjectionRole::Cut),
        lines(&b, ProjectionRole::Cut)
    );
    s.f32_meshes = None;
    s.origin[0] += 10.;
    s.batches[0].placement.translation_metres[0] = -10.;
    s.view.frame.origin_metres[0] -= 10.;
    let b = project(s.request("rebased")).unwrap().view;
    for (a, b) in lines(&a, ProjectionRole::Cut)
        .iter()
        .flatten()
        .zip(lines(&b, ProjectionRole::Cut).iter().flatten())
    {
        assert!((1e6 + a[0] - (s.origin[0] + s.view.frame.origin_metres[0] + b[0])).abs() < 1e-8);
    }
}
#[test]
fn below_cut_projects() {
    let mut s = FixtureScene::cube();
    s.view.frame.origin_metres[2] = 2.;
    s.view.depth_metres = 3.;
    s.batches[0].flags = Participation {
        cut: true,
        project: true,
        occlude: true,
    };
    let v = project(s.request("below")).unwrap().view;
    assert!(lines(&v, ProjectionRole::Cut).is_empty());
    assert!(!lines(&v, ProjectionRole::Projected).is_empty());
    assert_eq!(sources_at(&v, [0.25, 0.]), ["S:A"]);
    assert!(matches!(v.visibility, VisibilityEvaluation::DepthRaster(_)));
}
fn occlusion_scene() -> FixtureScene {
    let mut s = FixtureScene::empty();
    s.ids.push("B".into());
    s.add(
        vec![0., 0., -1., 10., 0., -1., 0., -1., -1.],
        vec![0, 1, 2],
        0,
    );
    s.batches[0].flags = Participation {
        cut: false,
        project: true,
        occlude: false,
    };
    s.add(
        vec![4., -2., -0.1, 6., -2., -0.1, 6., 2., -0.1, 4., 2., -0.1],
        vec![0, 1, 2, 0, 2, 3],
        1,
    );
    s.batches[1].flags = Participation {
        cut: false,
        project: false,
        occlude: true,
    };
    s
}
#[test]
fn near_face_hides_back_edge() {
    let s = occlusion_scene();
    let v = project(s.request("hidden")).unwrap().view;
    assert_eq!(sources_at(&v, [2., 0.]), ["S:A"]);
    assert!(sources_at(&v, [5., 0.]).is_empty());
    assert_eq!(sources_at(&v, [8., 0.]), ["S:A"]);
}
#[test]
fn occluder_only_emits_no_own_lines() {
    let s = occlusion_scene();
    let v = project(s.request("occluder")).unwrap().view;
    assert!(v
        .attributions
        .iter()
        .all(|a| a.origin.object == ObjectIndex(0)));
    assert_eq!(v.coverage[1].projection, WorkStatus::NotRequested);
    assert_eq!(v.coverage[1].occlusion, WorkStatus::Complete);
}
#[test]
fn crossing_slab_faces_are_clipped() {
    let mut s = occlusion_scene();
    s.meshes[1].0[2] = 1.;
    s.meshes[1].0[5] = -3.;
    s.meshes[1].0[8] = -3.;
    let v = project(s.request("cross")).unwrap().view;
    assert!(v
        .segments
        .iter()
        .flat_map(|s| s.ends_metres)
        .flatten()
        .all(f64::is_finite));
}
#[test]
fn outside_faces_do_not_index_outside_raster() {
    let mut s = occlusion_scene();
    for p in s.meshes[1].0.chunks_mut(3) {
        p[0] += 1e6;
    }
    let v = project(s.request("outside")).unwrap().view;
    assert_eq!(sources_at(&v, [5., 0.]), ["S:A"]);
}
#[test]
fn empty_projection_is_complete() {
    let mut s = FixtureScene::quad();
    s.view.frame.origin_metres[2] = -10.;
    s.batches[0].flags.occlude = true;
    let v = project(s.request("empty")).unwrap().view;
    assert!(v.segments.is_empty());
    assert_eq!(v.completion, Completion::Complete);
    assert!(matches!(v.visibility, VisibilityEvaluation::NotNeeded));
}
use bim_drawing::{input::*, output::*, project};
use support::*;
#[test]
fn flat_quad_has_no_triangulation_diagonal() {
    let s = FixtureScene::quad();
    let v = project(s.request("quad")).unwrap().view;
    assert_eq!(v.segments.len(), 4);
    assert_eq!(sources_at(&v, [0.5, 0.5]), Vec::<String>::new());
    assert_eq!(sources_at(&v, [0.5, 0.]), ["S:A"]);
}
#[test]
fn creased_faces_keep_the_crease() {
    let mut s = FixtureScene::empty();
    s.add(
        vec![0., 0., -0.5, 1., 0., -0.5, 0., 1., -0.5, 0., 0., -1.5],
        vec![0, 1, 2, 1, 0, 3],
        0,
    );
    s.batches[0].flags = Participation {
        cut: false,
        project: true,
        occlude: false,
    };
    let v = project(s.request("crease")).unwrap().view;
    assert!(v
        .attributions
        .iter()
        .any(|a| a.kind == DerivationKind::CreaseEdge));
    assert_eq!(sources_at(&v, [0.5, 0.]), ["S:A"]);
}
#[test]
fn batch_partition_does_not_change_edges() {
    let mut s = FixtureScene::quad();
    let a = project(s.request("whole")).unwrap().view;
    s.batches[0].range = 0..1;
    s.batches.push(Batch {
        mesh: 0,
        range: 1..2,
        object: 0,
        material: None,
        placement: placement(),
        flags: s.batches[0].flags.clone(),
        style: None,
        seam: None,
    });
    let b = project(s.request("partition")).unwrap().view;
    assert_eq!(a.segments.len(), b.segments.len());
    assert!(sources_at(&b, [0.5, 0.5]).is_empty());
}
#[test]
fn shared_mesh_preserves_distinct_occurrences() {
    let mut s = FixtureScene::quad();
    s.ids.push("B".into());
    for (object, dx) in [(0, 0.), (1, 2.)] {
        let mut p = placement();
        p.translation_metres[0] = dx;
        s.batches.push(Batch {
            mesh: 0,
            range: 0..2,
            object,
            material: None,
            placement: p,
            flags: s.batches[0].flags.clone(),
            style: None,
            seam: None,
        });
    }
    let v = project(s.request("occurrences")).unwrap().view;
    assert_eq!(v.segments.len(), 8);
    assert_eq!(sources_at(&v, [0.5, 0.]), ["S:A"]);
    assert_eq!(sources_at(&v, [2.5, 0.]), ["S:B"]);
}
#[test]
fn box_cut_is_sourced() {
    let s = FixtureScene::cube();
    let v = project(s.request("cut")).unwrap().view;
    let ls = lines(&v, ProjectionRole::Cut);
    let length: f64 = ls
        .iter()
        .map(|[a, b]| (b[0] - a[0]).hypot(b[1] - a[1]))
        .sum();
    assert!((length - 4.).abs() < 1e-8);
    for [a, b] in ls {
        assert!(
            (a[0] == b[0] && (a[0] == 0. || a[0] == 1.))
                || (a[1] == b[1] && (a[1] == 0. || a[1] == 1.))
        );
    }
    for p in [[0., 0.25], [1., 0.75], [0.25, 0.], [0.75, 1.]] {
        assert_eq!(sources_at(&v, p), ["S:A"]);
    }
    assert!(v
        .attributions
        .iter()
        .all(|a| a.kind == DerivationKind::CutIntersection));
}
#[test]
fn cut_material_and_style_survive() {
    let mut s = FixtureScene::cube();
    s.batches[0].range = 0..6;
    s.batches[0].material = Some(0);
    s.batches[0].style = Some("heavy".into());
    let b = &s.batches[0];
    s.batches.push(Batch {
        mesh: 0,
        range: 6..12,
        object: 0,
        material: None,
        placement: placement(),
        flags: b.flags.clone(),
        style: Some("light".into()),
        seam: None,
    });
    let v = project(s.request("styles")).unwrap().view;
    assert!(v
        .attributions
        .iter()
        .any(|a| a.origin.material == Some(MaterialIndex(0))
            && a.presentation.style.as_deref() == Some("heavy")));
    assert!(v
        .attributions
        .iter()
        .any(|a| a.origin.material.is_none() && a.presentation.style.as_deref() == Some("light")));
}
#[test]
fn local_identity_is_diagnosed() {
    let mut s = FixtureScene::triangle();
    s.local = true;
    s.options.identity_policy = IdentityPolicy::AllowSnapshotLocalObjects;
    let r = project(s.request("local")).unwrap();
    assert!(!r.view.segments.is_empty());
    assert!(matches!(
        r.view.objects[0].identity,
        Identity::SnapshotLocal(_)
    ));
    assert!(r
        .diagnostics
        .iter()
        .any(|d| d.code == "identity.snapshot_local"
            && matches!(d.target, DiagnosticTarget::Object(_))));
}
#[test]
fn unattributed_layer_range_is_preserved_when_allowed() {
    let mut s = FixtureScene::triangle();
    s.local = true;
    s.ids[0] = "unassigned-layer-range".into();
    s.options.identity_policy = IdentityPolicy::AllowSnapshotLocalObjects;
    let v = project(s.request("unassigned")).unwrap().view;
    assert_eq!(sources_at(&v, [3., 0.]), ["S:unassigned-layer-range"]);
}
#[test]
fn coplanar_tangent_and_degenerate_cuts_are_empty() {
    for z in [[0., 0., 0.], [0., -1., -1.], [0., 1., 1.]] {
        let mut s = FixtureScene::empty();
        s.add(
            vec![0., 0., z[0], 1., 0., z[1], 0., 1., z[2]],
            vec![0, 1, 2],
            0,
        );
        assert!(project(s.request("touch"))
            .unwrap()
            .view
            .segments
            .is_empty());
    }
}
