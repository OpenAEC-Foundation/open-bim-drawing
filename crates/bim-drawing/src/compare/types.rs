use crate::{input::OrthographicView, output::*};

/// Effective policy/configuration, separate from a source-dependent revision hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyStamp {
    pub identity: PersistentId,
    pub revision: String,
    /// Canonical effective configuration supplied by the adapter, not a label.
    pub configuration: String,
}

#[derive(Clone, Debug)]
pub struct ComparisonContext {
    pub coordinate_system: PersistentId,
    /// Canonical downward world-plane frame; XY origin must be zero. Stroke
    /// coordinates already include the preparation/view XY origin offsets.
    pub view: OrthographicView,
    pub preparation: PolicyStamp,
    pub selection: PolicyStamp,
    pub materialization: PolicyStamp,
    /// Complete generation recipe retained for audit/bootstrap selection.
    pub recipe: PolicyStamp,
    /// Canonical effective projection options (including raster settings).
    pub projection_configuration: String,
    pub generation: GeneratorStamp,
    pub scene_revision: String,
    pub preparation_revision: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ScopedIdentity {
    pub source: PersistentId,
    pub identity: Identity,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ComparisonContributor {
    pub object: ObjectKey,
    pub part: Option<Identity>,
    pub material: Option<ScopedIdentity>,
    pub kind: DerivationKind,
    pub presentation: Presentation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IneligibilityReason {
    SnapshotLocalIdentity,
    AmbiguousIdentity,
    PreparationFailure,
    IncompleteCoverage,
    UnqualifiedMaterialization,
    UncertainSupport,
    IndistinguishableEndpoints,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineEligibility {
    Eligible,
    Ineligible(IneligibilityReason),
}

#[derive(Clone, Debug)]
pub struct ComparisonObject {
    pub key: ObjectKey,
    pub eligibility: LineEligibility,
    pub cut: WorkStatus,
    pub projection: WorkStatus,
    pub occlusion: WorkStatus,
}

#[derive(Clone, Debug)]
pub struct ComparisonLine {
    /// Actual final materialized stroke, in canonical world-plane metres.
    pub ends_metres: [[f64; 2]; 2],
    pub role: ProjectionRole,
    /// Every contributor applies over the whole emitted span.
    pub contributors: Vec<ComparisonContributor>,
    /// Resolved stroke presentation; not part of geometric identity.
    pub presentation: Presentation,
    pub eligibility: LineEligibility,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreparationQualification {
    Qualified,
    UnlocalizedFailure,
}

#[derive(Clone, Debug)]
pub struct ComparisonView {
    pub snapshot_contract_version: u32,
    pub result_id: PersistentId,
    pub context: ComparisonContext,
    pub sources: Vec<SourceSnapshot>,
    /// Includes objects without visible lines so missing/duplicate IDs cannot
    /// become falsely unique by filtering the drawing.
    pub objects: Vec<ComparisonObject>,
    pub lines: Vec<ComparisonLine>,
    pub completion: Completion,
    pub preparation: PreparationQualification,
}

#[derive(Clone, Debug)]
pub struct GenerationPair {
    pub previous: RevisionedId,
    pub current: RevisionedId,
}

#[derive(Clone, Debug)]
pub struct ComparisonPolicy {
    pub identity: RevisionedId,
    /// Fixed at 1e-6 for unchanged-visible-line/1. Another numerical equality
    /// policy needs its own qualified version, not the same audit identity.
    pub endpoint_tolerance_metres: f64,
    /// Explicit semantic pairs; no package-version or wildcard compatibility.
    pub allowed_generation_pairs: Vec<GenerationPair>,
    /// Fail atomically instead of constructing an unbounded ambiguous graph.
    pub max_candidate_pairs: usize,
}

impl ComparisonPolicy {
    pub fn unchanged_visible_v1() -> Self {
        let semantics = || RevisionedId {
            identity: PersistentId {
                scheme: "bim-drawing".into(),
                value: "downward-plan".into(),
            },
            revision: "2".into(),
        };
        Self {
            identity: RevisionedId {
                identity: PersistentId {
                    scheme: "bim-drawing.comparison".into(),
                    value: "unchanged-visible-line".into(),
                },
                revision: "1".into(),
            },
            endpoint_tolerance_metres: 0.000001,
            allowed_generation_pairs: vec![GenerationPair {
                previous: semantics(),
                current: semantics(),
            }],
            max_candidate_pairs: 1_000_000,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparisonSide {
    Previous,
    Current,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparisonErrorCode {
    UnsupportedSnapshot,
    InvalidIdentity,
    InvalidGeometry,
    InvalidBinding,
    DuplicateIdentity,
    InvalidPolicy,
    InvalidContext,
    IncompatibleContext,
    UnsupportedSemantics,
    IncompleteView,
    UnqualifiedPreparation,
    ResourceLimit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonFailure {
    pub code: ComparisonErrorCode,
    pub side: Option<ComparisonSide>,
    pub message: String,
}

impl std::fmt::Display for ComparisonFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}
impl std::error::Error for ComparisonFailure {}

/// Local to the comparison view named by the report, never a persistent handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ComparisonLineIndex(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointOrientation {
    Preserved,
    Reversed,
}

#[derive(Clone, Debug)]
pub struct UnchangedLineMatch {
    pub previous: ComparisonLineIndex,
    pub current: ComparisonLineIndex,
    pub orientation: EndpointOrientation,
    pub endpoint_errors_metres: [f64; 2],
    pub presentation_changed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnmatchedReason {
    NoUnchangedCandidate,
    Ambiguous,
    Ineligible(IneligibilityReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnmatchedLine {
    pub line: ComparisonLineIndex,
    pub reason: UnmatchedReason,
}

#[derive(Clone, Debug)]
pub struct CorrespondenceReport {
    pub previous_result_id: PersistentId,
    pub current_result_id: PersistentId,
    pub policy: RevisionedId,
    pub matches: Vec<UnchangedLineMatch>,
    pub previous_unmatched: Vec<UnmatchedLine>,
    pub current_unmatched: Vec<UnmatchedLine>,
    /// Number of source/role/spatial candidate pairs actually examined, including
    /// rejected endpoint comparisons. Not a performance or certainty score.
    pub candidate_pairs: usize,
}
