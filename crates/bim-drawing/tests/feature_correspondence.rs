#[path = "support/comparison.rs"]
mod support;
use bim_drawing::compare::*;
use support::*;

fn rectangle(bounds: [[f64; 3]; 2], revised_result: bool) -> ComparisonView {
    let mut v = if revised_result { revised() } else { view() };
    let [a, b] = bounds;
    v.lines = vec![
        line([[a[0], a[1]], [b[0], a[1]]]),
        line([[b[0], a[1]], [b[0], b[1]]]),
        line([[b[0], b[1]], [a[0], b[1]]]),
        line([[a[0], b[1]], [a[0], a[1]]]),
    ];
    v
}
fn evidence(
    v: &ComparisonView,
    bounds: [[f64; 3]; 2],
    digest: u8,
    class: GeometryFeatureClass,
) -> FeatureEvidenceSet {
    FeatureEvidenceSet::new(
        v.result_id.clone(),
        vec![ObjectFeatureEvidence {
            object: object(),
            bounds_metres: bounds,
            source_orientation: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
            normalized_shape_digest: [digest; 32],
            class,
        }],
    )
}
fn box_class() -> GeometryFeatureClass {
    GeometryFeatureClass::CompleteAxisAlignedBox { outward: true }
}

#[test]
fn translation_follows_the_source_side_even_when_it_occupies_another_old_sides_position() {
    let a = [[0., 0., 0.], [5., 0.2, 3.]];
    let b = [[5., 0., 0.], [10., 0.2, 3.]];
    let old = rectangle(a, false);
    let new = rectangle(b, true);
    let old_e = evidence(&old, a, 17, GeometryFeatureClass::EvaluatedMesh);
    let new_e = evidence(&new, b, 17, GeometryFeatureClass::EvaluatedMesh);
    let report = compare_feature_views(
        &old,
        &new,
        Some(&old_e),
        Some(&new_e),
        &ComparisonPolicy::unchanged_visible_v1(),
    )
    .unwrap();
    assert_eq!(report.matches.len(), 4);
    for (i, m) in report.matches.iter().enumerate() {
        assert_eq!((m.previous.0, m.current.0), (i, i));
        assert_eq!(m.kind, FeatureMatchKind::Translation);
    }
}

#[test]
fn verified_box_extension_keeps_end_and_midpoint_line_orientation() {
    let a = [[0., 0., 0.], [4., 0.2, 3.]];
    let b = [[0., 0., 0.], [4.5, 0.2, 3.]];
    let old = rectangle(a, false);
    let mut new = rectangle(b, true);
    new.lines[0].ends_metres.swap(0, 1);
    let old_e = evidence(&old, a, 17, box_class());
    let new_e = evidence(&new, b, 18, box_class());
    let report = compare_feature_views(
        &old,
        &new,
        Some(&old_e),
        Some(&new_e),
        &ComparisonPolicy::unchanged_visible_v1(),
    )
    .unwrap();
    assert_eq!(report.matches.len(), 4);
    assert_eq!(report.matches[0].orientation, EndpointOrientation::Reversed);
    assert_eq!(report.matches[0].kind, FeatureMatchKind::BoxFaceDeformation);
}

#[test]
fn missing_old_evidence_never_invents_movement_support() {
    let a = [[0., 0., 0.], [4., 0.2, 3.]];
    let b = [[2., 1., 0.], [6., 1.2, 3.]];
    let old = rectangle(a, false);
    let new = rectangle(b, true);
    let new_e = evidence(&new, b, 17, box_class());
    assert!(compare_feature_views(
        &old,
        &new,
        None,
        Some(&new_e),
        &ComparisonPolicy::unchanged_visible_v1(),
    )
    .unwrap()
    .matches
    .is_empty());
}

#[test]
fn changed_orientation_and_unproven_deformation_cannot_fall_back_to_coincident_sides() {
    let a = [[0., 0., 0.], [4., 0.2, 3.]];
    let b = [[0., 0., 0.], [4.5, 0.2, 3.]];
    let old = rectangle(a, false);
    let new = rectangle(b, true);
    let old_e = evidence(&old, a, 17, GeometryFeatureClass::EvaluatedMesh);
    let mut new_e = evidence(&new, b, 18, GeometryFeatureClass::EvaluatedMesh);
    assert!(compare_feature_views(
        &old,
        &new,
        Some(&old_e),
        Some(&new_e),
        &ComparisonPolicy::unchanged_visible_v1(),
    )
    .unwrap()
    .matches
    .is_empty());
    new_e.objects[0].normalized_shape_digest = [17; 32];
    new_e.objects[0].source_orientation = [[-1., 0., 0.], [0., -1., 0.], [0., 0., 1.]];
    assert!(compare_feature_views(
        &old,
        &new,
        Some(&old_e),
        Some(&new_e),
        &ComparisonPolicy::unchanged_visible_v1(),
    )
    .unwrap()
    .matches
    .is_empty());
}

