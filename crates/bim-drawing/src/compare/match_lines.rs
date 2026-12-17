use super::*;
use crate::output::*;
use std::collections::{HashMap, HashSet};

type IdKey = (String, String);
type IdentityKey = (u8, String, String);
fn id(p: &PersistentId) -> IdKey {
    (p.scheme.clone(), p.value.clone())
}
fn identity(p: &Identity) -> IdentityKey {
    match p {
        Identity::Persistent(p) => (0, p.scheme.clone(), p.value.clone()),
        Identity::SnapshotLocal(p) => (1, String::new(), p.clone()),
    }
}
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct ContributorKey {
    source: IdKey,
    object: IdentityKey,
    part: Option<IdentityKey>,
    material: Option<(IdKey, IdentityKey)>,
    kind: u8,
}
#[derive(PartialEq, Eq, Hash)]
pub(super) struct StrokeKey {
    role: u8,
    contributors: Vec<ContributorKey>,
}

pub(super) fn key(line: &ComparisonLine) -> StrokeKey {
    stroke_key(line.role, &line.contributors)
}

/// The same unique source occurrence, part and material, as a cut intersection.
pub(super) fn equivalent_cut_key(line: &ComparisonLine) -> Option<StrokeKey> {
    let [source] = line.contributors.as_slice() else {
        return None;
    };
    let mut source = source.clone();
    source.kind = DerivationKind::CutIntersection;
    Some(stroke_key(ProjectionRole::Cut, &[source]))
}

pub(super) fn cut_contributor_key(source: &ComparisonContributor) -> StrokeKey {
    stroke_key(ProjectionRole::Cut, std::slice::from_ref(source))
}

fn stroke_key(role: ProjectionRole, contributors: &[ComparisonContributor]) -> StrokeKey {
    let mut contributors: Vec<_> = contributors
        .iter()
        .map(|c| ContributorKey {
            source: id(&c.object.source),
            object: identity(&c.object.identity),
            part: c.part.as_ref().map(identity),
            material: c
                .material
                .as_ref()
                .map(|m| (id(&m.source), identity(&m.identity))),
            kind: match c.kind {
                DerivationKind::CutIntersection => 0,
                DerivationKind::BoundaryEdge => 1,
                DerivationKind::CreaseEdge => 2,
                DerivationKind::LegacyFeatureEdge => 3,
                DerivationKind::SilhouetteEdge => 4,
            },
        })
        .collect();
    contributors.sort_unstable();
    contributors.dedup();
    StrokeKey {
        role: match role {
            ProjectionRole::Cut => 0,
            ProjectionRole::Projected => 1,
        },
        contributors,
    }
}

fn local(i: &Identity) -> bool {
    matches!(i, Identity::SnapshotLocal(_))
}
pub(super) fn eligibility(v: &ComparisonView, tolerance: f64) -> Vec<Option<IneligibilityReason>> {
    let objects: HashMap<_, _> = v.objects.iter().map(|o| (&o.key, o)).collect();
    v.lines
        .iter()
        .map(|line| {
            if let LineEligibility::Ineligible(reason) = line.eligibility {
                return Some(reason);
            }
            let [a, b] = line.ends_metres;
            if (b[0] - a[0]).hypot(b[1] - a[1]) <= 2. * tolerance {
                return Some(IneligibilityReason::IndistinguishableEndpoints);
            }
            for c in &line.contributors {
                let o = objects[&c.object];
                if let LineEligibility::Ineligible(reason) = o.eligibility {
                    return Some(reason);
                }
                if local(&c.object.identity)
                    || c.part.as_ref().is_some_and(local)
                    || c.material.as_ref().is_some_and(|m| local(&m.identity))
                {
                    return Some(IneligibilityReason::SnapshotLocalIdentity);
                }
                let status = match line.role {
                    ProjectionRole::Cut => o.cut,
                    ProjectionRole::Projected => o.projection,
                };
                if status != WorkStatus::Complete || o.occlusion == WorkStatus::Incomplete {
                    return Some(IneligibilityReason::IncompleteCoverage);
                }
            }
            None
        })
        .collect()
}

fn errors(
    old: &ComparisonLine,
    new: &ComparisonLine,
    tolerance: f64,
) -> Option<(EndpointOrientation, [f64; 2])> {
    for (orientation, ends) in [
        (EndpointOrientation::Preserved, new.ends_metres),
        (
            EndpointOrientation::Reversed,
            [new.ends_metres[1], new.ends_metres[0]],
        ),
    ] {
        let distances = std::array::from_fn(|i| {
            (old.ends_metres[i][0] - ends[i][0]).hypot(old.ends_metres[i][1] - ends[i][1])
        });
        if distances.iter().all(|d| *d <= tolerance) {
            return Some((orientation, distances));
        }
    }
    None
}

fn changed_presentation(a: &ComparisonLine, b: &ComparisonLine) -> bool {
    a.presentation != b.presentation
        || a.contributors.iter().collect::<HashSet<_>>()
            != b.contributors.iter().collect::<HashSet<_>>()
}

