#[path = "support/comparison.rs"]
mod support;

use bim_drawing::compare::*;
use bim_drawing::output::{Completion, DerivationKind, Identity, ProjectionRole, WorkStatus};
use support::*;

fn corner_case() -> (
    ComparisonView,
    ComparisonView,
    FeatureEvidenceSet,
    FeatureEvidenceSet,
    ComparisonPolicy,
) {
    let mut before = view();
    let mut after = revised();
    for v in [&mut before, &mut after] {
        v.snapshot_contract_version = 2;
        v.context.generation.output_contract_version = 2;
        v.context.generation.semantics.revision = "4".into();
    }
    before.lines = vec![line([[5.9, -2.], [5.9, 2.]])];
    after.lines = vec![
        line([[6.2, 2.], [6.2, 0.5]]),
        line([[6.2, -0.5], [6.2, -2.]]),
    ];
    let evidence = |v: &ComparisonView, x: f64| {
        FeatureEvidenceSet::new(
            v.result_id.clone(),
            vec![ObjectFeatureEvidence {
                object: object(),
                bounds_metres: [[x, -2., 0.], [x + 0.2, 2., 0.8]],
                source_orientation: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
                normalized_shape_digest: [21; 32],
                class: GeometryFeatureClass::CompleteAxisAlignedBox { outward: true },
            }],
        )
    };
    let a = evidence(&before, 5.9);
    let b = evidence(&after, 6.2);
    let mut policy = ComparisonPolicy::unchanged_visible_v1();
    policy.allowed_generation_pairs[0].previous.revision = "4".into();
    policy.allowed_generation_pairs[0].current.revision = "4".into();
    (before, after, a, b, policy)
}

fn query(v: &ComparisonView, point: [f64; 2], snap: PointSnap) -> PointQuery {
    PointQuery {
        previous_result_id: v.result_id.clone(),
        previous_line: ComparisonLineIndex(0),
        point_metres: point,
        snap,
    }
}

#[test]
fn translated_wall_corner_survives_visible_split() {
    let (a, b, ea, eb, p) = corner_case();
    let report = compare_feature_views(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert!(report.matches.is_empty());
    let mut comparison = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    for _ in 0..9 {
        let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
        assert_eq!(
            comparison.resolve_point(&q).unwrap(),
            PointOutcome::Resolved {
                point_metres: [6.2, -2.],
                current_line: ComparisonLineIndex(1),
                motion: PointMotion::Translated,
            }
        );
    }
    let q = query(&a, [5.9, 0.], PointSnap::Midpoint);
    assert_eq!(
        comparison.resolve_point(&q).unwrap(),
        PointOutcome::Unresolved(PointRefusal::NoVisibleSupport)
    );
    assert_eq!(comparison.analyzed_occurrences(), 1);
}

#[test]
fn two_walls_keep_the_fixed_corner_and_measure_6300_mm() {
    let (mut a, mut b, mut ea, mut eb, p) = corner_case();
    let mut fixed = object();
    fixed.identity = Identity::Persistent(id("ifc.global-id", "fixed"));
    for (view, evidence) in [(&mut a, &mut ea), (&mut b, &mut eb)] {
        let mut o = view.objects[0].clone();
        o.key = fixed.clone();
        let mut l = line([[-0.1, -2.], [-0.1, 2.]]);
        l.contributors[0].object = fixed.clone();
        view.objects.push(o);
        view.lines.push(l);
        let mut f = evidence.objects[0].clone();
        f.object = fixed.clone();
        f.bounds_metres = [[-0.1, -2., 0.], [0.1, 2., 0.8]];
        evidence.objects.push(f);
    }
    let mut compare = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    let mut fixed_query = query(&a, [-0.1, -2.], PointSnap::Endpoint(LineEnd::Start));
    fixed_query.previous_line = ComparisonLineIndex(1);
    let PointOutcome::Resolved {
        point_metres: first,
        current_line,
        motion: PointMotion::Unchanged,
    } = compare.resolve_point(&fixed_query).unwrap()
    else {
        panic!("fixed corner lost")
    };
    assert_eq!(b.lines[current_line.0].contributors[0].object, fixed);
    let PointOutcome::Resolved {
        point_metres: second,
        current_line,
        motion: PointMotion::Translated,
    } = compare
        .resolve_point(&query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start)))
        .unwrap()
    else {
        panic!("moving corner lost")
    };
    assert_eq!(b.lines[current_line.0].contributors[0].object, object());
    assert_eq!(first, [-0.1, -2.]);
    assert_eq!(second, [6.2, -2.]);
    assert!(((second[0] - first[0]) * 1000. - 6300.).abs() < 1e-9);
}

