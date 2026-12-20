use crate::{
    admission::{check_step_envelope_with_cancel, error},
    *,
};
use ifc_lite_processing::{process, Batching, ProcessingRequest};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

/// One-way stop signal for a single IFC preparation. Clones share the signal.
/// Use a fresh handle for the next file, even when reopening the same path.
#[derive(Clone, Debug, Default)]
pub struct IfcLoadCancellation(Arc<AtomicBool>);

impl IfcLoadCancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub(crate) fn check(&self) -> Result<(), IfcLoadError> {
        if self.is_cancelled() {
            Err(error("ifc.cancelled", "IFC preparation cancelled"))
        } else {
            Ok(())
        }
    }
}

pub(crate) fn validate_buffers(positions: &[f32], indices: &[u32]) -> Result<(), IfcLoadError> {
    if !positions.len().is_multiple_of(3)
        || !indices.len().is_multiple_of(3)
        || positions.iter().any(|v| !v.is_finite())
        || indices.iter().any(|i| *i as usize >= positions.len() / 3)
    {
        return Err(error(
            "ifc.invalid_geometry",
            "Malformed or nonfinite mesh buffers",
        ));
    }
    Ok(())
}
#[cfg(test)]
pub(crate) fn validate_backend(
    unit_refusal: Option<u32>,
    stats: &ifc_lite_processing::ProcessingStats,
) -> Result<(), IfcLoadError> {
    validate_backend_with_csg_policy(unit_refusal, stats, IfcCsgFailurePolicy::Reject)
}
pub(crate) fn validate_backend_with_csg_policy(
    unit_refusal: Option<u32>,
    stats: &ifc_lite_processing::ProcessingStats,
    policy: IfcCsgFailurePolicy,
) -> Result<(), IfcLoadError> {
    if unit_refusal.is_some() {
        return Err(error(
            "ifc.invalid_units",
            format!("Backend refused length unit {unit_refusal:?}; {stats:?}"),
        ));
    }
    if stats.refused_input_elements > 0
        || (policy == IfcCsgFailurePolicy::Reject
            && (stats.total_csg_failures > 0 || stats.products_with_failures > 0))
    {
        return Err(error(
            "ifc.geometry_failed",
            format!("Backend reported geometry failures: {stats:?}"),
        ));
    }
    Ok(())
}

pub(crate) fn backend_diagnostics(
    stats: &ifc_lite_processing::ProcessingStats,
) -> Vec<IfcDiagnostic> {
    let mut warnings = vec![];
    if stats.refused_prepass_records > 0 {
        warnings.push(IfcDiagnostic {
            code: "ifc.prepass_refused",
            message: format!(
                "{} prepass records refused; {stats:?}",
                stats.refused_prepass_records
            ),
            object_step_id: None,
        });
    }
    let geometry_loss = stats.degenerate_triangles_dropped > 0
        || stats.geometry_diagnostics.as_ref().is_some_and(|d| {
            d.total_unsupported_items > 0
                || d.total_budget_refusals > 0
                || d.oversized_ref_drops > 0
        });
    if geometry_loss || stats.geometry_diagnostics.is_some() {
        warnings.push(IfcDiagnostic {
            code: if geometry_loss {
                "ifc.geometry_loss"
            } else {
                "ifc.geometry_diagnostics"
            },
            message: format!("Geometry backend diagnostics: {stats:?}"),
            object_step_id: None,
        });
    }
    warnings
}

pub(crate) fn geometry_quality(stats: &ifc_lite_processing::ProcessingStats) -> IfcGeometryQuality {
    let mut quality = IfcGeometryQuality {
        unlocalized: stats.refused_prepass_records != 0
            || stats.degenerate_triangles_dropped != 0
            || stats.refused_input_elements != 0,
        affected_step_ids: Default::default(),
    };
    let has_failures = stats.total_csg_failures != 0 || stats.products_with_failures != 0;
    let Some(details) = &stats.geometry_diagnostics else {
        quality.unlocalized |= has_failures;
        return quality;
    };
    // Pinned IFClite30 diagnostics contract6. Top-N detail is not automatically
    // complete: reconcile both distinct-product and total-failure counts.
    quality.unlocalized |= details.schema_version != 6
        || details.total_unsupported_items != 0
        || details.total_budget_refusals != 0
        || details.oversized_ref_drops != 0;
    // Opening counts and measured no-op statistics alone report no failed or
    // dropped geometry. They must not invalidate otherwise proven bindings.
    let hosts: Vec<_> = details
        .worst_hosts
        .iter()
        .filter(|h| h.csg_failures != 0)
        .collect();
    quality
        .affected_step_ids
        .extend(hosts.iter().map(|h| h.product_id));
    let total = hosts
        .iter()
        .try_fold(0u64, |sum, h| sum.checked_add(h.csg_failures));
    if has_failures
        || !hosts.is_empty()
        || details.total_csg_failures != 0
        || details.products_with_failures != 0
    {
        quality.unlocalized |= quality.affected_step_ids.contains(&0)
            || hosts.len() != quality.affected_step_ids.len()
            || hosts.len() as u64 != stats.products_with_failures
            || total != Some(stats.total_csg_failures)
            || details.total_csg_failures != stats.total_csg_failures
            || details.products_with_failures != stats.products_with_failures;
    }
    quality
}