fn coordinate(lines: &[ComparisonLine], oriented: usize, axis: usize) -> f64 {
    lines[oriented / 2].ends_metres[(axis / 2) ^ (oriented % 2)][axis % 2]
}

pub(super) fn compare(
    previous: &ComparisonView,
    current: &ComparisonView,
    policy: &ComparisonPolicy,
) -> Result<CorrespondenceReport, ComparisonFailure> {
    let tolerance = policy.endpoint_tolerance_metres;
    let old_eligibility = eligibility(previous, tolerance);
    let new_eligibility = eligibility(current, tolerance);
    // Index all four endpoint coordinates, in both orientations. Choose the
    // narrowest coordinate window per query: vertical runs and shared first
    // points must not force a quadratic scan. Exact residuals still decide.
    let mut index: HashMap<StrokeKey, [Vec<usize>; 4]> = HashMap::new();
    for (i, line) in current
        .lines
        .iter()
        .enumerate()
        .filter(|(i, _)| new_eligibility[*i].is_none())
    {
        let bucket = index.entry(key(line)).or_default();
        for axis in bucket {
            axis.extend([i * 2, i * 2 + 1]);
        }
    }
    for bucket in index.values_mut() {
        for (axis, sorted) in bucket.iter_mut().enumerate() {
            sorted.sort_unstable_by(|a, b| {
                coordinate(&current.lines, *a, axis)
                    .total_cmp(&coordinate(&current.lines, *b, axis))
                    .then(a.cmp(b))
            });
        }
    }
    let mut old_degree = vec![0usize; previous.lines.len()];
    let mut new_degree = vec![0usize; current.lines.len()];
    let mut first: Vec<Option<UnchangedLineMatch>> = vec![None; previous.lines.len()];
    let mut candidate_pairs = 0;
    for (i, line) in previous
        .lines
        .iter()
        .enumerate()
        .filter(|(i, _)| old_eligibility[*i].is_none())
    {
        let Some(bucket) = index.get(&key(line)) else {
            continue;
        };
        // Difference predicates avoid rounding a coordinate +/- tolerance bound
        // inward. Their subtraction agrees with the exact residual check.
        let (axis, start, end) = (0..4)
            .map(|axis| {
                let x = line.ends_metres[axis / 2][axis % 2];
                let sorted = &bucket[axis];
                let start = sorted.partition_point(|id| {
                    let p = coordinate(&current.lines, *id, axis);
                    p < x && x - p > tolerance
                });
                let end = sorted.partition_point(|id| {
                    let p = coordinate(&current.lines, *id, axis);
                    p <= x || p - x <= tolerance
                });
                (axis, start, end)
            })
            .min_by_key(|(_, start, end)| end - start)
            .unwrap();
        let mut seen = HashSet::new();
        for &oriented in &bucket[axis][start..end] {
            let j = oriented / 2;
            if !seen.insert(j) {
                continue;
            }
            candidate_pairs += 1;
            if candidate_pairs > policy.max_candidate_pairs {
                return Err(validate::fail(
                    ComparisonErrorCode::ResourceLimit,
                    None,
                    "Candidate-pair budget exhausted; no partial correspondence report",
                ));
            }
            let Some((orientation, endpoint_errors_metres)) =
                errors(line, &current.lines[j], tolerance)
            else {
                continue;
            };
            old_degree[i] += 1;
            new_degree[j] += 1;
            first[i] = Some(UnchangedLineMatch {
                previous: ComparisonLineIndex(i),
                current: ComparisonLineIndex(j),
                orientation,
                endpoint_errors_metres,
                presentation_changed: changed_presentation(line, &current.lines[j]),
            });
        }
    }
    let mut matches = Vec::new();
    let mut old_matched = vec![false; previous.lines.len()];
    let mut new_matched = vec![false; current.lines.len()];
    for (i, candidate) in first.into_iter().enumerate() {
        if let Some(candidate) = candidate {
            let j = candidate.current.0;
            if old_degree[i] == 1 && new_degree[j] == 1 {
                old_matched[i] = true;
                new_matched[j] = true;
                matches.push(candidate);
            }
        }
    }
    let unmatched =
        |matched: Vec<bool>, degree: Vec<usize>, eligibility: Vec<Option<IneligibilityReason>>| {
            matched
                .into_iter()
                .enumerate()
                .filter_map(|(i, matched)| {
                    if matched {
                        return None;
                    }
                    let reason = match eligibility[i] {
                        Some(r) => UnmatchedReason::Ineligible(r),
                        None if degree[i] > 0 => UnmatchedReason::Ambiguous,
                        None => UnmatchedReason::NoUnchangedCandidate,
                    };
                    Some(UnmatchedLine {
                        line: ComparisonLineIndex(i),
                        reason,
                    })
                })
                .collect()
        };
    Ok(CorrespondenceReport {
        previous_result_id: previous.result_id.clone(),
        current_result_id: current.result_id.clone(),
        policy: policy.identity.clone(),
        matches,
        previous_unmatched: unmatched(old_matched, old_degree, old_eligibility),
        current_unmatched: unmatched(new_matched, new_degree, new_eligibility),
        candidate_pairs,
    })
}