#[test]
fn a_clip_endpoint_is_not_a_proven_box_corner() {
    let (mut a, b, ea, eb, p) = corner_case();
    a.lines[0].ends_metres[0] = [5.9, -1.];
    let mut c = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert_eq!(
        c.resolve_point(&query(&a, [5.9, -1.], PointSnap::Endpoint(LineEnd::Start)))
            .unwrap(),
        PointOutcome::Unresolved(PointRefusal::UnprovenSourcePoint)
    );
}

#[test]
fn unsafe_coverage_refuses_and_independent_silhouette_warnings_do_not() {
    let (a, mut b, ea, eb, p) = corner_case();
    let mut unrelated = b.objects[0].clone();
    unrelated.key.identity = Identity::Persistent(id("ifc.global-id", "warning-elsewhere"));
    unrelated.projection = WorkStatus::Incomplete;
    b.objects.push(unrelated);
    b.completion = Completion::Partial;
    let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    let mut c = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert!(matches!(
        c.resolve_point(&q).unwrap(),
        PointOutcome::Resolved { .. }
    ));
    b.objects[1].occlusion = WorkStatus::Incomplete;
    let mut c = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert_eq!(
        c.resolve_point(&q).unwrap(),
        PointOutcome::Unresolved(PointRefusal::IncompleteCoverage)
    );
}

#[test]
fn proven_translation_allows_one_rounded_stroke_but_rejects_an_ambiguous_pair() {
    let (mut a, mut b, mut ea, mut eb, p) = corner_case();
    let x = 216.;
    let moved = 216.017;
    let rounded = moved + 0.000008;
    a.lines = vec![line([[x, -2.], [x, 2.]])];
    b.lines = vec![line([[rounded, -2.], [rounded, 2.]])];
    for (evidence, x) in [(&mut ea, x), (&mut eb, moved)] {
        evidence.objects[0].bounds_metres = [[x, -2., 0.], [x + 0.2, 2., 0.8]];
        evidence.objects[0].class = GeometryFeatureClass::EvaluatedMesh;
    }
    let q = query(&a, [x, -2.], PointSnap::Endpoint(LineEnd::Start));
    let mut comparison = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert_eq!(
        comparison.resolve_point(&q).unwrap(),
        PointOutcome::Resolved {
            point_metres: [rounded, -2.],
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Translated,
        }
    );
    b.lines
        .push(line([[moved - 0.000008, -2.], [moved - 0.000008, 2.]]));
    let mut comparison = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert_eq!(
        comparison.resolve_point(&q).unwrap(),
        PointOutcome::Unresolved(PointRefusal::AmbiguousSupport)
    );
    eb.objects[0].normalized_shape_digest = [6; 32];
    let mut comparison = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert_eq!(
        comparison.resolve_point(&q).unwrap(),
        PointOutcome::Unresolved(PointRefusal::ChangedObject)
    );
}

