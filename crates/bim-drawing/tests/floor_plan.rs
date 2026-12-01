mod support;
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
