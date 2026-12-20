//! Opt-in facts from an admitted IFC source, independent of geometry and view settings.
//! Keep the index for queries across views. Rebuild on source revision changes.
use crate::{IfcDiagnostic, IfcLoadError, IfcSourceDescriptor, PreparedIfc};
use bim_drawing::output::PersistentId;
use std::sync::Arc;
mod boundaries;
mod openings;
pub use openings::{FillingRecord, OpeningRecord};
mod properties;
mod relationships;
pub use boundaries::{BoundaryLevel, BoundaryPhysical, BoundaryRecord, BoundarySide};
pub use relationships::{IncompleteLink, RelationshipCounts};
mod quantities;
mod rooms;
pub use properties::{ElementRecord, Evidence, PropertyValue, Resolution, Scalar, Unit};
pub use quantities::AreaValue;
pub use rooms::{AreaField, NumberMapping, RoomMapping, RoomValues};
mod source;
mod spatial;
mod units;
pub use source::read_semantics;
pub use spatial::{Membership, Placement, QueryError, SpaceRecord, StoreyScope};
use units::{unit, DeclaredUnits};

#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SemanticRequest {
    relationships: bool,
    relationship_limit: Option<usize>,
    properties: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Scope {
    source: PersistentId,
    frame: PersistentId,
    revision: String,
}
/// A STEP reference scoped to the exact file and source instance. Never a reload key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordKey {
    scope: Arc<Scope>,
    step_id: u32,
}
impl RecordKey {
    pub fn step_id(&self) -> u32 {
        self.step_id
    }
    pub fn source_revision(&self) -> &str {
        &self.scope.revision
    }
    pub fn source(&self) -> &PersistentId {
        &self.scope.source
    }
    pub fn coordinate_system(&self) -> &PersistentId {
        &self.scope.frame
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityStatus {
    Unique,
    Missing,
    Invalid,
    Duplicate,
}
#[derive(Clone, Debug)]
pub struct RecordIdentity {
    pub key: RecordKey,
    pub raw_global_id: Option<String>,
    pub status: IdentityStatus,
}
impl RecordIdentity {
    /// Unique within the source. A consumer must still verify source and instance on reload.
    pub fn unique_global_id(&self) -> Option<&str> {
        self.raw_global_id
            .as_deref()
            .filter(|_| self.status == IdentityStatus::Unique)
    }
}
#[derive(Debug)]
pub struct StoreyRecord {
    pub identity: RecordIdentity,
    pub name: Option<String>,
}
#[derive(Debug)]
pub struct SemanticIndex {
    scope: Arc<Scope>,
    diagnostics: Vec<IfcDiagnostic>,
    storeys: Vec<StoreyRecord>,
    spaces: Vec<SpaceRecord>,
    request: SemanticRequest,
    elements: Vec<ElementRecord>,
    definitions: properties::Definitions,
    relationships: Option<relationships::Relationships>,
}
impl SemanticIndex {
    pub fn source_revision(&self) -> &str {
        &self.scope.revision
    }
    pub fn matches(&self, model: &PreparedIfc) -> bool {
        self.scope.source == model.source.identity
            && self.scope.frame == model.source.coordinate_system
            && self.scope.revision == model.source_revision()
    }
    pub fn diagnostics(&self) -> &[IfcDiagnostic] {
        &self.diagnostics
    }
    pub fn storeys(&self) -> &[StoreyRecord] {
        &self.storeys
    }
}

#[cfg(test)]
thread_local! {
    static SEMANTIC_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_geometry_and_semantic_reads() {
        let id = PersistentId {
            scheme: "test".into(),
            value: "source".into(),
        };
        let source = IfcSourceDescriptor {
            identity: id.clone(),
            coordinate_system: id,
        };
        let reads = SEMANTIC_READS.get();
        let before = crate::BACKEND_PASSES.with(|v| v.get());
        read_semantics(
            include_bytes!("../../tests/fixtures/semantics/rooms.ifc"),
            &source,
            &SemanticRequest::default(),
        )
        .unwrap();
        assert_eq!(before, crate::BACKEND_PASSES.with(|v| v.get()));
        assert_eq!(SEMANTIC_READS.get(), reads + 1);
        let m = crate::load_ifc(
            include_bytes!("../../tests/fixtures/semantics/room-solid.ifc"),
            &crate::IfcLoadOptions {
                source,
                profile: crate::IfcPreparationProfile::OcsCompatibleV1,
            },
        )
        .unwrap()
        .model;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let p = m.preview_index().unwrap();
            for h in [1.2, 1.21] {
                p.sketch(h, 1.5).unwrap();
            }
        }
        drop(m);
        assert_eq!(SEMANTIC_READS.get(), reads + 1);
    }
}