/// Load with strict rejection of reported CSG failures.
pub fn load_ifc(bytes: &[u8], options: &IfcLoadOptions) -> Result<IfcLoadReport, IfcLoadError> {
    load_ifc_with_csg_policy(bytes, options, IfcCsgFailurePolicy::Reject)
}
/// Explicitly retain backend-returned geometry after reported CSG failures.
/// Warn does not repair geometry; callers must surface the returned diagnostics.
/// Invalid STEP, units, refused inputs and malformed buffers remain errors.
pub fn load_ifc_with_csg_policy(
    bytes: &[u8],
    options: &IfcLoadOptions,
    policy: IfcCsgFailurePolicy,
) -> Result<IfcLoadReport, IfcLoadError> {
    load_ifc_with_policy(
        bytes,
        options,
        IfcLoadPolicy {
            csg_failures: policy,
            ..Default::default()
        },
    )
}
/// Explicit opt-in load policies. Callers must surface returned diagnostics;
/// these policies do not repair geometry or restore ambiguous persistent IDs.
pub fn load_ifc_with_policy(
    bytes: &[u8],
    options: &IfcLoadOptions,
    policies: IfcLoadPolicy,
) -> Result<IfcLoadReport, IfcLoadError> {
    load_ifc_impl(bytes, options, policies, false, None)
}

/// Load for point continuity and verify whether geometry loss or an incomplete
/// CSG summary can be localized by replaying implicated product jobs. This leaves the
/// original IFClite geometry and diagnostics intact.
pub fn load_ifc_for_continuity(
    bytes: &[u8],
    options: &IfcLoadOptions,
    policies: IfcLoadPolicy,
) -> Result<IfcLoadReport, IfcLoadError> {
    load_ifc_impl(bytes, options, policies, true, None)
}

/// As [`load_ifc_for_continuity`], with cooperative cancellation. IFClite
/// checks between batches, not inside a product or its initial indexing.
/// Discard partial batches: they cannot establish a geometry baseline.
pub fn load_ifc_for_continuity_cancellable(
    bytes: &[u8],
    options: &IfcLoadOptions,
    policies: IfcLoadPolicy,
    cancel: &IfcLoadCancellation,
) -> Result<IfcLoadReport, IfcLoadError> {
    load_ifc_impl(bytes, options, policies, true, Some(cancel))
}

