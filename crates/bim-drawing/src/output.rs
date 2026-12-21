//! With the optional worker feature, owned report data can cross a trusted
//! same-build worker boundary. These encodings are transient and unversioned.
use crate::input::{OrthographicView, PersistentIdRef, ProjectionInput, ProjectionOptions, Tone};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct PersistentId {
    pub scheme: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum Identity {
    Persistent(PersistentId),
    SnapshotLocal(String),
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct RevisionedId {
    pub identity: PersistentId,
    pub revision: String,
}

#[derive(Clone, Debug)]
pub struct RevisionedIdRef<'a> {
    pub identity: PersistentIdRef<'a>,
    pub revision: &'a str,
}

#[derive(Clone, Debug)]
pub struct ProjectionContextRef<'a> {
    pub result_id: PersistentIdRef<'a>,
    pub view_id: Option<PersistentIdRef<'a>>,
    pub preparation: RevisionedIdRef<'a>,
    pub style_catalog: Option<RevisionedIdRef<'a>>,
}

#[derive(Clone)]
pub struct ProjectionRequest<'a> {
    pub input: ProjectionInput<'a>,
    pub context: ProjectionContextRef<'a>,
    pub evidence: EvidenceMode,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
/// The first profile supports `None`; requesting `Derivations` fails explicitly.
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum EvidenceMode {
    None,
    Derivations,
}

// Every index below is local to one ProjectedView, not stable across results.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct SourceIndex(pub usize);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct ObjectIndex(pub usize);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct MaterialIndex(pub usize);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct AttributionIndex(pub usize);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct DerivationIndex(pub usize);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct SegmentIndex(pub usize);

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct SourceSnapshot {
    pub identity: PersistentId,
    pub revision: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct SourceObject {
    pub source: SourceIndex,
    pub identity: Identity,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct SourceMaterial {
    pub source: SourceIndex,
    pub identity: Identity,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct SceneFrame {
    pub coordinate_system: PersistentId,
    pub origin_metres: [f64; 3],
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct GeneratorStamp {
    pub implementation: RevisionedId,
    pub semantics: RevisionedId,
    pub output_contract_version: u32,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct GenerationContext {
    pub result_id: PersistentId,
    pub view_id: Option<PersistentId>,
    pub scene_revision: String,
    pub preparation: RevisionedId,
    pub style_catalog: Option<RevisionedId>,
    pub scene_frame: SceneFrame,
    pub view: OrthographicView,
    pub options: ProjectionOptions,
    pub generator: GeneratorStamp,
    pub evidence: EvidenceMode,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewPoint {
    pub uv_metres: [f64; 2],
    pub depth_metres: f64,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewSegment {
    pub ends: [ViewPoint; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum DerivationKind {
    CutIntersection,
    BoundaryEdge,
    CreaseEdge,
    SilhouetteEdge,
    /// Frozen OCS feature classification (boundary or crease was not retained).
    LegacyFeatureEdge,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum ProjectionRole {
    Cut,
    Projected,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct Origin {
    pub object: ObjectIndex,
    pub part: Option<Identity>,
    pub material: Option<MaterialIndex>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct Presentation {
    pub tone: Tone,
    pub style: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct Attribution {
    pub kind: DerivationKind,
    pub origin: Origin,
    pub presentation: Presentation,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum SupportBoundary {
    Geometry,
    DepthLimit,
    Attribution,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct Derivation {
    pub attribution: AttributionIndex,
    pub support: ViewSegment,
    pub ends: [Vec<SupportBoundary>; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum FragmentBoundary {
    SupportEnd,
    CropBoundary,
    VisibilityBoundary,
    ContributorBoundary,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct DerivationLink {
    pub segment: SegmentIndex,
    pub contributor: AttributionIndex,
    pub derivation: DerivationIndex,
    pub segment_parameters: [f64; 2],
    pub parameters: [f64; 2],
    pub ends: [Vec<FragmentBoundary>; 2],
}

#[derive(Clone, Debug)]
/// Visible straight geometry in view-plane metres. Every listed attribution
/// contributes over this entire span. Partial overlaps are split before output.
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct DrawingSegment {
    pub ends_metres: [[f64; 2]; 2],
    pub role: ProjectionRole,
    pub contributors: Vec<AttributionIndex>,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct DerivationEvidence {
    pub derivations: Vec<Derivation>,
    pub links: Vec<DerivationLink>,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct Bounds2 {
    pub min_metres: [f64; 2],
    pub max_metres: [f64; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum WorkStatus {
    NotRequested,
    Complete,
    Incomplete,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct ObjectCoverage {
    pub object: ObjectIndex,
    pub cut: WorkStatus,
    pub projection: WorkStatus,
    pub occlusion: WorkStatus,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum Completion {
    Complete,
    Partial,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct DepthRasterRecord {
    pub origin_uv_metres: [f64; 2],
    pub width: usize,
    pub height: usize,
    pub pixel_metres: f64,
    pub depth_bias_metres: f64,
    pub edge_samples_per_pixel: f64,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum VisibilityEvaluation {
    NotNeeded,
    DepthRaster(DepthRasterRecord),
    TriangleGrid(TriangleGridRecord),
}

/// Same-point triangle queries with a spatial index, not a stored depth raster.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct TriangleGridRecord {
    pub origin_uv_metres: [f64; 2],
    pub tile_dimensions: [usize; 2],
    pub tile_metres: f64,
    pub sample_pixel_metres: f64,
    pub depth_bias_metres: f64,
    pub edge_samples_per_pixel: f64,
    pub transition_bisections: u8,
    pub clipped_triangles: usize,
    pub triangle_tile_references: usize,
    pub point_queries: usize,
    pub triangle_tests: usize,
}

#[derive(Clone, Debug)]
/// Owned result independent of the input buffers. Table indices are result-local.
/// Bounds enclose drawing segments only; empty successful output has no bounds.
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct ProjectedView {
    pub generation: GenerationContext,
    pub sources: Vec<SourceSnapshot>,
    pub objects: Vec<SourceObject>,
    pub materials: Vec<SourceMaterial>,
    pub attributions: Vec<Attribution>,
    pub segments: Vec<DrawingSegment>,
    pub derivations: Option<DerivationEvidence>,
    pub bounds: Option<Bounds2>,
    pub coverage: Vec<ObjectCoverage>,
    pub completion: Completion,
    pub visibility: VisibilityEvaluation,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum Severity {
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum DiagnosticStage {
    Input,
    Derivation,
    Visibility,
    Consolidation,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct ObjectKey {
    pub source: PersistentId,
    pub identity: Identity,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum DiagnosticTarget {
    Global,
    Source(PersistentId),
    Object(ObjectKey),
    InputBatch(usize),
    Derivation(DerivationIndex),
    Segment(SegmentIndex),
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub stage: DiagnosticStage,
    pub target: DiagnosticTarget,
    pub message: String,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct ProjectionReport {
    pub view: ProjectedView,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug)]
pub struct ProjectionFailure {
    pub result_id: PersistentId,
    pub diagnostics: Vec<Diagnostic>,
}

pub type ProjectionResult = Result<ProjectionReport, ProjectionFailure>;
