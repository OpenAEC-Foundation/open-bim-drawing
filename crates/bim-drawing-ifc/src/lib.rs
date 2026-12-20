//! Reusable IFC preparation, separate from the format-independent projection core.
use bim_drawing::output::PersistentId;
mod feature_orientation;
/// Optional, revision-scoped IFC facts independent of plan and preview geometry.
pub mod semantics;
#[cfg(feature = "worker")]
pub mod worker;

#[derive(Clone, Debug)]
pub struct IfcSourceDescriptor {
    pub identity: PersistentId,
    pub coordinate_system: PersistentId,
}
#[derive(Clone, Copy, Debug)]
pub enum IfcPreparationProfile {
    OcsCompatibleV1,
}
/// Whether reported CSG failures reject a load or retain returned meshes with warnings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum IfcCsgFailurePolicy {
    #[default]
    Reject,
    Warn,
}
/// Ambiguous object IDs cannot be persistent projection identities. The
/// permissive policy retains original metadata but projects them snapshot-locally.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IfcIdentityPolicy {
    #[default]
    RejectAmbiguous,
    AllowSnapshotLocal,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct IfcLoadPolicy {
    pub csg_failures: IfcCsgFailurePolicy,
    pub object_identity: IfcIdentityPolicy,
}
#[derive(Clone, Debug)]
pub struct IfcLoadOptions {
    pub source: IfcSourceDescriptor,
    pub profile: IfcPreparationProfile,
}
#[derive(Debug)]
pub struct IfcLoadError {
    pub code: &'static str,
    pub message: String,
}
#[derive(Debug)]
pub struct IfcDiagnostic {
    pub code: &'static str,
    pub message: String,
    pub object_step_id: Option<u32>,
}
#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct IfcStorey {
    pub step_id: u32,
    pub global_id: Option<String>,
    pub name: String,
    pub elevation_metres: f64,
}
#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct Bounds3 {
    pub min_metres: [f64; 3],
    pub max_metres: [f64; 3],
}
#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct IfcObjectMetadata {
    pub step_id: u32,
    pub global_id: Option<String>,
    pub ifc_type: String,
    pub bounds_local_metres: Option<Bounds3>,
}
#[derive(Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct IfcGeometryQuality {
    /// False only when all reported preparation uncertainty is localized.
    pub unlocalized: bool,
    /// Known affected products; when unlocalized is true this may be incomplete.
    pub affected_step_ids: std::collections::BTreeSet<u32>,
}
#[derive(Debug)]
pub struct PreparedIfc {
    pub(crate) geometry_quality: IfcGeometryQuality,
    pub(crate) source_geometry: Vec<Option<feature_orientation::SourceGeometry>>,
    pub(crate) features: std::sync::OnceLock<Vec<Option<features::GeometryFeature>>>,
    pub(crate) meshes: Vec<IfcMesh>,
    pub(crate) objects: Vec<IfcObjectMetadata>,
    pub(crate) storeys: Vec<IfcStorey>,
    pub(crate) anchor: [f64; 3],
    pub(crate) revision: String,
    pub(crate) project: Option<String>,
    pub(crate) source: IfcSourceDescriptor,
    pub(crate) csg_failure_policy: IfcCsgFailurePolicy,
    pub(crate) ambiguous_global_ids: std::collections::BTreeSet<String>,
}
#[derive(Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct IfcMesh {
    pub object: usize,
    pub positions: Vec<f32>,
    pub indices: Vec<u32>,
}
impl PreparedIfc {
    /// Optional transient index. Failure never prevents a full projection.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview_index(
        &self,
    ) -> Result<bim_drawing::preview::PlanIndex, bim_drawing::preview::Unavailable> {
        bim_drawing::preview::PlanIndex::new(
            self.meshes
                .iter()
                .map(|m| (m.positions.as_slice(), m.indices.as_slice())),
            self.anchor,
        )
    }

    pub fn geometry_quality(&self) -> &IfcGeometryQuality {
        &self.geometry_quality
    }
    /// GlobalIds duplicated anywhere among source IfcRoot instances, including
    /// products without a representation. These are never persistent object IDs.
    pub fn ambiguous_global_ids(&self) -> impl Iterator<Item = &str> {
        self.ambiguous_global_ids.iter().map(String::as_str)
    }
    pub fn storeys(&self) -> &[IfcStorey] {
        &self.storeys
    }
    pub fn objects(&self) -> &[IfcObjectMetadata] {
        &self.objects
    }
    pub fn source_revision(&self) -> &str {
        &self.revision
    }
    pub fn project_global_id(&self) -> Option<&str> {
        self.project.as_deref()
    }
    pub fn frame_origin_metres(&self) -> [f64; 3] {
        self.anchor
    }
}
#[derive(Debug)]
pub struct IfcLoadReport {
    pub model: PreparedIfc,
    pub diagnostics: Vec<IfcDiagnostic>,
}
mod admission;
mod csg_scope;
mod plan;
pub use plan::*;
mod faceted_source;
mod features;
mod load;
mod storeys;
pub use load::{
    ifc_source_revision, load_ifc, load_ifc_for_continuity, load_ifc_for_continuity_cancellable,
    load_ifc_with_csg_policy, load_ifc_with_policy, IfcLoadCancellation,
};
pub use storeys::{read_ifc_reference_metadata, IfcReferenceMetadata};
#[cfg(test)]
mod contour_evaluation;
#[cfg(test)]
mod load_tests;
#[cfg(test)]
thread_local! { pub(crate) static BACKEND_PASSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
