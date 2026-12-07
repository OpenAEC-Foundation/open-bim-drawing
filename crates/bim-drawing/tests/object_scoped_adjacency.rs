mod support;
use bim_drawing::{
    input::*, output::*, project_with_profile, validate_request, validate_request_with_profile,
};
use support::*;

fn projected(s: &FixtureScene, profile: ProjectionProfile) -> ProjectionReport {
    project_with_profile(s.request("scope-test"), profile).unwrap()
}
fn batch(mesh: usize, range: std::ops::Range<usize>, object: usize) -> Batch {
    Batch {
        mesh,
        range,
        object,
        material: None,
        placement: placement(),
        flags: Participation {
            cut: false,
            project: true,
            occlude: false,
        },
        style: None,
        seam: None,
    }
}
fn coincident() -> FixtureScene {
    let mut s = FixtureScene::quad();
    s.sources.push(("T".into(), "1".into()));
    s.ids.push("A".into());
    s.object_sources.push(1);
    s.batches.push(batch(0, 0..2, 1));
    s
}

#[test]
fn coincident_objects_keep_all_sources_and_frozen_v2_behavior() {
    let s = coincident();
    assert!(projected(&s, ProjectionProfile::SharedV2)
        .view
        .segments
        .is_empty());
    let r = projected(&s, ProjectionProfile::ObjectScopedV3);
    assert_eq!(r.view.generation.generator.semantics.revision, "3");
    assert_eq!(r.view.segments.len(), 4);
    for p in [[0.5, 0.], [1., 0.5], [0.5, 1.], [0., 0.5]] {
        assert_eq!(sources_at(&r.view, p), ["S:A", "T:A"]);
    }
    assert!(sources_at(&r.view, [0.5, 0.5]).is_empty());
    assert!(!r
        .diagnostics
        .iter()
        .any(|d| d.code == "derivation.ambiguous_topology"));
}

#[test]
fn mesh_batch_and_material_partitioning_never_creates_a_triangulation_diagonal() {
    for separate_mesh in [false, true] {
        let mut s = FixtureScene::quad();
        s.batches[0].range = 0..1;
        let mut second = if separate_mesh {
            s.meshes.push((s.meshes[0].0.clone(), vec![0, 2, 3]));
            batch(1, 0..1, 0)
        } else {
            batch(0, 1..2, 0)
        };
        second.material = Some(0);
        second.style = Some("other-style".into());
        s.batches.push(second);
        for _ in 0..2 {
            let r = projected(&s, ProjectionProfile::ObjectScopedV3);
            assert_eq!(r.view.segments.len(), 4);
            assert!(sources_at(&r.view, [0.5, 0.5]).is_empty());
            assert_eq!(sources_at(&r.view, [0.5, 0.]), ["S:A"]);
            s.batches.reverse();
        }
    }
}

#[test]
fn shared_mesh_placements_and_duplicate_delivery_have_distinct_meanings() {
    let mut s = FixtureScene::quad();
    s.ids.push("B".into());
    let mut second = batch(0, 0..2, 1);
    second.placement.translation_metres[0] = 3.;
    s.batches.push(second);
    let r = projected(&s, ProjectionProfile::ObjectScopedV3);
    assert_eq!(r.view.segments.len(), 8);
    assert_eq!(sources_at(&r.view, [0.5, 0.]), ["S:A"]);
    assert_eq!(sources_at(&r.view, [3.5, 0.]), ["S:B"]);
    let mut s = FixtureScene::quad();
    let mut duplicate = batch(0, 0..2, 0);
    duplicate.material = Some(0);
    s.batches.push(duplicate);
    let r = projected(&s, ProjectionProfile::ObjectScopedV3);
    assert_eq!(r.view.segments.len(), 4);
    assert!(r.view.segments.iter().all(|l| l.contributors.len() == 2));
}

#[test]
fn only_declared_adjacency_groups_split_one_objects_surface() {
    let mut s = FixtureScene::quad();
    s.batches[0].range = 0..1;
    s.batches.push(batch(0, 1..2, 0));
    for (groups, count, diagonal) in [
        (
            vec![Some(AdjacencyGroup(1)), Some(AdjacencyGroup(1))],
            4,
            false,
        ),
        (
            vec![Some(AdjacencyGroup(1)), Some(AdjacencyGroup(2))],
            5,
            true,
        ),
        (vec![None, Some(AdjacencyGroup(1))], 5, true),
    ] {
        s.adjacency_groups = groups;
        assert!(validate_request(&s.request("v2-validation")).is_err());
        validate_request_with_profile(
            &s.request("v3-validation"),
            ProjectionProfile::ObjectScopedV3,
        )
        .unwrap();
        let r = projected(&s, ProjectionProfile::ObjectScopedV3);
        assert_eq!(r.view.segments.len(), count);
        assert_eq!(!sources_at(&r.view, [0.5, 0.5]).is_empty(), diagonal);
    }
    let mut s = coincident();
    s.adjacency_groups = vec![Some(AdjacencyGroup(1)), Some(AdjacencyGroup(1))];
    assert_eq!(
        projected(&s, ProjectionProfile::ObjectScopedV3)
            .view
            .segments
            .len(),
        4
    );
}

#[test]
fn groups_do_not_repurpose_seam_join_intent_and_diagnostics_are_object_scoped() {
    let mut s = FixtureScene::quad();
    s.batches[0].seam = Some(SeamGroup(1));
    assert!(project_with_profile(s.request("seam"), ProjectionProfile::ObjectScopedV3).is_err());
    s.batches[0].seam = None;
    s.meshes[0].1[3..6].copy_from_slice(&[0, 3, 2]);
    let r = projected(&s, ProjectionProfile::ObjectScopedV3);
    assert!(r.diagnostics.iter().any(|d|d.code=="derivation.ambiguous_topology" && matches!(&d.target,DiagnosticTarget::Object(k) if k.identity==Identity::Persistent(PersistentId{scheme:"fixture".into(),value:"A".into()}))));
}