#[test]
fn rounding_does_not_exchange_a_physical_midpoint_for_a_clipped_line_midpoint() {
    let (mut a, mut b, mut ea, mut eb, p) = corner_case();
    let x = 216.;
    let moved = 216.017;
    let rounded = moved + 0.000008;
    a.lines = vec![line([[x, -1.], [x, 1.]])];
    b.lines = vec![line([[rounded, -2.], [rounded, 1.]])];
    for (evidence, x) in [(&mut ea, x), (&mut eb, moved)] {
        evidence.objects[0].bounds_metres = [[x, -2., 0.], [x + 0.2, 2., 0.8]];
    }
    let q = query(&a, [x, 0.], PointSnap::Midpoint);
    let mut comparison = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert_eq!(
        comparison.resolve_point(&q).unwrap(),
        PointOutcome::Resolved {
            point_metres: [rounded, 0.],
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Translated,
        }
    );
}

#[test]
fn unlocalized_preparation_loss_keeps_even_an_identical_stroke_open() {
    let (a, mut b, ea, mut eb, p) = corner_case();
    b.lines = a.lines.clone();
    eb.objects = ea.objects.clone();
    b.preparation = PreparationQualification::UnlocalizedFailure;
    let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    let mut comparison = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert_eq!(
        comparison.resolve_point(&q).unwrap(),
        PointOutcome::Unresolved(PointRefusal::IncompleteCoverage)
    );
    assert_eq!(comparison.analyzed_occurrences(), 0);
}

#[test]
fn stale_queries_and_missing_historical_evidence_are_rejected() {
    let (a, b, _, eb, p) = corner_case();
    let mut c = AssociationComparison::new(&a, &b, None, Some(&eb), &p).unwrap();
    let mut q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    assert_eq!(
        c.resolve_point(&q).unwrap(),
        PointOutcome::Unresolved(PointRefusal::MissingObjectEvidence)
    );
    q.previous_result_id = b.result_id.clone();
    assert_eq!(
        c.resolve_point(&q).unwrap_err().code,
        ComparisonErrorCode::InvalidBinding
    );
}

#[test]
fn known_motion_takes_precedence_over_a_face_at_the_old_position() {
    let (a, mut b, ea, mut eb, p) = corner_case();
    eb.objects[0].bounds_metres = [[5.7, -2., 0.], [5.9, 2., 0.8]];
    b.lines = vec![line([[5.9, -2.], [5.9, 2.]]), line([[5.7, -2.], [5.7, 2.]])];
    let mut c = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    assert_eq!(
        c.resolve_point(&q).unwrap(),
        PointOutcome::Resolved {
            point_metres: [5.7, -2.],
            current_line: ComparisonLineIndex(1),
            motion: PointMotion::Translated
        }
    );
}

#[test]
fn an_unproven_motion_does_not_override_an_independently_unchanged_stroke() {
    let (a, mut b, ea, mut eb, p) = corner_case();
    b.lines = a.lines.clone();
    let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    let mut c = AssociationComparison::new(&a, &b, None, Some(&eb), &p).unwrap();
    assert!(matches!(
        c.resolve_point(&q).unwrap(),
        PointOutcome::Resolved {
            motion: PointMotion::Unchanged,
            ..
        }
    ));
    eb.objects[0].source_orientation = [[-1., 0., 0.], [0., -1., 0.], [0., 0., 1.]];
    let mut c = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert_eq!(
        c.resolve_point(&q).unwrap(),
        PointOutcome::Unresolved(PointRefusal::ChangedObject)
    );
}

