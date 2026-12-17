//! Optional producer-certified source geometry. These are geometric proofs,
//! not persistent CAD handles or a general deformation/nearest-line matcher.
use super::*;
use crate::output::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeometryFeatureClass {
    EvaluatedMesh,
    /// The producer verified the ENTIRE evaluated object is one closed,
    /// consistently oriented axis-aligned rectangular prism, without openings.
    CompleteAxisAlignedBox {
        outward: bool,
    },
}

#[derive(Clone, Debug)]
pub struct ObjectFeatureEvidence {
    pub object: ObjectKey,
    pub bounds_metres: [[f64; 3]; 2],
    /// Source placement rotation, independent of tessellation and world offset.
    pub source_orientation: [[f64; 3]; 3],
    /// Producer-defined digest of the complete translation-normalized 3D mesh.
    /// Matching producers use the same canonical geometry, including winding.
    /// The digest can include proof of the local arrangement of a compound body.
    pub normalized_shape_digest: [u8; 32],
    pub class: GeometryFeatureClass,
}

#[derive(Clone, Debug)]
pub struct FeatureEvidenceSet {
    pub contract_version: u32,
    pub result_id: PersistentId,
    pub producer: RevisionedId,
    pub objects: Vec<ObjectFeatureEvidence>,
}

impl FeatureEvidenceSet {
    /// Use a different producer identity/revision when canonicalization changes.
    pub fn new(result_id: PersistentId, objects: Vec<ObjectFeatureEvidence>) -> Self {
        Self {
            contract_version: 1,
            result_id,
            producer: RevisionedId {
                identity: PersistentId {
                    scheme: "bim-drawing.feature-evidence".into(),
                    value: "evaluated-triangles-micrometre".into(),
                },
                revision: "1".into(),
            },
            objects,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FeatureMatchKind {
    Unchanged,
    Translation,
    BoxFaceDeformation,
}

#[derive(Clone, Debug)]
pub struct FeatureLineMatch {
    pub previous: ComparisonLineIndex,
    pub current: ComparisonLineIndex,
    pub orientation: EndpointOrientation,
    /// Residual AFTER the certified source transformation, not displacement.
    pub endpoint_errors_metres: [f64; 2],
    pub presentation_changed: bool,
    pub kind: FeatureMatchKind,
}

#[derive(Clone, Debug)]
pub struct FeatureCorrespondenceReport {
    pub previous_result_id: PersistentId,
    pub current_result_id: PersistentId,
    pub policy: RevisionedId,
    pub matches: Vec<FeatureLineMatch>,
    pub previous_unmatched: Vec<UnmatchedLine>,
    pub current_unmatched: Vec<UnmatchedLine>,
    pub candidate_pairs: usize,
}

/// Validate the binding and structural limits of optional persisted evidence.
/// This cannot certify a dishonest producer's geometric assertions.
pub fn validate_feature_evidence(
    view: &ComparisonView,
    evidence: &FeatureEvidenceSet,
) -> Result<(), ComparisonFailure> {
    let bad = |message| validate::fail(ComparisonErrorCode::InvalidBinding, None, message);
    if evidence.contract_version != 1 || evidence.result_id != view.result_id {
        return Err(bad("Feature evidence contract/result binding mismatch"));
    }
    if evidence.producer.identity.scheme.trim().is_empty()
        || evidence.producer.identity.value.trim().is_empty()
        || evidence.producer.revision.trim().is_empty()
        || evidence.objects.len() > view.objects.len()
    {
        return Err(bad("Invalid feature evidence producer or size"));
    }
    let objects: HashSet<_> = view.objects.iter().map(|o| &o.key).collect();
    let mut seen = HashSet::new();
    for e in &evidence.objects {
        if !objects.contains(&e.object)
            || !seen.insert(&e.object)
            || !matches!(e.object.identity, Identity::Persistent(_))
            || e.normalized_shape_digest == [0; 32]
        {
            return Err(bad("Invalid/duplicate source feature binding"));
        }
        for axis in 0..3 {
            if !e.bounds_metres[0][axis].is_finite()
                || !e.bounds_metres[1][axis].is_finite()
                || e.bounds_metres[1][axis] <= e.bounds_metres[0][axis]
            {
                return Err(bad("Invalid complete object bounds"));
            }
        }
        for i in 0..3 {
            for j in 0..3 {
                let dot: f64 = (0..3)
                    .map(|k| e.source_orientation[i][k] * e.source_orientation[j][k])
                    .sum();
                let expected = if i == j { 1. } else { 0. };
                if !dot.is_finite() || (dot - expected).abs() > 1e-9 {
                    return Err(bad("Source orientation must be finite and orthonormal"));
                }
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) enum Transform<'a> {
    Unchanged,
    Refuse,
    Translation([f64; 2]),
    Box(&'a ObjectFeatureEvidence, &'a ObjectFeatureEvidence),
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6
}

pub(super) fn transformation<'a>(
    a: &'a ObjectFeatureEvidence,
    b: &'a ObjectFeatureEvidence,
) -> Transform<'a> {
    if a.source_orientation != b.source_orientation
        || !(0..2).all(|end| near(a.bounds_metres[end][2], b.bounds_metres[end][2]))
    {
        return Transform::Refuse;
    }
    if a.normalized_shape_digest == b.normalized_shape_digest
        && (0..3).all(|i| {
            near(
                a.bounds_metres[1][i] - a.bounds_metres[0][i],
                b.bounds_metres[1][i] - b.bounds_metres[0][i],
            )
        })
    {
        let delta = std::array::from_fn(|i| b.bounds_metres[0][i] - a.bounds_metres[0][i]);
        return if delta == [0., 0.] {
            Transform::Unchanged
        } else {
            Transform::Translation(delta)
        };
    }
    if matches!(a.class, GeometryFeatureClass::CompleteAxisAlignedBox { .. }) && a.class == b.class
    {
        Transform::Box(a, b)
    } else {
        Transform::Refuse
    }
}

fn box_ends(
    ends: [[f64; 2]; 2],
    a: &ObjectFeatureEvidence,
    b: &ObjectFeatureEvidence,
) -> Option<[[f64; 2]; 2]> {
    let mut corners = [[0usize; 2]; 2];
    for end in 0..2 {
        for axis in 0..2 {
            corners[end][axis] = if near(ends[end][axis], a.bounds_metres[0][axis]) {
                0
            } else if near(ends[end][axis], a.bounds_metres[1][axis]) {
                1
            } else {
                return None;
            };
        }
    }
    // Exactly one coordinate differs: a full perimeter side, never a diagonal,
    // partial visible span, opening edge or an arbitrary normalized location.
    if (0..2).filter(|i| corners[0][*i] != corners[1][*i]).count() != 1 {
        return None;
    }
    Some(std::array::from_fn(|end| {
        std::array::from_fn(|axis| b.bounds_metres[corners[end][axis]][axis])
    }))
}

/// Bounded source-feature comparison, policy source-features/1. Translation
/// requires matching complete-shape evidence; extension is restricted to proven
/// complete boxes. Missing evidence permits ONLY the unchanged-stroke rule.
/// Usable incomplete/uncertain results return unmatched lines, preserving their
/// recorded qualification. Invalid packets/contexts still fail atomically.
pub fn compare_feature_views(
    previous: &ComparisonView,
    current: &ComparisonView,
    previous_evidence: Option<&FeatureEvidenceSet>,
    current_evidence: Option<&FeatureEvidenceSet>,
    policy: &ComparisonPolicy,
) -> Result<FeatureCorrespondenceReport, ComparisonFailure> {
    validate::pair_context(previous, current, policy, false)?;
    for (view, evidence) in [(previous, previous_evidence), (current, current_evidence)] {
        if let Some(evidence) = evidence {
            validate_feature_evidence(view, evidence)?;
        }
    }
    let mut old = previous.clone();
    let mut new = current.clone();
    let qualified = [previous, current].iter().all(|v| {
        v.completion == Completion::Complete && v.preparation == PreparationQualification::Qualified
    });
    let mut transforms = HashMap::new();
    if let (Some(a), Some(b)) = (previous_evidence, current_evidence) {
        if a.producer.identity == b.producer.identity && a.producer.revision == b.producer.revision
        {
            let current: HashMap<_, _> = b.objects.iter().map(|o| (&o.object, o)).collect();
            for a in &a.objects {
                if let Some(b) = current.get(&a.object) {
                    transforms.insert(&a.object, transformation(a, b));
                }
            }
        }
    }
    let mut kinds = vec![FeatureMatchKind::Unchanged; old.lines.len()];
    for (i, line) in old.lines.iter_mut().enumerate() {
        let original = line.ends_metres;
        let mut common = None;
        let mut refused = !qualified;
        for c in &line.contributors {
            let (ends, kind) = match transforms
                .get(&c.object)
                .copied()
                .unwrap_or(Transform::Unchanged)
            {
                Transform::Unchanged => (Some(original), FeatureMatchKind::Unchanged),
                Transform::Refuse => (None, FeatureMatchKind::Unchanged),
                Transform::Translation(d) => (
                    Some(original.map(|p| [p[0] + d[0], p[1] + d[1]])),
                    FeatureMatchKind::Translation,
                ),
                Transform::Box(a, b) => (
                    box_ends(original, a, b),
                    FeatureMatchKind::BoxFaceDeformation,
                ),
            };
            if let Some(ends) = ends {
                if common.is_some_and(|p| p != ends) {
                    refused = true;
                }
                common = Some(ends);
                kinds[i] = kinds[i].max(kind);
            } else {
                refused = true;
            }
        }
        if refused {
            line.eligibility = LineEligibility::Ineligible(IneligibilityReason::UncertainSupport);
        } else if let Some(ends) = common {
            line.ends_metres = ends;
        }
    }
    if !qualified {
        for line in &mut new.lines {
            line.eligibility = LineEligibility::Ineligible(IneligibilityReason::PreparationFailure);
        }
    }
    let report = match_lines::compare(&old, &new, policy)?;
    Ok(FeatureCorrespondenceReport {
        previous_result_id: report.previous_result_id,
        current_result_id: report.current_result_id,
        policy: RevisionedId {
            identity: PersistentId {
                scheme: "bim-drawing.comparison".into(),
                value: "source-features".into(),
            },
            revision: "1".into(),
        },
        matches: report
            .matches
            .into_iter()
            .map(|m| FeatureLineMatch {
                kind: kinds[m.previous.0],
                previous: m.previous,
                current: m.current,
                orientation: m.orientation,
                endpoint_errors_metres: m.endpoint_errors_metres,
                presentation_changed: m.presentation_changed,
            })
            .collect(),
        previous_unmatched: report.previous_unmatched,
        current_unmatched: report.current_unmatched,
        candidate_pairs: report.candidate_pairs,
    })
}
