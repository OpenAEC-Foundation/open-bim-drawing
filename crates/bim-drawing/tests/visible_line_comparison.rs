#[path = "support/comparison.rs"]
mod support;
use bim_drawing::{compare::*, input::*, output::*};
use support::*;

fn compare(old: &ComparisonView, new: &ComparisonView) -> CorrespondenceReport {
    compare_views(old, new, &ComparisonPolicy::unchanged_visible_v1()).unwrap()
}

#[test]
fn unrelated_line_keeps_old_candidate() {
    let old = view();
    let mut new = revised();
    new.lines.insert(0, line([[0., 2.], [5., 2.]]));
    let report = compare(&old, &new);
    assert_eq!(report.matches.len(), 1);
    assert_eq!(report.matches[0].previous, ComparisonLineIndex(0));
    assert_eq!(report.matches[0].current, ComparisonLineIndex(1));
    assert_eq!(report.current_unmatched[0].line, ComparisonLineIndex(0));
    assert_eq!(
        report.current_unmatched[0].reason,
        UnmatchedReason::NoUnchangedCandidate
    );
    assert_eq!(report.previous_result_id, old.result_id);
    assert_eq!(report.current_result_id, new.result_id);
}

#[test]
fn endpoint_orientation_and_presentation_are_reported_separately() {
    let old = view();
    let mut new = revised();
    new.lines[0].ends_metres.reverse();
    new.lines[0].presentation.style = Some("user-layer".into());
    new.lines[0].contributors[0].presentation.tone = Tone::Faint;
    let report = compare(&old, &new);
    assert_eq!(report.matches.len(), 1);
    assert_eq!(report.matches[0].orientation, EndpointOrientation::Reversed);
    assert_eq!(report.matches[0].endpoint_errors_metres, [0., 0.]);
    assert!(report.matches[0].presentation_changed);
}

#[test]
fn tolerance_is_not_a_tie_break() {
    let old = view();
    let mut new = revised();
    for (delta, count) in [(0.5e-6, 1), (1e-6, 1), (1.5e-6, 0)] {
        new.lines[0].ends_metres = [[0., delta], [5., delta]];
        assert_eq!(compare(&old, &new).matches.len(), count);
    }
    new.lines[0].ends_metres = [[0., 0.5e-6], [5., 0.5e-6]];
    new.lines.push(line([[0., -0.5e-6], [5., -0.5e-6]]));
    for _ in 0..2 {
        let report = compare(&old, &new);
        assert!(report.matches.is_empty());
        assert_eq!(
            report.previous_unmatched[0].reason,
            UnmatchedReason::Ambiguous
        );
        assert!(report
            .current_unmatched
            .iter()
            .all(|l| l.reason == UnmatchedReason::Ambiguous));
        new.lines.reverse();
    }
    let report = compare(&new, &old);
    assert!(report.matches.is_empty());
}

#[test]
fn provenance_changes_are_not_geometry_matches() {
    let old = view();
    for case in 0..6 {
        let mut new = revised();
        match case {
            0 => new.lines[0].role = ProjectionRole::Cut,
            1 => new.lines[0].contributors[0].kind = DerivationKind::CreaseEdge,
            2 => {
                new.objects[0].key.identity = Identity::Persistent(id("ifc.global-id", "B"));
                new.lines[0].contributors[0].object = new.objects[0].key.clone();
            }
            3 => {
                new.lines[0].contributors[0].part =
                    Some(Identity::Persistent(id("part", "layer-1")))
            }
            4 => {
                new.lines[0].contributors[0].material = Some(ScopedIdentity {
                    source: old.sources[0].identity.clone(),
                    identity: Identity::Persistent(id("material", "concrete")),
                })
            }
            _ => {
                let mut b = new.objects[0].clone();
                b.key.identity = Identity::Persistent(id("ifc.global-id", "B"));
                let mut c = new.lines[0].contributors[0].clone();
                c.object = b.key.clone();
                new.objects.push(b);
                new.lines[0].contributors.push(c);
            }
        }
        assert!(compare(&old, &new).matches.is_empty(), "case {case}");
    }
}

#[test]
fn contributor_and_object_order_does_not_change_matches() {
    let mut old = view();
    let mut second = old.objects[0].clone();
    second.key.identity = Identity::Persistent(id("ifc.global-id", "B"));
    let mut c = old.lines[0].contributors[0].clone();
    c.object = second.key.clone();
    old.objects.push(second);
    old.lines[0].contributors.push(c);
    let mut new = old.clone();
    new.objects.reverse();
    new.lines[0].contributors.reverse();
    assert_eq!(compare(&old, &new).matches.len(), 1);
}

#[test]
fn local_ambiguous_failed_and_incompletely_supported_lines_do_not_transfer() {
    let old = view();
    for reason in [
        IneligibilityReason::SnapshotLocalIdentity,
        IneligibilityReason::AmbiguousIdentity,
        IneligibilityReason::PreparationFailure,
        IneligibilityReason::UnqualifiedMaterialization,
        IneligibilityReason::UncertainSupport,
    ] {
        let mut new = revised();
        new.objects[0].eligibility = LineEligibility::Ineligible(reason);
        assert_eq!(
            compare(&old, &new).current_unmatched[0].reason,
            UnmatchedReason::Ineligible(reason)
        );
    }
    let mut new = revised();
    new.objects[0].projection = WorkStatus::Incomplete;
    assert_eq!(
        compare(&old, &new).current_unmatched[0].reason,
        UnmatchedReason::Ineligible(IneligibilityReason::IncompleteCoverage)
    );
    let mut new = revised();
    let local = Identity::SnapshotLocal("step:2".into());
    new.objects[0].key.identity = local.clone();
    new.lines[0].contributors[0].object.identity = local;
    assert!(
        compare(&old, &new).matches.is_empty(),
        "local key cannot be promoted by an Eligible flag"
    );
    let mut new = revised();
    new.lines[0].contributors[0].part = Some(Identity::SnapshotLocal("part:1".into()));
    assert!(compare(&old, &new).matches.is_empty());
}

