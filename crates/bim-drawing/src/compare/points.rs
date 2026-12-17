//! Compare individual attachment points between projection snapshots.
//!
//! The query identifies a geometric attachment regardless of which downstream
//! entity uses it. Consumers supply one query per point they want to preserve.
use super::{
    features::{transformation, Transform},
    match_lines, validate, *,
};
use crate::output::*;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointSnap {
    Endpoint(LineEnd),
    Midpoint,
    /// An exact interior attachment on a source-certified section stroke.
    OnLine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnd {
    Start,
    End,
}

/// A snap bound to a visible line in the accepted projection.
#[derive(Clone, Debug)]
pub struct PointQuery {
    pub previous_result_id: PersistentId,
    pub previous_line: ComparisonLineIndex,
    pub point_metres: [f64; 2],
    pub snap: PointSnap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointRefusal {
    MissingOccurrence,
    MissingObjectEvidence,
    ChangedObject,
    ConflictingMotion,
    IncompleteCoverage,
    AmbiguousSupport,
    UnprovenSourcePoint,
    NoVisibleSupport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointMotion {
    Unchanged,
    Translated,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PointOutcome {
    Resolved {
        point_metres: [f64; 2],
        current_line: ComparisonLineIndex,
        motion: PointMotion,
    },
    Unresolved(PointRefusal),
}

#[derive(Clone, Copy)]
enum ObjectMotion {
    Missing,
    Refused(PointRefusal),
    Proven {
        delta: [f64; 2],
        box_bounds: Option<[[f64; 3]; 2]>,
    },
}

/// A single regeneration's borrowed snapshots and lazy per-occurrence analysis.
///
/// This checks visible support for the requested snap. Acceptance of a drawing,
/// CAD entity type, persistent handles and the response to unresolved points remain
/// outside the comparison. Callers must reflect preparation or occlusion
/// uncertainty in the snapshots' eligibility and coverage.
pub struct AssociationComparison<'a> {
    previous: &'a ComparisonView,
    current: &'a ComparisonView,
    old_evidence: HashMap<&'a ObjectKey, &'a ObjectFeatureEvidence>,
    new_evidence: HashMap<&'a ObjectKey, &'a ObjectFeatureEvidence>,
    current_objects: HashMap<&'a ObjectKey, &'a ComparisonObject>,
    previous_index: HashMap<match_lines::StrokeKey, Vec<usize>>,
    current_index: HashMap<match_lines::StrokeKey, Vec<usize>>,
    shared_cuts: HashMap<match_lines::StrokeKey, Vec<usize>>,
    previous_eligibility: Vec<Option<IneligibilityReason>>,
    current_eligibility: Vec<Option<IneligibilityReason>>,
    motions: HashMap<ObjectKey, ObjectMotion>,
    tolerance: f64,
    remaining_candidates: usize,
    reliable_visibility: bool,
}

impl<'a> AssociationComparison<'a> {
    pub fn new(
        previous: &'a ComparisonView,
        current: &'a ComparisonView,
        previous_evidence: Option<&'a FeatureEvidenceSet>,
        current_evidence: Option<&'a FeatureEvidenceSet>,
        policy: &ComparisonPolicy,
    ) -> Result<Self, ComparisonFailure> {
        validate::pair_context(previous, current, policy, false)?;
        for (view, evidence) in [(previous, previous_evidence), (current, current_evidence)] {
            if let Some(evidence) = evidence {
                validate_feature_evidence(view, evidence)?;
            }
        }
        let compatible_evidence = match (previous_evidence, current_evidence) {
            (Some(a), Some(b))
                if a.producer.identity == b.producer.identity
                    && a.producer.revision == b.producer.revision =>
            {
                (Some(a), Some(b))
            }
            _ => (None, None),
        };
        let tolerance = policy.endpoint_tolerance_metres;
        Ok(Self {
            previous,
            current,
            tolerance,
            old_evidence: evidence_index(compatible_evidence.0),
            new_evidence: evidence_index(compatible_evidence.1),
            current_objects: current.objects.iter().map(|o| (&o.key, o)).collect(),
            previous_index: line_index(previous),
            current_index: line_index(current),
            shared_cuts: shared_cut_index(current),
            previous_eligibility: point_eligibility(previous, tolerance),
            current_eligibility: point_eligibility(current, tolerance),
            motions: HashMap::new(),
            remaining_candidates: policy.max_candidate_pairs,
            reliable_visibility: visibility_qualified(previous) && visibility_qualified(current),
        })
    }

    /// Cached results include objects for which no motion could be established.
    pub fn analyzed_occurrences(&self) -> usize {
        self.motions.len()
    }

    /// Resolve a point, consuming part of the shared candidate budget.
    pub fn resolve_point(&mut self, query: &PointQuery) -> Result<PointOutcome, ComparisonFailure> {
        let unresolved = |reason| Ok(PointOutcome::Unresolved(reason));
        let previous = self.previous;
        let Some(line) = previous.lines.get(query.previous_line.0) else {
            return Err(invalid_query());
        };
        if query.previous_result_id != self.previous.result_id
            || !query.point_metres.iter().all(|n| n.is_finite())
            || !contains_point(line.ends_metres, query.point_metres, self.tolerance)
        {
            return Err(invalid_query());
        }
        if !self.reliable_visibility || self.previous_eligibility[query.previous_line.0].is_some() {
            return unresolved(PointRefusal::IncompleteCoverage);
        }
        let mut common = None;
        let mut missing = false;
        let mut physical_point = true;
        let mut box_bounds_for_cut = None;
        for contributor in &line.contributors {
            match self.object_motion(&contributor.object) {
                ObjectMotion::Missing => {
                    missing = true;
                    physical_point = false;
                }
                ObjectMotion::Refused(reason) => return unresolved(reason),
                ObjectMotion::Proven { delta, box_bounds } => {
                    if common.is_some_and(|prev| distance(prev, delta) > self.tolerance) {
                        return unresolved(PointRefusal::ConflictingMotion);
                    }
                    common = Some(delta);
                    if line.contributors.len() == 1 {
                        box_bounds_for_cut = box_bounds;
                    } else {
                        physical_point &= box_bounds.is_some_and(|bounds| {
                            physical_box_point(line, query, bounds, self.tolerance)
                        });
                    }
                }
            }
        }
        let delta = common.unwrap_or([0.; 2]);
        let moved = delta != [0.; 2];
        if moved && missing {
            return unresolved(PointRefusal::MissingObjectEvidence);
        }
        let shift = |p: [f64; 2]| [p[0] + delta[0], p[1] + delta[1]];
        let predicted = shift(query.point_metres);
        let shifted = line.ends_metres.map(shift);
        // A proven single-occurrence translation can round differently at
        // either f32 evaluation position. Use a tightly bounded precision
        // allowance only while checking uniquely attributed translated support.
        let single = line.contributors.len() == 1;
        let support_tolerance = if moved && !missing && single {
            self.tolerance
                .max(translation_roundoff(line.ends_metres, shifted))
        } else {
            self.tolerance
        };
        if single {
            physical_point = box_bounds_for_cut
                .is_some_and(|bounds| physical_box_point(line, query, bounds, support_tolerance));
        }
        let section_side = box_bounds_for_cut.and_then(|bounds| {
            let z = previous.context.view.frame.origin_metres[2];
            box_section_side(line.ends_metres, bounds, z, support_tolerance)
        });
        let rigid_cut = common.is_some()
            && !missing
            && line.role == ProjectionRole::Cut
            && line.contributors.len() == 1
            && line.contributors[0].kind == DerivationKind::CutIntersection;
        let snap_position = match query.snap {
            PointSnap::Endpoint(LineEnd::Start) => line.ends_metres[0],
            PointSnap::Endpoint(LineEnd::End) => line.ends_metres[1],
            PointSnap::Midpoint => midpoint(line.ends_metres),
            PointSnap::OnLine => {
                if !rigid_cut
                    && (line.role != ProjectionRole::Cut
                        || line.contributors[0].kind != DerivationKind::CutIntersection
                        || !section_side
                            .is_some_and(|side| same_ends(side, line.ends_metres, self.tolerance)))
                {
                    return unresolved(PointRefusal::UnprovenSourcePoint);
                }
                query.point_metres
            }
        };
        // A proven physical point can lie in the interior of a merged stroke.
        if !physical_point && distance(snap_position, query.point_metres) > self.tolerance {
            return unresolved(PointRefusal::UnprovenSourcePoint);
        }
        let key = match_lines::key(line);
        let old_candidates = self
            .previous_index
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let candidates = self
            .current_index
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or_default();
        consume_budget(
            &mut self.remaining_candidates,
            old_candidates.len().saturating_add(candidates.len()),
        )?;
        // A rigid section point can remain on the same attributed contour even
        // when drawing consolidation adds or removes segment endpoints.
        let follow_cut = rigid_cut && !matches!(query.snap, PointSnap::Midpoint);
        if old_candidates
            .iter()
            .filter(|&&i| {
                let other = self.previous.lines[i].ends_metres;
                if follow_cut {
                    continuing_support(
                        other,
                        line.ends_metres,
                        query.point_metres,
                        support_tolerance,
                    )
                } else if physical_point {
                    same_support(
                        other,
                        line.ends_metres,
                        query.point_metres,
                        support_tolerance,
                    )
                } else {
                    same_ends(other, line.ends_metres, support_tolerance)
                }
            })
            .take(2)
            .count()
            != 1
        {
            return unresolved(PointRefusal::AmbiguousSupport);
        }
        let mut matching = candidates.iter().copied().filter(|&i| {
            let other = self.current.lines[i].ends_metres;
            if follow_cut {
                continuing_support(other, shifted, predicted, support_tolerance)
            } else if physical_point {
                same_support(other, shifted, predicted, support_tolerance)
            } else {
                same_ends(other, shifted, support_tolerance)
            }
        });
        let Some(i) = matching.next() else {
            // Distinguish an edge that still crosses the point from a moved/hidden edge.
            let reason = if !physical_point
                && candidates.iter().copied().any(|i| {
                    same_support(
                        self.current.lines[i].ends_metres,
                        shifted,
                        predicted,
                        self.tolerance,
                    )
                }) {
                PointRefusal::UnprovenSourcePoint
            } else if missing {
                PointRefusal::MissingObjectEvidence
            } else {
                PointRefusal::NoVisibleSupport
            };
            if line.role == ProjectionRole::Projected
                && line.contributors.len() == 1
                && matches!(query.snap, PointSnap::Endpoint(_))
                && common.is_some()
            {
                if !moved {
                    if let Some(i) =
                        self.extended_stationary_endpoint(&key, line.ends_metres, snap_position)?
                    {
                        return resolved(i, predicted, false);
                    }
                }
                // A corner can also survive clipping with a second
                // independent edge from the same source occurrence.
                if let Some(i) = self.confirmed_projected_corner(
                    &key,
                    line.ends_metres,
                    query.point_metres,
                    delta,
                    support_tolerance,
                )? {
                    let point = if support_tolerance > self.tolerance {
                        let [a, b] = self.current.lines[i].ends_metres;
                        if distance(predicted, a) <= distance(predicted, b) {
                            a
                        } else {
                            b
                        }
                    } else {
                        predicted
                    };
                    return resolved(i, point, moved);
                }
                if let Some(side) = section_side {
                    match self.corresponding_cut_side(line, side, delta)? {
                        Ok(Some(i)) => return resolved(i, predicted, moved),
                        Err(refusal) => return unresolved(refusal),
                        Ok(None) => {}
                    }
                }
            }
            // A proven physical section corner can also be anchored to its
            // other side if the requested side now shares drawing attribution.
            if follow_cut && physical_point && matches!(query.snap, PointSnap::Endpoint(_)) {
                if let Some(i) =
                    self.continuing_cut_corner(&key, line.ends_metres, query.point_metres, delta)
                {
                    return resolved(i, predicted, moved);
                }
                if let Some(side) = section_side {
                    match self.shared_box_side(
                        &key,
                        shifted,
                        side.map(shift),
                        predicted,
                        support_tolerance,
                    )? {
                        Ok(Some(i)) => {
                            let point =
                                closest_on_support(self.current.lines[i].ends_metres, predicted);
                            return resolved(i, point, moved);
                        }
                        Err(refusal) => return unresolved(refusal),
                        Ok(None) => {}
                    }
                }
            }
            return unresolved(reason);
        };
        if matching.next().is_some() {
            return unresolved(PointRefusal::AmbiguousSupport);
        }
        if self.current_eligibility[i].is_some() {
            return unresolved(PointRefusal::IncompleteCoverage);
        }
        let point = if support_tolerance > self.tolerance {
            let current = self.current.lines[i].ends_metres;
            if distance(current[0], current[1]).min(distance(shifted[0], shifted[1]))
                <= 2. * support_tolerance
            {
                return unresolved(PointRefusal::AmbiguousSupport);
            }
            // A physical source point can survive on a shorter or longer
            // visible stroke. Its anchor must not move to that stroke's
            // unrelated midpoint or endpoint.
            let full_stroke = same_ends(current, shifted, support_tolerance);
            match (line.role, query.snap, full_stroke) {
                (_, PointSnap::Midpoint, true) => midpoint(current),
                (ProjectionRole::Projected, PointSnap::Endpoint(_), true) => {
                    if distance(predicted, current[0]) <= distance(predicted, current[1]) {
                        current[0]
                    } else {
                        current[1]
                    }
                }
                _ => closest_on_support(current, predicted),
            }
        } else {
            predicted
        };
        resolved(i, point, moved)
    }

    fn shared_box_side(
        &mut self,
        key: &match_lines::StrokeKey,
        shifted: [[f64; 2]; 2],
        full_side: [[f64; 2]; 2],
        point: [f64; 2],
        tolerance: f64,
    ) -> Result<Result<Option<usize>, PointRefusal>, ComparisonFailure> {
        let Some(candidates) = self.shared_cuts.get(key) else {
            return Ok(Ok(None));
        };
        consume_budget(&mut self.remaining_candidates, candidates.len())?;
        let support = unique_index(candidates.iter().copied().filter(|&i| {
            let ends = self.current.lines[i].ends_metres;
            continuing_support(ends, shifted, point, tolerance)
                && ends
                    .iter()
                    .all(|&end| contains_point(full_side, end, tolerance))
        }));
        Ok(match support {
            Ok(Some(i)) if self.current_eligibility[i].is_some() => {
                Err(PointRefusal::IncompleteCoverage)
            }
            other => other,
        })
    }

    fn continuing_cut_corner(
        &self,
        key: &match_lines::StrokeKey,
        original: [[f64; 2]; 2],
        point: [f64; 2],
        delta: [f64; 2],
    ) -> Option<usize> {
        let old = &self.previous_index[key];
        let tolerance = self.tolerance;
        let witness = unique_index(old.iter().copied().filter(|&i| {
            let ends = self.previous.lines[i].ends_metres;
            perpendicular(original, ends) && ends.iter().any(|&p| distance(p, point) <= tolerance)
        }));
        let Ok(Some(witness)) = witness else {
            return None;
        };
        if self.previous_eligibility[witness].is_some() {
            return None;
        }
        let shift = |p: [f64; 2]| [p[0] + delta[0], p[1] + delta[1]];
        let expected = self.previous.lines[witness].ends_metres.map(shift);
        let point = shift(point);
        let current = self
            .current_index
            .get(key)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let support = unique_index(current.iter().copied().filter(|&i| {
            continuing_support(
                self.current.lines[i].ends_metres,
                expected,
                point,
                tolerance,
            )
        }));
        match support {
            Ok(Some(i)) if self.current_eligibility[i].is_none() => Some(i),
            _ => None,
        }
    }

    fn corresponding_cut_side(
        &mut self,
        original: &ComparisonLine,
        old_side: [[f64; 2]; 2],
        delta: [f64; 2],
    ) -> Result<Result<Option<usize>, PointRefusal>, ComparisonFailure> {
        let Some(key) = match_lines::equivalent_cut_key(original) else {
            return Ok(Ok(None));
        };
        let old = self
            .previous_index
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let current = self
            .current_index
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or_default();
        consume_budget(
            &mut self.remaining_candidates,
            old.len().saturating_add(current.len()),
        )?;
        let old_match = unique_equal_stroke(&self.previous.lines, old, old_side, self.tolerance);
        let current_side = old_side.map(|p| [p[0] + delta[0], p[1] + delta[1]]);
        let current_match =
            unique_equal_stroke(&self.current.lines, current, current_side, self.tolerance);
        Ok(match (old_match, current_match) {
            (Ok(Some(a)), Ok(Some(b))) => {
                if self.previous_eligibility[a].is_none() && self.current_eligibility[b].is_none() {
                    Ok(Some(b))
                } else {
                    Err(PointRefusal::IncompleteCoverage)
                }
            }
            (Err(reason), _) | (_, Err(reason)) => Err(reason),
            _ => Ok(None),
        })
    }

    /// Keep a snap on the very same visible endpoint when only the far end
    /// reveals more of an unchanged, uniquely attributed stroke.
    fn extended_stationary_endpoint(
        &mut self,
        key: &match_lines::StrokeKey,
        original: [[f64; 2]; 2],
        endpoint: [f64; 2],
    ) -> Result<Option<usize>, ComparisonFailure> {
        let old = &self.previous_index[key];
        let new = self
            .current_index
            .get(key)
            .map(Vec::as_slice)
            .unwrap_or_default();
        consume_budget(
            &mut self.remaining_candidates,
            old.len().saturating_add(new.len()),
        )?;
        let tolerance = self.tolerance;
        let supports = |view: &ComparisonView, i: usize| {
            continuing_support(view.lines[i].ends_metres, original, endpoint, tolerance)
        };
        if !matches!(
            unique_index(old.iter().copied().filter(|&i| supports(self.previous, i))),
            Ok(Some(_))
        ) {
            return Ok(None);
        }
        let Ok(Some(i)) = unique_index(new.iter().copied().filter(|&i| supports(self.current, i)))
        else {
            return Ok(None);
        };
        let ends = self.current.lines[i].ends_metres;
        Ok((self.current_eligibility[i].is_none()
            && ends.contains(&endpoint)
            && original
                .iter()
                .all(|&end| contains_point(ends, end, tolerance)))
        .then_some(i))
    }

    /// Confirm a surviving rectangular corner by a continuing second edge
    /// from the same supported source. The far end may be clipped or revealed.
    fn confirmed_projected_corner(
        &mut self,
        key: &match_lines::StrokeKey,
        original: [[f64; 2]; 2],
        point: [f64; 2],
        delta: [f64; 2],
        tolerance: f64,
    ) -> Result<Option<usize>, ComparisonFailure> {
        let old = self
            .previous_index
            .get(key)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let current = self
            .current_index
            .get(key)
            .map(Vec::as_slice)
            .unwrap_or_default();
        consume_budget(
            &mut self.remaining_candidates,
            old.len().saturating_add(current.len().saturating_mul(2)),
        )?;
        let witness = unique_index(old.iter().copied().filter(|&i| {
            let ends = self.previous.lines[i].ends_metres;
            ends.iter().any(|&p| distance(p, point) <= tolerance) && perpendicular(original, ends)
        }));
        let Ok(Some(witness)) = witness else {
            return Ok(None);
        };
        if self.previous_eligibility[witness].is_some() {
            return Ok(None);
        }
        let shift = |p: [f64; 2]| [p[0] + delta[0], p[1] + delta[1]];
        let expected_witness = self.previous.lines[witness].ends_metres.map(shift);
        let Ok(Some(witness)) =
            unique_equal_stroke(&self.current.lines, current, expected_witness, tolerance)
        else {
            return Ok(None);
        };
        if self.current_eligibility[witness].is_some() {
            return Ok(None);
        }
        let point = shift(point);
        let original = original.map(shift);
        let support = unique_index(current.iter().copied().filter(|&i| {
            let ends = self.current.lines[i].ends_metres;
            ends.iter().any(|&p| distance(p, point) <= tolerance)
                && continuing_support(ends, original, point, tolerance)
        }));
        let Ok(Some(support)) = support else {
            return Ok(None);
        };
        Ok(self.current_eligibility[support]
            .is_none()
            .then_some(support))
    }

    fn object_motion(&mut self, key: &ObjectKey) -> ObjectMotion {
        *self.motions.entry(key.clone()).or_insert_with(|| {
            if !self.current_objects.contains_key(key) {
                return ObjectMotion::Refused(PointRefusal::MissingOccurrence);
            }
            let (Some(a), Some(b)) = (self.old_evidence.get(key), self.new_evidence.get(key))
            else {
                return ObjectMotion::Missing;
            };
            let delta = match transformation(a, b) {
                Transform::Translation(delta) => delta,
                Transform::Unchanged => [0.; 2],
                _ => return ObjectMotion::Refused(PointRefusal::ChangedObject),
            };
            let box_bounds =
                (matches!(a.class, GeometryFeatureClass::CompleteAxisAlignedBox { .. })
                    && a.class == b.class
                    && (0..3).all(|axis| {
                        let d = if axis < 2 { delta[axis] } else { 0. };
                        (b.bounds_metres[1][axis] - a.bounds_metres[1][axis] - d).abs()
                            <= self.tolerance
                    }))
                .then_some(a.bounds_metres);
            ObjectMotion::Proven { delta, box_bounds }
        })
    }
}

fn resolved(
    index: usize,
    point_metres: [f64; 2],
    moved: bool,
) -> Result<PointOutcome, ComparisonFailure> {
    Ok(PointOutcome::Resolved {
        point_metres,
        current_line: ComparisonLineIndex(index),
        motion: if moved {
            PointMotion::Translated
        } else {
            PointMotion::Unchanged
        },
    })
}

fn consume_budget(remaining: &mut usize, candidates: usize) -> Result<(), ComparisonFailure> {
    *remaining = remaining.checked_sub(candidates).ok_or_else(|| {
        validate::fail(
            ComparisonErrorCode::ResourceLimit,
            None,
            "Point comparison candidate budget exhausted",
        )
    })?;
    Ok(())
}

fn unique_index(mut matches: impl Iterator<Item = usize>) -> Result<Option<usize>, PointRefusal> {
    let result = matches.next();
    if matches.next().is_some() {
        return Err(PointRefusal::AmbiguousSupport);
    }
    Ok(result)
}

fn unique_equal_stroke(
    lines: &[ComparisonLine],
    candidates: &[usize],
    endpoints: [[f64; 2]; 2],
    tolerance: f64,
) -> Result<Option<usize>, PointRefusal> {
    unique_index(
        candidates
            .iter()
            .copied()
            .filter(|&i| same_ends(lines[i].ends_metres, endpoints, tolerance)),
    )
}

fn box_section_side(
    stroke: [[f64; 2]; 2],
    bounds: [[f64; 3]; 2],
    cut: f64,
    tolerance: f64,
) -> Option<[[f64; 2]; 2]> {
    if cut <= bounds[0][2] + tolerance || cut >= bounds[1][2] - tolerance {
        return None;
    }
    let mut matching_side = None;
    for axis in 0..2 {
        for bound in bounds {
            let mut side = bounds.map(|p| [p[0], p[1]]);
            for end in &mut side {
                end[axis] = bound[axis];
            }
            if stroke.iter().all(|&p| contains_point(side, p, tolerance)) {
                if matching_side.is_some() {
                    return None;
                }
                matching_side = Some(side);
            }
        }
    }
    matching_side
}

fn perpendicular(a: [[f64; 2]; 2], b: [[f64; 2]; 2]) -> bool {
    let unit = |[a, b]: [[f64; 2]; 2]| {
        let x = b[0] - a[0];
        let y = b[1] - a[1];
        let length = x.hypot(y);
        [x / length, y / length]
    };
    let a = unit(a);
    let b = unit(b);
    (a[0] * b[0] + a[1] * b[1]).abs() <= 1e-6
}

fn evidence_index(
    evidence: Option<&FeatureEvidenceSet>,
) -> HashMap<&ObjectKey, &ObjectFeatureEvidence> {
    evidence
        .into_iter()
        .flat_map(|e| &e.objects)
        .map(|o| (&o.object, o))
        .collect()
}

fn line_index(view: &ComparisonView) -> HashMap<match_lines::StrokeKey, Vec<usize>> {
    let mut result = HashMap::<_, Vec<usize>>::new();
    for (index, line) in view.lines.iter().enumerate() {
        result
            .entry(match_lines::key(line))
            .or_default()
            .push(index);
    }
    result
}

fn shared_cut_index(view: &ComparisonView) -> HashMap<match_lines::StrokeKey, Vec<usize>> {
    let mut result = HashMap::<_, Vec<usize>>::new();
    for (index, line) in view.lines.iter().enumerate() {
        if line.role != ProjectionRole::Cut || line.contributors.len() < 2 {
            continue;
        }
        for source in &line.contributors {
            let indices = result
                .entry(match_lines::cut_contributor_key(source))
                .or_default();
            if indices.last() != Some(&index) {
                indices.push(index);
            }
        }
    }
    result
}

fn visibility_qualified(view: &ComparisonView) -> bool {
    if view.preparation != PreparationQualification::Qualified
        || view
            .objects
            .iter()
            .any(|o| o.occlusion == WorkStatus::Incomplete)
    {
        return false;
    }
    view.completion == Completion::Complete
        || (view.context.generation.semantics.identity.scheme == "bim-drawing"
            && view.context.generation.semantics.identity.value == "downward-plan"
            && view.context.generation.semantics.revision == "4"
            && view
                .objects
                .iter()
                .any(|o| o.projection == WorkStatus::Incomplete)
            && view.objects.iter().all(|o| o.cut != WorkStatus::Incomplete))
}

fn point_eligibility(view: &ComparisonView, tolerance: f64) -> Vec<Option<IneligibilityReason>> {
    let mut values = match_lines::eligibility(view, tolerance);
    if view.completion == Completion::Partial {
        let incomplete = view
            .objects
            .iter()
            .filter(|o| o.projection == WorkStatus::Incomplete)
            .map(|o| &o.key)
            .collect::<std::collections::HashSet<_>>();
        for (line, reason) in view.lines.iter().zip(&mut values) {
            if line
                .contributors
                .iter()
                .any(|c| incomplete.contains(&c.object))
            {
                *reason = Some(IneligibilityReason::IncompleteCoverage);
            }
        }
    }
    values
}

fn invalid_query() -> ComparisonFailure {
    validate::fail(
        ComparisonErrorCode::InvalidBinding,
        Some(ComparisonSide::Previous),
        "Point query does not bind to its old snapshot and stroke",
    )
}

fn midpoint([a, b]: [[f64; 2]; 2]) -> [f64; 2] {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn translation_roundoff(old: [[f64; 2]; 2], shifted: [[f64; 2]; 2]) -> f64 {
    let axis_ulp = |axis: usize| {
        let magnitude = old
            .into_iter()
            .chain(shifted)
            .map(|p| f64::abs(p[axis]))
            .fold(0., f64::max) as f32;
        if !magnitude.is_finite() {
            return f64::INFINITY;
        }
        f64::from(magnitude.next_up() - magnitude)
    };
    let roundoff = axis_ulp(0).hypot(axis_ulp(1));
    if roundoff <= 0.000025 {
        roundoff
    } else {
        0.
    }
}

fn closest_on_support([a, b]: [[f64; 2]; 2], point: [f64; 2]) -> [f64; 2] {
    let (along, _, length) = support_parameters([a, b], point);
    let t = (along / length).clamp(0., 1.);
    std::array::from_fn(|axis| a[axis] + t * (b[axis] - a[axis]))
}

fn same_ends(a: [[f64; 2]; 2], b: [[f64; 2]; 2], tolerance: f64) -> bool {
    [b, [b[1], b[0]]]
        .into_iter()
        .any(|b| (0..2).all(|i| distance(a[i], b[i]) <= tolerance))
}

fn support_parameters([a, b]: [[f64; 2]; 2], p: [f64; 2]) -> (f64, f64, f64) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let length = dx.hypot(dy);
    let u = [dx / length, dy / length];
    let x = p[0] - a[0];
    let y = p[1] - a[1];
    (x * u[0] + y * u[1], (x * u[1] - y * u[0]).abs(), length)
}

fn contains_point(line: [[f64; 2]; 2], p: [f64; 2], tolerance: f64) -> bool {
    let (t, d, length) = support_parameters(line, p);
    d <= tolerance && t >= -tolerance && t <= length + tolerance
}

fn same_support(
    candidate: [[f64; 2]; 2],
    reference: [[f64; 2]; 2],
    p: [f64; 2],
    tolerance: f64,
) -> bool {
    contains_point(candidate, p, tolerance)
        && candidate
            .into_iter()
            .all(|end| support_parameters(reference, end).1 <= tolerance)
}

fn continuing_support(
    candidate: [[f64; 2]; 2],
    reference: [[f64; 2]; 2],
    point: [f64; 2],
    tolerance: f64,
) -> bool {
    if !same_support(candidate, reference, point, tolerance) {
        return false;
    }
    let (a, _, length) = support_parameters(reference, candidate[0]);
    let (b, _, _) = support_parameters(reference, candidate[1]);
    a.max(b).min(length) - a.min(b).max(0.) > tolerance
}

fn physical_box_point(
    line: &ComparisonLine,
    query: &PointQuery,
    bounds: [[f64; 3]; 2],
    tolerance: f64,
) -> bool {
    let p = query.point_metres;
    (0..2).any(|axis| {
        let along = 1 - axis;
        let on_side = (0..2).any(|i| {
            line.ends_metres
                .iter()
                .all(|end| (end[axis] - bounds[i][axis]).abs() <= tolerance)
        });
        let matches_feature = match query.snap {
            PointSnap::Endpoint(_) => {
                (0..2).any(|i| (p[along] - bounds[i][along]).abs() <= tolerance)
            }
            PointSnap::Midpoint => {
                let middle = (bounds[0][along] + bounds[1][along]) * 0.5;
                (p[along] - middle).abs() <= tolerance
            }
            PointSnap::OnLine => false,
        };
        on_side && matches_feature
    })
}
