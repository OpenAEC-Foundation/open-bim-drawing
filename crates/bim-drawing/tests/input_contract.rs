mod support;
#[test]
fn finite_extreme_geometry_fails_without_hanging() {
    let mut s = FixtureScene::empty();
    s.add(
        vec![0., 0., -1., 1.7e308, 1.7e308, 0., -1.7e308, -1.7e308, 0.],
        vec![0, 1, 2],
        0,
    );
    s.options.tolerances.edge_snap_metres = 1e308;
    let (send, receive) = std::sync::mpsc::channel();
    // The test process exits even if a buggy projection worker loops on NaN.
    std::thread::spawn(move || {
        let _ = send.send(project(s.request("extreme")));
    });
    let result = receive
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("finite input must terminate with an explicit numerical failure");
    assert!(
        result.is_err(),
        "unrepresentable arithmetic must not produce a complete view"
    );
}
#[test]
fn unrepresentable_view_space_edge_keys_fail() {
    let mut s = FixtureScene::quad();
    s.view.frame.origin_metres[0] = 1e30;
    failure(&s, "input.invalid_buffer");
}
use bim_drawing::{input::*, output::*, project};
use support::*;
fn failure(s: &FixtureScene, code: &str) {
    let e = project(s.request("failure")).unwrap_err();
    assert!(e.diagnostics.iter().any(|d| d.code == code), "{e:?}");
}
#[test]
fn empty_view_is_complete() {
    let s = FixtureScene::empty();
    let r = project(s.request("empty")).unwrap();
    assert_eq!(r.view.completion, Completion::Complete);
    assert!(r.view.segments.is_empty());
    assert!(r.view.bounds.is_none());
    assert!(r.view.derivations.is_none());
    assert_eq!(r.view.sources[0].identity.value, "S");
    assert_eq!(r.view.coverage[0].cut, WorkStatus::NotRequested);
}
#[test]
fn invalid_index_is_failure() {
    let mut s = FixtureScene::triangle();
    s.meshes[0].1[2] = 99;
    failure(&s, "input.invalid_buffer");
}
#[test]
fn strict_identity_rejects_local() {
    let mut s = FixtureScene::triangle();
    s.local = true;
    failure(&s, "input.local_identity_forbidden");
}
#[test]
fn strict_identity_rejects_unattributed_range() {
    let mut s = FixtureScene::triangle();
    s.local = true;
    s.ids[0] = "unassigned-layer-range".into();
    failure(&s, "input.local_identity_forbidden");
}
#[test]
fn unsupported_modes_fail_explicitly() {
    let mut s = FixtureScene::empty();
    let mut r = s.request("evidence");
    r.evidence = EvidenceMode::Derivations;
    assert!(project(r).is_err());
    s.view.crop = Some(Rect2 {
        min_metres: [0., 0.],
        max_metres: [1., 1.],
    });
    failure(&s, "input.unsupported_request");
    s.view.crop = None;
    s.view.frame.forward = [0., 0., 1.];
    failure(&s, "input.unsupported_request");
    let mut s = FixtureScene::triangle();
    s.batches[0].seam = Some(SeamGroup(0));
    failure(&s, "input.unsupported_request");
}
#[test]
fn malformed_geometry_and_placement_fail() {
    let mut s = FixtureScene::triangle();
    s.meshes[0].0[0] = f64::NAN;
    failure(&s, "input.nonfinite_geometry");
    s.meshes[0].0[0] = 0.;
    s.batches[0].placement.linear = [[0.; 3]; 3];
    failure(&s, "input.invalid_placement");
}
