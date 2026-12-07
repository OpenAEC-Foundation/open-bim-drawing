#[path = "support/comparison.rs"]
mod support;
use bim_drawing::{compare::*, output::*};
use support::*;

fn failure(mutator: impl FnOnce(&mut ComparisonView), code: ComparisonErrorCode) {
    let old = view();
    let mut new = revised();
    mutator(&mut new);
    let error =
        validate_comparison(&old, &new, &ComparisonPolicy::unchanged_visible_v1()).unwrap_err();
    assert_eq!(error.code, code, "{error:?}");
    assert_eq!(error.side, Some(ComparisonSide::Current));
}

#[test]
fn reject_invalid_comparison_view() {
    failure(
        |v| v.snapshot_contract_version = 99,
        ComparisonErrorCode::UnsupportedSnapshot,
    );
    failure(
        |v| v.result_id.value.clear(),
        ComparisonErrorCode::InvalidIdentity,
    );
    failure(
        |v| v.lines[0].ends_metres[0][0] = f64::NAN,
        ComparisonErrorCode::InvalidGeometry,
    );
    failure(
        |v| v.context.view.depth_metres = f64::INFINITY,
        ComparisonErrorCode::InvalidGeometry,
    );
    failure(
        |v| v.lines[0].contributors.clear(),
        ComparisonErrorCode::InvalidBinding,
    );
    failure(
        |v| v.lines[0].contributors[0].object.source.value = "missing".into(),
        ComparisonErrorCode::InvalidBinding,
    );
    failure(
        |v| v.objects.push(v.objects[0].clone()),
        ComparisonErrorCode::DuplicateIdentity,
    );
    failure(
        |v| v.sources.push(v.sources[0].clone()),
        ComparisonErrorCode::DuplicateIdentity,
    );
    failure(
        |v| v.completion = Completion::Partial,
        ComparisonErrorCode::IncompleteView,
    );
    failure(
        |v| v.preparation = PreparationQualification::UnlocalizedFailure,
        ComparisonErrorCode::UnqualifiedPreparation,
    );
}

#[test]
fn reject_invalid_policy() {
    for tolerance in [0., -1., f64::NAN, f64::INFINITY, 0.001] {
        let mut policy = ComparisonPolicy::unchanged_visible_v1();
        policy.endpoint_tolerance_metres = tolerance;
        assert_eq!(
            validate_comparison(&view(), &revised(), &policy)
                .unwrap_err()
                .code,
            ComparisonErrorCode::InvalidPolicy
        );
    }
}

#[test]
fn revision_is_not_configuration() {
    validate_comparison(
        &view(),
        &revised(),
        &ComparisonPolicy::unchanged_visible_v1(),
    )
    .unwrap();
    for change in [0, 1, 2, 3, 4, 5, 6] {
        let mut new = revised();
        match change {
            0 => new
                .context
                .preparation
                .configuration
                .push_str(";CSG=changed"),
            1 => new
                .context
                .selection
                .configuration
                .push_str(";range=changed"),
            2 => new.context.materialization.revision = "2".into(),
            3 => new.context.view.frame.origin_metres[2] += 0.1,
            4 => new.context.view.depth_metres += 0.1,
            5 => new
                .context
                .projection_configuration
                .push_str(";snap=changed"),
            _ => new.context.coordinate_system.value = "unrelated".into(),
        }
        assert_eq!(
            validate_comparison(&view(), &new, &ComparisonPolicy::unchanged_visible_v1())
                .unwrap_err()
                .code,
            ComparisonErrorCode::IncompatibleContext
        );
    }
    failure(
        |v| v.context.generation.semantics.revision = "unknown".into(),
        ComparisonErrorCode::UnsupportedSemantics,
    );
    failure(
        |v| v.context.generation.output_contract_version = 99,
        ComparisonErrorCode::UnsupportedSnapshot,
    );
}

#[test]
fn local_objects_and_known_object_failures_are_structurally_valid_but_not_proven_persistent() {
    let old = view();
    let mut new = revised();
    let local = Identity::SnapshotLocal("step:42".into());
    new.objects[0].key.identity = local.clone();
    new.lines[0].contributors[0].object.identity = local;
    new.objects[0].eligibility =
        LineEligibility::Ineligible(IneligibilityReason::SnapshotLocalIdentity);
    validate_comparison(&old, &new, &ComparisonPolicy::unchanged_visible_v1()).unwrap();
}

#[test]
fn saved_snapshot_validation_checks_structure_without_claiming_completeness() {
    let mut snapshot = view();
    snapshot.completion = Completion::Partial;
    snapshot.preparation = PreparationQualification::UnlocalizedFailure;
    validate_snapshot(&snapshot).unwrap();
    assert_eq!(
        validate_comparison(
            &snapshot,
            &view(),
            &ComparisonPolicy::unchanged_visible_v1()
        )
        .unwrap_err()
        .code,
        ComparisonErrorCode::IncompleteView
    );
    snapshot.lines[0].contributors[0].object.source.value = "missing".into();
    assert_eq!(
        validate_snapshot(&snapshot).unwrap_err().code,
        ComparisonErrorCode::InvalidBinding
    );
}