/// The source revision used by IFC projections, computed without meshing.
pub fn ifc_source_revision(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn load_ifc_impl(
    bytes: &[u8],
    options: &IfcLoadOptions,
    policies: IfcLoadPolicy,
    verify_scope: bool,
    cancellation: Option<&IfcLoadCancellation>,
) -> Result<IfcLoadReport, IfcLoadError> {
    let inactive = IfcLoadCancellation::default();
    let cancel = cancellation.unwrap_or(&inactive);
    cancel.check()?;
    let policy = policies.csg_failures;
    let source = &options.source;
    if [&source.identity, &source.coordinate_system]
        .iter()
        .any(|id| id.scheme.is_empty() || id.value.is_empty())
    {
        return Err(error("ifc.invalid_source", "Empty source/frame identity"));
    }
    let content = check_step_envelope_with_cancel(bytes, cancel)?;
    let mut request = ProcessingRequest::full_pass().instancing(false);
    if cancellation.is_some() {
        // full_pass otherwise processes every product in a single batch.
        request = request
            .batching(Batching::new(64, 64))
            .cancel(cancel.0.clone());
    }
    #[cfg(test)]
    crate::BACKEND_PASSES.with(|n| n.set(n.get() + 1));
    let prepare = || {
        cancel.check()?;
        let mut audit = crate::csg_scope::ScopeAudit::new(verify_scope);
        let result = process(content, &request, &mut audit);
        cancel.check()?;
        validate_backend_with_csg_policy(
            result.metadata.length_unit_refused,
            &result.stats,
            policy,
        )?;
        let mut quality = geometry_quality(&result.stats);
        let mut localized_loss = std::collections::BTreeSet::new();
        if verify_scope && policy == IfcCsgFailurePolicy::Warn && quality.unlocalized {
            if let Some(scope) = crate::csg_scope::verified_affected_products(
                content,
                &request,
                &result,
                &audit,
                &quality.affected_step_ids,
            ) {
                localized_loss.extend(scope.difference(&quality.affected_step_ids).copied());
                quality.affected_step_ids = scope;
                quality.unlocalized = false;
            }
        }
        cancel.check()?;
        Ok((result, quality, audit, localized_loss))
    };
    #[cfg(not(target_arch = "wasm32"))]
    let (result, geometry_quality, audit, localized_loss) =
        ifc_lite_processing::run_on_geometry_pool(prepare)
            .map_err(|e| error("ifc.geometry_failed", e.to_string()))??;
    #[cfg(target_arch = "wasm32")]
    let (result, geometry_quality, audit, localized_loss) = prepare()?;
    let mut diagnostics = backend_diagnostics(&result.stats);
    diagnostics.extend(localized_loss.into_iter().map(|step_id| IfcDiagnostic {
        code: "ifc.geometry_loss_object",
        message: format!(
            "IFClite removed degenerate triangles from product #{step_id}. Check its boundaries."
        ),
        object_step_id: Some(step_id),
    }));
    if policy == IfcCsgFailurePolicy::Warn
        && (result.stats.total_csg_failures > 0 || result.stats.products_with_failures > 0)
    {
        diagnostics.push(IfcDiagnostic {
            code: "ifc.csg_fallback",
            message: format!("IFClite reported {} CSG failures affecting {} products. Returned geometry was retained and may be inaccurate.", result.stats.total_csg_failures, result.stats.products_with_failures),
            object_step_id: None,
        });
        if let Some(details) = &result.stats.geometry_diagnostics {
            for host in details.worst_hosts.iter().filter(|h| h.csg_failures > 0) {
                diagnostics.push(IfcDiagnostic {
                    code: "ifc.csg_object",
                    message: format!(
                        "{} #{}: {} CSG failures ({}). Check openings and boundaries.",
                        host.ifc_type,
                        host.product_id,
                        host.csg_failures,
                        host.first_failure_label.as_deref().unwrap_or("unspecified")
                    ),
                    object_step_id: Some(host.product_id),
                });
            }
        }
    }
    let anchor = result.frame.to_world([0.; 3]);
    let world = result.frame.world_mapper();
    if anchor.iter().any(|p| !p.is_finite()) {
        return Err(error("ifc.invalid_geometry", "Nonfinite frame"));
    }
    let scale = result.metadata.length_unit_scale.unwrap_or(1.);
    if !scale.is_finite() || scale <= 0. {
        return Err(error("ifc.invalid_units", "Invalid length scale"));
    }
    let building_z = result
        .building_transform
        .as_ref()
        .and_then(|m| m.get(14))
        .copied()
        .unwrap_or(0.);
    let (project, storeys, ambiguous_global_ids, external_features) =
        crate::storeys::read_project_and_storeys(content, scale, building_z, cancel)?;
    if !ambiguous_global_ids.is_empty() {
        if policies.object_identity == IfcIdentityPolicy::RejectAmbiguous {
            return Err(error("ifc.invalid_source", "Duplicate GlobalId"));
        }
        diagnostics.push(IfcDiagnostic {
            code: "ifc.ambiguous_identity",
            message: format!("{} duplicate GlobalIds in the source; affected drawable objects use snapshot-local projection identities", ambiguous_global_ids.len()),
            object_step_id: None,
        });
    }
    let mut objects = BTreeMap::<u32, IfcObjectMetadata>::new();
    let mut converted = vec![];
    let index = std::sync::Arc::new(ifc_lite_core::decoder::build_entity_index(content));
    let mut decoder = ifc_lite_core::EntityDecoder::with_arc_index(content, index.clone());
    for mesh in result.meshes {
        cancel.check()?;
        if matches!(
            mesh.ifc_type.to_ascii_uppercase().as_str(),
            "IFCSPACE"
                | "IFCSPATIALZONE"
                | "IFCOPENINGELEMENT"
                | "IFCOPENINGSTANDARDCASE"
                | "IFCVOIDINGFEATURE"
                | "IFCVIRTUALELEMENT"
        ) {
            continue;
        }
        validate_buffers(&mesh.positions, &mesh.indices)?;
        if mesh.indices.is_empty() {
            continue;
        }
        let mut positions = Vec::with_capacity(mesh.positions.len());
        let mut bounds = Bounds3 {
            min_metres: [f64::INFINITY; 3],
            max_metres: [f64::NEG_INFINITY; 3],
        };
        for point in mesh.positions.as_chunks::<3>().0 {
            let p = world(std::array::from_fn(|k| point[k] as f64 + mesh.origin[k]));
            for k in 0..3 {
                let v = (p[k] - anchor[k]) as f32;
                if !v.is_finite() {
                    return Err(error(
                        "ifc.invalid_geometry",
                        "Nonfinite evaluated position",
                    ));
                }
                positions.push(v);
                bounds.min_metres[k] = bounds.min_metres[k].min(v as f64);
                bounds.max_metres[k] = bounds.max_metres[k].max(v as f64);
            }
        }
        let object = objects
            .entry(mesh.express_id)
            .or_insert_with(|| IfcObjectMetadata {
                step_id: mesh.express_id,
                global_id: mesh
                    .global_id
                    .as_deref()
                    .and_then(crate::storeys::global_id)
                    .or_else(|| {
                        decoder
                            .decode_by_id(mesh.express_id)
                            .ok()
                            .and_then(|e| e.get_string(0).and_then(crate::storeys::global_id))
                    }),
                ifc_type: mesh.ifc_type.to_ascii_uppercase(),
                bounds_local_metres: None,
            });
        if let Some(old) = &mut object.bounds_local_metres {
            for k in 0..3 {
                old.min_metres[k] = old.min_metres[k].min(bounds.min_metres[k]);
                old.max_metres[k] = old.max_metres[k].max(bounds.max_metres[k]);
            }
        } else {
            object.bounds_local_metres = Some(bounds);
        }
        converted.push((mesh.express_id, positions, mesh.indices));
    }
    let object_handles: BTreeMap<_, _> =
        objects.keys().enumerate().map(|(i, id)| (*id, i)).collect();
    let meshes = converted
        .into_iter()
        .map(|(id, positions, indices)| IfcMesh {
            object: object_handles[&id],
            positions,
            indices,
        })
        .collect();
    // Each product has an independent certificate. Share only the immutable
    // STEP offsets and audited receipts. The indexed iterator preserves the
    // ordered object table, regardless of the geometry pool's scheduling.
    let products: Vec<_> = objects.keys().copied().collect();
    let certify = |decoder: &mut ifc_lite_core::EntityDecoder<'_>, &id: &u32| {
        if cancel.is_cancelled() {
            return None;
        }
        let product = decoder.decode_by_id(id).ok()?;
        let explicit_body = external_features
            .as_ref()
            .is_some_and(|hosts| !hosts.contains(&id))
            && audit.complete_product(id);
        crate::feature_orientation::certified(
            &product,
            decoder,
            explicit_body.then_some(scale),
            &index,
        )
    };
    #[cfg(not(target_arch = "wasm32"))]
    let source_geometry = if verify_scope && products.len() >= 64 {
        use rayon::prelude::*;
        ifc_lite_processing::run_on_geometry_pool(|| {
            products
                .par_iter()
                .with_min_len(16)
                .map_init(
                    || ifc_lite_core::EntityDecoder::with_arc_index(content, index.clone()),
                    certify,
                )
                .collect()
        })
        .map_err(|e| error("ifc.geometry_failed", e.to_string()))?
    } else {
        products
            .iter()
            .map(|id| certify(&mut decoder, id))
            .collect()
    };
    #[cfg(target_arch = "wasm32")]
    let source_geometry = products
        .iter()
        .map(|id| certify(&mut decoder, id))
        .collect();
    cancel.check()?;
    let revision = ifc_source_revision(bytes);
    cancel.check()?;
    Ok(IfcLoadReport {
        model: PreparedIfc {
            geometry_quality,
            meshes,
            source_geometry,
            features: std::sync::OnceLock::new(),
            objects: objects.into_values().collect(),
            storeys,
            anchor,
            revision,
            project,
            source: source.clone(),
            csg_failure_policy: policy,
            ambiguous_global_ids,
        },
        diagnostics,
    })
}
