mod support;
use bim_drawing::{project, validate_request};
use support::FixtureScene;
#[test]
fn preflight_accepts_valid_scene_without_generating_a_view() {
    let s = FixtureScene::quad();
    assert!(validate_request(&s.request("valid")).is_ok());
}
#[test]
fn preflight_and_project_agree_on_failure() {
    let mut s = FixtureScene::quad();
    s.view.frame.origin_metres[0] = 1e30;
    let a = validate_request(&s.request("range")).unwrap_err();
    let b = project(s.request("range")).unwrap_err();
    assert_eq!(a.diagnostics[0].code, b.diagnostics[0].code);
    s.view.frame.origin_metres[0] = 0.;
    s.local = true;
    let a = validate_request(&s.request("identity")).unwrap_err();
    let b = project(s.request("identity")).unwrap_err();
    assert_eq!(a.diagnostics[0].code, b.diagnostics[0].code);
}