#[test]
fn merging_then_comparing_another_revision_carries_the_physical_corner_once() {
    let (a, mut b, ea, eb, p) = corner_case();
    b.lines = vec![line([[6.2, -2.1], [6.2, 2.]])];
    let mut first = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    let PointOutcome::Resolved { point_metres, .. } = first.resolve_point(&q).unwrap() else {
        panic!("corner was lost in merge")
    };
    assert_eq!(point_metres, [6.2, -2.]);
    let mut next = b.clone();
    next.result_id.value = "third".into();
    next.lines = vec![line([[6.4, 2.], [6.4, -2.]])];
    let mut en = eb.clone();
    en.result_id = next.result_id.clone();
    en.objects[0].bounds_metres = [[6.4, -2., 0.], [6.6, 2., 0.8]];
    let mut second = AssociationComparison::new(&b, &next, Some(&eb), Some(&en), &p).unwrap();
    let PointOutcome::Resolved { point_metres, .. } = second
        .resolve_point(&query(&b, point_metres, q.snap))
        .unwrap()
    else {
        panic!("corner was lost after a second placement")
    };
    assert!((point_metres[0] - 6.4).abs() < 1e-12);
    assert_eq!(point_metres[1], -2.);
    assert_eq!(second.analyzed_occurrences(), 1);
    assert!(((point_metres[0] + 0.1) * 1000. - 6500.).abs() < 1e-9);

    let mut replay = next.clone();
    replay.result_id.value = "repeat".into();
    let mut replay_evidence = en.clone();
    replay_evidence.result_id = replay.result_id.clone();
    let mut repeat =
        AssociationComparison::new(&next, &replay, Some(&en), Some(&replay_evidence), &p).unwrap();
    let same = repeat
        .resolve_point(&query(
            &next,
            point_metres,
            PointSnap::Endpoint(LineEnd::End),
        ))
        .unwrap();
    assert_eq!(
        same,
        PointOutcome::Resolved {
            point_metres,
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Unchanged,
        }
    );
}

#[test]
fn shared_support_distinguishes_two_source_occurrences_of_the_same_object() {
    let (mut a, mut b, mut ea, mut eb, p) = corner_case();
    let mut other = object();
    other.source = id("test.source", "second occurrence");
    for (view, evidence) in [(&mut a, &mut ea), (&mut b, &mut eb)] {
        let mut source = view.sources[0].clone();
        source.identity = other.source.clone();
        let mut occurrence = view.objects[0].clone();
        occurrence.key = other.clone();
        let mut feature = evidence.objects[0].clone();
        feature.object = other.clone();
        view.sources.push(source);
        view.objects.push(occurrence);
        evidence.objects.push(feature);
        for line in &mut view.lines {
            let mut contributor = line.contributors[0].clone();
            contributor.object = other.clone();
            line.contributors.push(contributor);
        }
    }
    let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    let mut context = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert!(matches!(
        context.resolve_point(&q).unwrap(),
        PointOutcome::Resolved { .. }
    ));
    assert_eq!(context.analyzed_occurrences(), 2);

    eb.objects[1].bounds_metres[0][0] -= 0.1;
    eb.objects[1].bounds_metres[1][0] -= 0.1;
    let mut context = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    assert_eq!(
        context.resolve_point(&q).unwrap(),
        PointOutcome::Unresolved(PointRefusal::ConflictingMotion)
    );
}

#[test]
fn wrong_view_and_ambiguous_point_support_are_refused() {
    let (a, mut b, ea, eb, p) = corner_case();
    b.context.view.depth_metres += 0.1;
    let error = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p)
        .err()
        .unwrap();
    assert_eq!(error.code, ComparisonErrorCode::IncompatibleContext);

    b.context.view.depth_metres = a.context.view.depth_metres;
    b.lines.push(b.lines[1].clone());
    let mut c = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    assert_eq!(
        c.resolve_point(&q).unwrap(),
        PointOutcome::Unresolved(PointRefusal::AmbiguousSupport)
    );

    b.objects.push(b.objects[0].clone());
    assert!(AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).is_err());
}

#[test]
fn physical_midpoint_survives_when_it_is_inside_a_different_fragment() {
    let (a, mut b, ea, eb, p) = corner_case();
    b.lines = vec![
        line([[6.2, -2.], [6.2, 0.25]]),
        line([[6.2, 1.], [6.2, 2.]]),
    ];
    let mut context = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    let q = query(&a, [5.9, 0.], PointSnap::Midpoint);
    assert_eq!(
        context.resolve_point(&q).unwrap(),
        PointOutcome::Resolved {
            point_metres: [6.2, 0.],
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Translated,
        },
    );
}