#[test]
fn duplicate_current_strokes_are_not_resolved_by_feature_location() {
    let a = [[0., 0., 0.], [4., 0.2, 3.]];
    let b = [[1., 0., 0.], [5., 0.2, 3.]];
    let old = rectangle(a, false);
    let mut new = rectangle(b, true);
    new.lines.push(new.lines[0].clone());
    let old_e = evidence(&old, a, 17, box_class());
    let new_e = evidence(&new, b, 17, box_class());
    let report = compare_feature_views(
        &old,
        &new,
        Some(&old_e),
        Some(&new_e),
        &ComparisonPolicy::unchanged_visible_v1(),
    )
    .unwrap();
    assert_eq!(report.matches.len(), 3);
    assert!(!report.matches.iter().any(|m| m.previous.0 == 0));
}

#[test]
fn usable_unqualified_geometry_produces_a_report_without_forging_qualification() {
    let old = view();
    let mut new = revised();
    new.preparation = PreparationQualification::UnlocalizedFailure;
    let report = compare_feature_views(
        &old,
        &new,
        None,
        None,
        &ComparisonPolicy::unchanged_visible_v1(),
    )
    .unwrap();
    assert!(report.matches.is_empty());
    assert_eq!(report.current_unmatched.len(), 1);
    assert_eq!(
        new.preparation,
        PreparationQualification::UnlocalizedFailure
    );
    assert!(compare_views(&old, &new, &ComparisonPolicy::unchanged_visible_v1()).is_err());
    new.snapshot_contract_version = 99;
    assert!(compare_feature_views(
        &old,
        &new,
        None,
        None,
        &ComparisonPolicy::unchanged_visible_v1(),
    )
    .is_err());
}

#[test]
fn feature_evidence_is_bound_to_the_result_and_rejects_duplicate_or_invalid_records() {
    let a = [[0., 0., 0.], [4., 0.2, 3.]];
    let old = rectangle(a, false);
    let mut e = evidence(&old, a, 17, box_class());
    assert!(validate_feature_evidence(&old, &e).is_ok());
    e.result_id.value.push_str("wrong");
    assert!(validate_feature_evidence(&old, &e).is_err());
    e.result_id = old.result_id.clone();
    e.objects.push(e.objects[0].clone());
    assert!(validate_feature_evidence(&old, &e).is_err());
    e.objects.pop();
    e.objects[0].source_orientation[0][0] = 2.;
    assert!(validate_feature_evidence(&old, &e).is_err());
}

#[test]
fn extension_does_not_normalize_partial_strokes_or_depth_changes() {
    let a = [[0., 0., 0.], [4., 0.2, 3.]];
    let b = [[0., 0., 0.], [4.5, 0.2, 3.]];
    let mut old = rectangle(a, false);
    let mut new = rectangle(b, true);
    old.lines[0].ends_metres[1][0] = 2.;
    new.lines[0].ends_metres[1][0] = 2.25;
    let oe = evidence(&old, a, 17, box_class());
    let mut ne = evidence(&new, b, 18, box_class());
    let policy = ComparisonPolicy::unchanged_visible_v1();
    let report = compare_feature_views(&old, &new, Some(&oe), Some(&ne), &policy).unwrap();
    assert_eq!(report.matches.len(), 3);
    assert!(!report.matches.iter().any(|m| m.previous.0 == 0));
    ne.objects[0].bounds_metres[1][2] = 4.;
    assert!(
        compare_feature_views(&old, &new, Some(&oe), Some(&ne), &policy)
            .unwrap()
            .matches
            .is_empty()
    );
}

#[test]
fn all_contributors_must_support_the_same_transformed_stroke() {
    let a = [[0., 0., 0.], [4., 0.2, 3.]];
    let b = [[1., 0., 0.], [5., 0.2, 3.]];
    let mut old = rectangle(a, false);
    let mut new = rectangle(b, true);
    let mut second = object();
    second.identity = bim_drawing::output::Identity::Persistent(id("ifc.global-id", "second"));
    for v in [&mut old, &mut new] {
        let mut o = v.objects[0].clone();
        o.key = second.clone();
        v.objects.push(o);
        for line in &mut v.lines {
            let mut c = line.contributors[0].clone();
            c.object = second.clone();
            line.contributors.push(c);
        }
    }
    let mut oe = evidence(&old, a, 17, box_class());
    let mut ne = evidence(&new, b, 17, box_class());
    let mut e = oe.objects[0].clone();
    e.object = second;
    oe.objects.push(e.clone());
    // The second contributor did not move, so the common old span has no
    // certified single transformation even though the first contributor moved.
    ne.objects.push(e);
    assert!(compare_feature_views(
        &old,
        &new,
        Some(&oe),
        Some(&ne),
        &ComparisonPolicy::unchanged_visible_v1()
    )
    .unwrap()
    .matches
    .is_empty());
}
