#[path = "support/comparison.rs"]
mod support;
use bim_drawing::{compare::*, output::*};
use support::*;
fn current() -> ComparisonView {
    let mut v = revised();
    v.snapshot_contract_version = 2;
    v.context.generation.output_contract_version = 2;
    v.context.generation.semantics.revision = "4".into();
    v
}
fn policy(old: &str) -> ComparisonPolicy {
    let mut p = ComparisonPolicy::unchanged_visible_v1();
    let sem = |s: &str| RevisionedId {
        identity: id("bim-drawing", "downward-plan"),
        revision: s.into(),
    };
    p.allowed_generation_pairs.push(GenerationPair {
        previous: sem(old),
        current: sem("4"),
    });
    p
}
#[test]
fn saved_v3_strokes_compare_without_a_v3_generator() {
    let mut old = view();
    old.context.generation.semantics.revision = "3".into();
    let now = current();
    let result = compare_views(&old, &now, &policy("3")).unwrap();
    assert_eq!(result.matches.len(), 1);
    assert!(compare_views(&old, &now, &ComparisonPolicy::unchanged_visible_v1()).is_err());
}
#[test]
fn current_contract_accepts_silhouette_but_old_contract_cannot_disguise_it() {
    let mut v = current();
    v.lines[0].contributors[0].kind = DerivationKind::SilhouetteEdge;
    validate_snapshot(&v).unwrap();
    v.snapshot_contract_version = 1;
    v.context.generation.output_contract_version = 1;
    assert_eq!(
        validate_snapshot(&v).unwrap_err().code,
        ComparisonErrorCode::UnsupportedSnapshot
    );
}
#[test]
fn only_known_contract_pairs_are_supported() {
    for (snapshot, output) in [(1, 2), (2, 1), (3, 2), (2, 3)] {
        let mut v = current();
        v.snapshot_contract_version = snapshot;
        v.context.generation.output_contract_version = output;
        assert_eq!(
            validate_snapshot(&v).unwrap_err().code,
            ComparisonErrorCode::UnsupportedSnapshot
        );
    }
}
#[test]
fn current_reclassification_and_splits_do_not_borrow_old_line_identity() {
    let old = current();
    let mut now = current();
    now.result_id.value = "newest".into();
    assert_eq!(
        compare_views(&old, &now, &policy("4"))
            .unwrap()
            .matches
            .len(),
        1
    );
    now.lines[0].contributors[0].kind = DerivationKind::SilhouetteEdge;
    assert!(compare_views(&old, &now, &policy("4"))
        .unwrap()
        .matches
        .is_empty());
    now = current();
    now.result_id.value = "newest".into();
    now.lines[0].ends_metres[1][0] = 2.;
    assert!(compare_views(&old, &now, &policy("4"))
        .unwrap()
        .matches
        .is_empty());
    now.completion = Completion::Partial;
    assert_eq!(
        compare_views(&old, &now, &policy("4")).unwrap_err().code,
        ComparisonErrorCode::IncompleteView
    );
}