fn cut_side_case() -> (
    ComparisonView,
    ComparisonView,
    FeatureEvidenceSet,
    FeatureEvidenceSet,
    ComparisonPolicy,
) {
    let (mut before, mut after, mut old, mut new, policy) = corner_case();
    let cut = |x| {
        let mut stroke = line([[x, -2.], [x, 2.]]);
        stroke.role = ProjectionRole::Cut;
        stroke.contributors[0].kind = DerivationKind::CutIntersection;
        stroke
    };
    before.lines[0].ends_metres = [[5.9, -1.99998], [5.9, 1.99998]];
    before.lines.push(cut(5.9));
    after.lines = vec![cut(6.2)];
    old.objects[0].bounds_metres[1][2] = 3.;
    new.objects[0].bounds_metres[1][2] = 3.;
    (before, after, old, new, policy)
}

#[test]
fn projected_box_endpoint_keeps_its_position_on_the_same_verified_cut_side() {
    let (before, after, old, new, policy) = cut_side_case();
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    let query = query(
        &before,
        [5.9, -1.99998],
        PointSnap::Endpoint(LineEnd::Start),
    );
    // The projected span is gone. Keep the 20 micrometre offset from the
    // corner exactly, using the visible cut side of the same source box.
    assert_eq!(
        comparison.resolve_point(&query).unwrap(),
        PointOutcome::Resolved {
            point_metres: [6.2, -1.99998],
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Translated,
        }
    );
}

#[test]
fn a_cut_side_from_a_different_occurrence_cannot_replace_the_projected_endpoint() {
    let (before, mut after, old, new, policy) = cut_side_case();
    let mut other = after.objects[0].clone();
    other.key.identity = Identity::Persistent(id("ifc.global-id", "other side"));
    after.lines[0].contributors[0].object = other.key.clone();
    after.objects.push(other);
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    let query = query(
        &before,
        [5.9, -1.99998],
        PointSnap::Endpoint(LineEnd::Start),
    );
    assert_eq!(
        comparison.resolve_point(&query).unwrap(),
        PointOutcome::Unresolved(PointRefusal::NoVisibleSupport),
    );
}

#[test]
fn the_replacement_cut_must_be_unique_and_cover_the_verified_side() {
    let (before, mut after, old, new, policy) = cut_side_case();
    after.lines.push(after.lines[0].clone());
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    let query = query(
        &before,
        [5.9, -1.99998],
        PointSnap::Endpoint(LineEnd::Start),
    );
    assert_eq!(
        comparison.resolve_point(&query).unwrap(),
        PointOutcome::Unresolved(PointRefusal::AmbiguousSupport),
    );

    after.lines.truncate(1);
    after.lines[0].ends_metres[1][1] = 0.;
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    assert_eq!(
        comparison.resolve_point(&query).unwrap(),
        PointOutcome::Unresolved(PointRefusal::NoVisibleSupport),
    );
}

fn tabletop_corner_case() -> (
    ComparisonView,
    ComparisonView,
    FeatureEvidenceSet,
    FeatureEvidenceSet,
    ComparisonPolicy,
) {
    let (mut before, mut after, mut old, mut new, policy) = corner_case();
    let side = line([[5.9, -2.], [6.1, -2.]]);
    before.lines.push(side.clone());
    after.lines = vec![
        line([[5.9, -2.], [5.9, -0.5]]),
        line([[5.9, 0.5], [5.9, 2.]]),
        side,
    ];
    old.objects[0].class = GeometryFeatureClass::EvaluatedMesh;
    new.objects[0] = old.objects[0].clone();
    (before, after, old, new, policy)
}