#[test]
fn tiny_lines_are_ineligible_and_point_contacts_are_not_whole_line_matches() {
    let mut old = view();
    old.lines[0].ends_metres = [[0., 0.], [2e-6, 0.]];
    let report = compare(&old, &old);
    assert!(report.matches.is_empty());
    assert_eq!(
        report.previous_unmatched[0].reason,
        UnmatchedReason::Ineligible(IneligibilityReason::IndistinguishableEndpoints)
    );
    let mut new = revised();
    new.lines[0].ends_metres = [[5., 0.], [10., 0.]];
    assert!(compare(&view(), &new).matches.is_empty());
}

#[test]
fn splits_visibility_gaps_movement_and_precision_corrections_remain_unmatched() {
    let mut old = view();
    old.lines[0].ends_metres = [[0., 0.], [10., 0.]];
    for spans in [
        vec![
            [[0., 0.], [4., 0.]],
            [[4., 0.], [6., 0.]],
            [[6., 0.], [10., 0.]],
        ],
        vec![[[0., 0.], [4., 0.]], [[6., 0.], [10., 0.]]],
        vec![[[0., 1.], [10., 1.]]],
        vec![[[0., 0.025], [10., 0.025]]],
        vec![],
    ] {
        let mut new = revised();
        new.lines = spans.into_iter().map(line).collect();
        let report = compare(&old, &new);
        assert!(report.matches.is_empty());
        assert_eq!(
            report.previous_unmatched[0].reason,
            UnmatchedReason::NoUnchangedCandidate
        );
        assert!(compare(&new, &old).matches.is_empty());
    }
}

#[test]
fn same_uv_only_establishes_visible_stroke_correspondence() {
    let report = compare(&view(), &revised());
    assert_eq!(report.matches.len(), 1);
    // Neither snapshot carries support depth. The public relation is explicitly
    // UnchangedLineMatch, not a physical feature/face or attachment resolution.
    assert_eq!(report.policy.identity.value, "unchanged-visible-line");
}

#[test]
fn unsupported_frames_and_semantic_pairs_fail_without_partial_matches() {
    let mut new = revised();
    new.context.view.frame.forward = [0., 1., 0.];
    assert!(compare_views(&view(), &new, &ComparisonPolicy::unchanged_visible_v1()).is_err());
    new = revised();
    new.context.generation.semantics.revision = "future".into();
    assert_eq!(
        compare_views(&view(), &new, &ComparisonPolicy::unchanged_visible_v1())
            .unwrap_err()
            .code,
        ComparisonErrorCode::UnsupportedSemantics
    );
}

#[test]
fn candidate_budget_failure_is_atomic_and_index_avoids_unrelated_lines() {
    let old = view();
    let mut new = revised();
    new.lines.push(line([[0., 0.], [5., 0.]]));
    let mut policy = ComparisonPolicy::unchanged_visible_v1();
    policy.max_candidate_pairs = 1;
    assert_eq!(
        compare_views(&old, &new, &policy).unwrap_err().code,
        ComparisonErrorCode::ResourceLimit
    );
    let mut many = revised();
    many.lines = (0..10000)
        .map(|i| line([[i as f64 * 10., 0.], [i as f64 * 10. + 5., 0.]]))
        .collect();
    let report = compare(&many, &many);
    assert_eq!(report.matches.len(), 10000);
    assert!(
        report.candidate_pairs <= 20000,
        "candidate search is bounded spatially"
    );
}

#[test]
fn coincident_equal_object_ids_in_different_sources_remain_independent() {
    let mut old = view();
    let mut second = old.objects[0].clone();
    second.key.source.value = "T".into();
    old.sources.push(SourceSnapshot {
        identity: second.key.source.clone(),
        revision: "other-ifc".into(),
    });
    let mut other = old.lines[0].clone();
    other.contributors[0].object = second.key.clone();
    old.objects.push(second);
    old.lines.push(other);
    let mut new = old.clone();
    new.sources.reverse();
    new.objects.reverse();
    new.lines.reverse();
    let report = compare(&old, &new);
    assert_eq!(report.matches.len(), 2);
    for pair in report.matches {
        assert_eq!(
            old.lines[pair.previous.0].contributors[0].object,
            new.lines[pair.current.0].contributors[0].object
        );
    }
}

#[test]
fn spatial_index_handles_vertical_runs_and_shared_endpoints_without_all_pairs() {
    let mut many = revised();
    for shared_origin in [false, true] {
        many.lines = (0..10000)
            .map(|i| {
                if shared_origin {
                    let angle = i as f64 * std::f64::consts::TAU / 10000.;
                    line([[0., 0.], [angle.cos() * 10., angle.sin() * 10.]])
                } else {
                    line([[0., i as f64 * 10.], [0., i as f64 * 10. + 5.]])
                }
            })
            .collect();
        let report = compare(&many, &many);
        assert_eq!(report.matches.len(), 10000);
        assert!(
            report.candidate_pairs <= 20000,
            "source/spatial index must avoid quadratic enumeration"
        );
    }
}
