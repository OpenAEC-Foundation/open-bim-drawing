//! Transient transfer between trusted workers of the same executable only.
//! This is not a storage format or an input format for user-supplied data.
//! Consumers must check the worker exit and discard interrupted responses.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Id(String, String);
impl From<PersistentId> for Id {
    fn from(id: PersistentId) -> Self {
        Self(id.scheme, id.value)
    }
}
impl From<Id> for PersistentId {
    fn from(id: Id) -> Self {
        Self {
            scheme: id.0,
            value: id.1,
        }
    }
}

/// Move the prepared model without copying buffers or transporting derived caches.
#[derive(Serialize, Deserialize)]
pub struct WorkerModel {
    geometry_quality: IfcGeometryQuality,
    source_geometry: Vec<Option<feature_orientation::SourceGeometry>>,
    meshes: Vec<IfcMesh>,
    objects: Vec<IfcObjectMetadata>,
    storeys: Vec<IfcStorey>,
    anchor: [f64; 3],
    revision: String,
    project: Option<String>,
    source: (Id, Id),
    csg_failure_policy: IfcCsgFailurePolicy,
    ambiguous_global_ids: std::collections::BTreeSet<String>,
}

impl From<PreparedIfc> for WorkerModel {
    fn from(model: PreparedIfc) -> Self {
        let PreparedIfc {
            geometry_quality,
            source_geometry,
            meshes,
            objects,
            storeys,
            anchor,
            revision,
            project,
            source,
            csg_failure_policy,
            ambiguous_global_ids,
            features: _,
        } = model;
        Self {
            geometry_quality,
            source_geometry,
            meshes,
            objects,
            storeys,
            anchor,
            revision,
            project,
            source: (source.identity.into(), source.coordinate_system.into()),
            csg_failure_policy,
            ambiguous_global_ids,
        }
    }
}

impl WorkerModel {
    pub fn into_prepared(self) -> Result<PreparedIfc, IfcLoadError> {
        if self.objects.len() != self.source_geometry.len()
            || self.anchor.iter().any(|v| !v.is_finite())
            || self
                .objects
                .windows(2)
                .any(|p| p[0].step_id >= p[1].step_id)
            || self.meshes.iter().any(|m| m.object >= self.objects.len())
        {
            return Err(admission::error(
                "ifc.invalid_geometry",
                "Invalid worker model",
            ));
        }
        for mesh in &self.meshes {
            load::validate_buffers(&mesh.positions, &mesh.indices)?;
        }
        Ok(PreparedIfc {
            geometry_quality: self.geometry_quality,
            source_geometry: self.source_geometry,
            features: Default::default(),
            meshes: self.meshes,
            objects: self.objects,
            storeys: self.storeys,
            anchor: self.anchor,
            revision: self.revision,
            project: self.project,
            source: IfcSourceDescriptor {
                identity: self.source.0.into(),
                coordinate_system: self.source.1.into(),
            },
            csg_failure_policy: self.csg_failure_policy,
            ambiguous_global_ids: self.ambiguous_global_ids,
        })
    }
}

#[test]
fn transfer_preserves_geometry_and_rejects_broken_references() {
    let key = |value: &str| PersistentId {
        scheme: "fixture".into(),
        value: value.into(),
    };
    let input = include_bytes!("../tests/fixtures/wall-with-opening.ifc");
    let opts = IfcLoadOptions {
        source: IfcSourceDescriptor {
            identity: key("walls"),
            coordinate_system: key("frame"),
        },
        profile: IfcPreparationProfile::OcsCompatibleV1,
    };
    let original = load_ifc_for_continuity(input, &opts, Default::default())
        .unwrap()
        .model;
    let payload = WorkerModel::from(original);
    let bytes = serde_json::to_vec(&payload).unwrap();
    let decode = || serde_json::from_slice::<WorkerModel>(&bytes).unwrap();
    let model = decode().into_prepared().unwrap();
    assert_eq!(model.source.identity, key("walls"));
    assert_eq!(model.source.coordinate_system, key("frame"));
    assert_eq!(model.source_revision(), ifc_source_revision(input));
    assert_eq!(model.meshes.len(), payload.meshes.len());
    assert!(!model.meshes.is_empty());
    for (a, b) in model.meshes.iter().zip(payload.meshes) {
        assert_eq!(a.object, b.object);
        assert_eq!(a.positions, b.positions);
        assert_eq!(a.indices, b.indices);
    }
    let mut broken = decode();
    broken.meshes[0].object = broken.objects.len();
    assert!(broken.into_prepared().is_err());
    let mut invalid = decode();
    invalid.meshes[0].indices[0] = u32::MAX;
    assert!(invalid.into_prepared().is_err());
}