#[test]
fn unchanged_adjacent_edge_proves_the_visible_corner_of_a_shortened_projected_edge() {
    let (before, after, old, new, policy) = tabletop_corner_case();
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    let corner = query(&before, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    assert_eq!(
        comparison.resolve_point(&corner).unwrap(),
        PointOutcome::Resolved {
            point_metres: [5.9, -2.],
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Unchanged,
        }
    );

    let midpoint = query(&before, [5.9, 0.], PointSnap::Midpoint);
    assert!(matches!(
        comparison.resolve_point(&midpoint).unwrap(),
        PointOutcome::Unresolved(_)
    ));
}

#[test]
fn newly_visible_far_end_preserves_the_projected_corner_only_with_its_second_edge() {
    let (mut before, mut after, old, new, policy) = tabletop_corner_case();
    before.lines[0].ends_metres[1][1] = -0.5;
    after.lines[0] = line([[5.9, 2.], [5.9, -2.]]);
    after.lines.remove(1);
    let corner = query(&before, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    let midpoint = query(&before, [5.9, -1.25], PointSnap::Midpoint);
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    assert_eq!(
        comparison.resolve_point(&corner).unwrap(),
        PointOutcome::Resolved {
            point_metres: [5.9, -2.],
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Unchanged,
        }
    );
    assert!(matches!(
        comparison.resolve_point(&midpoint).unwrap(),
        PointOutcome::Unresolved(_)
    ));

    // Sharing only the same endpoint while continuing in the opposite
    // direction does not make an edge the continuation of the old one.
    after.lines[0].ends_metres[0][1] = -4.;
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    assert!(matches!(
        comparison.resolve_point(&corner).unwrap(),
        PointOutcome::Unresolved(_)
    ));
}

#[test]
fn stationary_projected_endpoint_survives_revealing_the_far_end() {
    let (mut before, mut after, mut old, mut new, policy) = corner_case();
    let snapped = [5.9, -1.];
    let old_far = [5.9, 0.];
    let new_far = [5.9, 0.0263];
    before.lines = vec![line([snapped, old_far])];
    old.objects[0].class = GeometryFeatureClass::EvaluatedMesh;
    new.objects[0] = old.objects[0].clone();
    let endpoint = query(&before, snapped, PointSnap::Endpoint(LineEnd::Start));
    let midpoint = query(&before, [5.9, -0.5], PointSnap::Midpoint);

    for ends in [[snapped, new_far], [new_far, snapped]] {
        after.lines = vec![line(ends)];
        let mut comparison =
            AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
        assert_eq!(
            comparison.resolve_point(&endpoint).unwrap(),
            PointOutcome::Resolved {
                point_metres: snapped,
                current_line: ComparisonLineIndex(0),
                motion: PointMotion::Unchanged,
            }
        );
        assert!(matches!(
            comparison.resolve_point(&midpoint).unwrap(),
            PointOutcome::Unresolved(_)
        ));
    }

    for strokes in [
        vec![line([[5.9, -1.25], new_far])],
        vec![line([snapped, [5.9, -0.5]])],
        vec![line([snapped, new_far]), line([snapped, [5.9, -0.5]])],
    ] {
        after.lines = strokes;
        let mut comparison =
            AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
        assert!(matches!(
            comparison.resolve_point(&endpoint).unwrap(),
            PointOutcome::Unresolved(_)
        ));
    }

    after.lines = vec![line([snapped, new_far])];
    new.objects[0].normalized_shape_digest = [22; 32];
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    assert_eq!(
        comparison.resolve_point(&endpoint).unwrap(),
        PointOutcome::Unresolved(PointRefusal::ChangedObject)
    );
}

#[test]
fn a_shortened_projected_edge_without_a_unique_continuing_neighbor_does_not_prove_a_corner() {
    let (before, mut after, old, new, policy) = tabletop_corner_case();
    let corner = query(&before, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));

    after.lines[2].ends_metres[1] = [6.0, -2.];
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    assert!(matches!(
        comparison.resolve_point(&corner).unwrap(),
        PointOutcome::Unresolved(_)
    ));

    after.lines[2] = before.lines[1].clone();
    after.lines.push(after.lines[2].clone());
    let mut comparison =
        AssociationComparison::new(&before, &after, Some(&old), Some(&new), &policy).unwrap();
    assert!(matches!(
        comparison.resolve_point(&corner).unwrap(),
        PointOutcome::Unresolved(_)
    ));
}

#[test]
fn a_projected_corner_missing_object_motion_evidence_keeps_the_conservative_fallback() {
    let (before, after, _, new, policy) = tabletop_corner_case();
    let corner = query(&before, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    let mut comparison =
        AssociationComparison::new(&before, &after, None, Some(&new), &policy).unwrap();
    assert!(matches!(
        comparison.resolve_point(&corner).unwrap(),
        PointOutcome::Unresolved(_)
    ));
}
#[test]
fn the_retained_interior_cut_point_can_follow_a_second_revision() {
    let (a, b, ea, eb, p) = cut_side_case();
    let mut comparison = AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p).unwrap();
    let q = query(&a, [5.9, -1.99998], PointSnap::Endpoint(LineEnd::Start));
    let PointOutcome::Resolved {
        point_metres,
        current_line,
        ..
    } = comparison.resolve_point(&q).unwrap()
    else {
        panic!("initial transfer to cut side failed")
    };

    let mut next = b.clone();
    next.result_id.value = "third cut".into();
    next.lines[0].ends_metres = [[6.325, -2.], [6.325, 2.]];
    let mut en = eb.clone();
    en.result_id = next.result_id.clone();
    en.objects[0].bounds_metres[0][0] = 6.325;
    en.objects[0].bounds_metres[1][0] += 0.125;
    let mut comparison = AssociationComparison::new(&b, &next, Some(&eb), Some(&en), &p).unwrap();
    let q = PointQuery {
        previous_result_id: b.result_id.clone(),
        previous_line: current_line,
        point_metres,
        snap: PointSnap::OnLine,
    };
    assert_eq!(
        comparison.resolve_point(&q).unwrap(),
        PointOutcome::Resolved {
            point_metres: [6.325, -1.99998],
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Translated,
        }
    );
}

fn section(ends: [[f64; 2]; 2]) -> ComparisonLine {
    let mut line = line(ends);
    line.role = ProjectionRole::Cut;
    line.contributors[0].kind = DerivationKind::CutIntersection;
    line
}

#[test]
fn rigid_section_follows_an_interior_end_after_consolidation() {
    let (mut a, mut b, mut ea, mut eb, p) = corner_case();
    ea.objects[0].class = GeometryFeatureClass::EvaluatedMesh;
    eb.objects[0].class = GeometryFeatureClass::EvaluatedMesh;
    a.lines = vec![section([[5.9, -1.], [5.9, 0.]])];
    b.lines = vec![section([[6.2, -2.], [6.2, 1.]])];
    let q = query(&a, [5.9, -1.], PointSnap::Endpoint(LineEnd::Start));
    let resolve = |b: &ComparisonView| {
        AssociationComparison::new(&a, b, Some(&ea), Some(&eb), &p)
            .unwrap()
            .resolve_point(&q)
            .unwrap()
    };
    assert!(matches!(
        resolve(&b),
        PointOutcome::Resolved {
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Translated,
            ..
        }
    ));

    b.lines = vec![section([[6.2, -2.], [6.2, -1.]])];
    assert!(
        matches!(resolve(&b), PointOutcome::Unresolved(_)),
        "a touching stroke on the other side cannot replace the original support"
    );

    b.lines = vec![
        section([[6.2, -2.], [6.2, 1.]]),
        section([[6.2, -1.5], [6.2, 2.]]),
    ];
    assert_eq!(
        resolve(&b),
        PointOutcome::Unresolved(PointRefusal::AmbiguousSupport)
    );
}

#[test]
fn rigid_box_corner_can_use_the_other_confirmed_cut_side() {
    let (mut a, mut b, ea, eb, p) = corner_case();
    // Move the cutting plane inside the boxes.
    for view in [&mut a, &mut b] {
        view.context.view.frame.origin_metres[2] = 0.4;
    }
    a.lines = vec![
        section([[5.9, -2.], [5.9, 2.]]),
        section([[5.9, -2.], [6.1, -2.]]),
    ];
    b.lines = vec![section([[6.2, -2.], [6.4, -2.]])];
    let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    assert!(matches!(
        AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p)
            .unwrap()
            .resolve_point(&q)
            .unwrap(),
        PointOutcome::Resolved {
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Translated,
            ..
        }
    ));
    b.lines[0].eligibility = LineEligibility::Ineligible(IneligibilityReason::UncertainSupport);
    assert!(matches!(
        AssociationComparison::new(&a, &b, Some(&ea), Some(&eb), &p)
            .unwrap()
            .resolve_point(&q)
            .unwrap(),
        PointOutcome::Unresolved(_)
    ));
}

