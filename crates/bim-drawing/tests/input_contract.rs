mod support;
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
