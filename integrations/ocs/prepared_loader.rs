// Optional evaluation bridge; geometry is owned only by bim-drawing-ifc.
// Copyright 2026 Bjorn Fidder. LGPL-3.0-or-later.
use super::*;
use bim_drawing::output::PersistentId;
use bim_drawing_ifc::{
    load_ifc_with_csg_policy, IfcCsgFailurePolicy, IfcLoadOptions, IfcPreparationProfile,
    IfcSourceDescriptor,
};

pub(super) fn load(bytes: &[u8], label: &str) -> Result<PlanModel, String> {
    // This preview supports one input per prepared model. The caller supplies its
    // source name at load time; it is not inferred anew for each projection.
    let label = if label.is_empty() {
        "ocs-preview-input"
    } else {
        label
    };
    let report = load_ifc_with_csg_policy(
        bytes,
        &IfcLoadOptions {
            source: IfcSourceDescriptor {
                identity: PersistentId {
                    scheme: "ocs.ifc.input".into(),
                    value: label.into(),
                },
                coordinate_system: PersistentId {
                    scheme: "ocs.ifc.frame".into(),
                    value: label.into(),
                },
            },
            profile: IfcPreparationProfile::OcsCompatibleV1,
        },
        IfcCsgFailurePolicy::Warn,
    )
    .map_err(|e| {
        if e.code == "ifc.invalid_step" {
            format!(
                "Choose an IFC file with STEP content (.ifc). {}: {}",
                e.code, e.message
            )
        } else {
            format!("{}: {}", e.code, e.message)
        }
    })?;
    for d in &report.diagnostics {
        if d.code == "ifc.geometry_diagnostics" {
            log::info!("IFC preparation: {}: {}", d.code, d.message);
        } else {
            log::warn!("IFC preparation: {}: {}", d.code, d.message);
        }
    }
    let model = report.model;
    Ok(PlanModel {
        anchor: model.frame_origin_metres(),
        storeys: model
            .storeys()
            .iter()
            .map(|s| Storey {
                id: s.step_id,
                global_id: s.global_id.clone(),
                name: s.name.clone(),
                elevation: s.elevation_metres,
            })
            .collect(),
        project_global_id: model.project_global_id().map(str::to_owned),
        revision: model.source_revision().into(),
        sources: model
            .objects()
            .iter()
            .map(|o| {
                (
                    o.step_id,
                    IfcElement {
                        global_id: o.global_id.clone(),
                        ifc_type: o.ifc_type.clone(),
                    },
                )
            })
            .collect(),
        preparation_warnings: report
            .diagnostics
            .iter()
            .filter(|d| d.code != "ifc.geometry_diagnostics")
            .map(|d| format!("{}: {}", d.code, d.message))
            .collect(),
        prepared: model,
    })
}