#[test]
fn shared_cut_fragment_carries_a_proven_corner_only_with_the_original_source() {
    let (mut a, mut b, ea, eb, p) = corner_case();
    for view in [&mut a, &mut b] {
        view.context.view.frame.origin_metres[2] = 0.4;
    }
    a.lines = vec![section([[5.9, -2.], [5.9, 2.]])];
    let mut neighbour = b.objects[0].clone();
    neighbour.key.identity = Identity::Persistent(id("ifc.global-id", "neighbour"));
    let mut fragment = section([[6.2, -2.], [6.2, -1.]]);
    let mut other = fragment.contributors[0].clone();
    other.object = neighbour.key.clone();
    fragment.contributors.push(other);
    b.objects.push(neighbour);
    b.lines = vec![fragment];
    let q = query(&a, [5.9, -2.], PointSnap::Endpoint(LineEnd::Start));
    let resolve = |b: &ComparisonView| {
        AssociationComparison::new(&a, b, Some(&ea), Some(&eb), &p)
            .unwrap()
            .resolve_point(&q)
            .unwrap()
    };
    assert!(matches!(
        resolve(&b),
        PointOutcome::Resolved {
            current_line: ComparisonLineIndex(0),
            motion: PointMotion::Translated,
            ..
        }
    ));
    b.lines[0].contributors.remove(0);
    assert_eq!(
        resolve(&b),
        PointOutcome::Unresolved(PointRefusal::NoVisibleSupport)
    );
}

#[test]
fn shared_cut_fragment_accepts_rounding_between_a_proven_box_and_its_stroke() {
    let (mut a, mut b, mut ea, mut eb, p) = corner_case();
    for view in [&mut a, &mut b] {
        view.context.view.frame.origin_metres[2] = 0.4;
    }
    let y = -29.55;
    let drawn_y = f64::from((y as f32).next_down());
    assert!((drawn_y - y).abs() > p.endpoint_tolerance_metres);
    ea.objects[0].bounds_metres = [[9.71, y - 0.22, 0.], [9.93, y, 0.8]];
    eb.objects[0].bounds_metres = [[9.91, y - 0.22, 0.], [10.13, y, 0.8]];
    a.lines = vec![section([[9.71, drawn_y], [9.93, drawn_y]])];
    let mut neighbour = b.objects[0].clone();
    neighbour.key.identity = Identity::Persistent(id("ifc.global-id", "neighbour"));
    let mut fragment = section([[10.07, drawn_y], [10.13, drawn_y]]);
    let mut other = fragment.contributors[0].clone();
    other.object = neighbour.key.clone();
    fragment.contributors.push(other);
    b.objects.push(neighbour);
    b.lines = vec![fragment];
    let q = query(&a, [9.93, drawn_y], PointSnap::Endpoint(LineEnd::End));
    let resolve = |b: &ComparisonView| {
        AssociationComparison::new(&a, b, Some(&ea), Some(&eb), &p)
            .unwrap()
            .resolve_point(&q)
            .unwrap()
    };
    let outcome = resolve(&b);
    let PointOutcome::Resolved {
        current_line: ComparisonLineIndex(0),
        point_metres,
        motion: PointMotion::Translated,
    } = outcome
    else {
        panic!("rounded section corner was lost: {outcome:?}");
    };
    assert!((point_metres[0] - 10.13).abs() < 1e-9);
    assert_eq!(point_metres[1], drawn_y);
    b.lines[0].contributors.remove(0);
    assert_eq!(
        resolve(&b),
        PointOutcome::Unresolved(PointRefusal::NoVisibleSupport)
    );
}
