use bim_drawing::{compare::*, input::*, output::*};
use bim_drawing_ifc::*;
use std::collections::HashSet;

pub struct Capture {
    pub view: ComparisonView,
    pub features: FeatureEvidenceSet,
    pub warnings: Vec<String>,
}

pub fn id(scheme: &str, value: &str) -> PersistentId {
    PersistentId {
        scheme: scheme.into(),
        value: value.into(),
    }
}

pub fn policy() -> ComparisonPolicy {
    let mut policy = ComparisonPolicy::unchanged_visible_v1();
    policy.allowed_generation_pairs[0].previous.revision = "4".into();
    policy.allowed_generation_pairs[0].current.revision = "4".into();
    policy
}

pub fn load(bytes: &[u8]) -> Result<IfcLoadReport, IfcLoadError> {
    load_ifc_for_continuity(
        bytes,
        &IfcLoadOptions {
            source: IfcSourceDescriptor {
                identity: id("trial.source", "ifc"),
                coordinate_system: id("trial.frame", "world"),
            },
            profile: IfcPreparationProfile::OcsCompatibleV1,
        },
        IfcLoadPolicy {
            csg_failures: IfcCsgFailurePolicy::Warn,
            object_identity: IfcIdentityPolicy::AllowSnapshotLocal,
        },
    )
}

pub fn capture(bytes: &[u8], revision: &str, cut: f64, depth: f64) -> Result<Capture, String> {
    let imported = load(bytes).map_err(|e| format!("{}: {}", e.code, e.message))?;
    let model = imported.model;
    let prepared = model
        .prepare_plan(&PlanPreparation {
            cut_elevation_metres: cut,
            depth_metres: depth,
            boundary_margin_metres: 1e-4,
            selection: GeometrySelection::DepthRange,
        })
        .map_err(|e| format!("{e:?}"))?;
    let report = prepared
        .project_with_profile(
            ProjectionProfile::Current,
            PersistentIdRef {
                scheme: "trial.result",
                value: revision,
            },
            None,
            &ProjectionOptions {
                identity_policy: IdentityPolicy::AllowSnapshotLocalObjects,
                tolerances: GeometryTolerances {
                    edge_snap_metres: 1e-4,
                    min_segment_metres: 1e-4,
                    crease_angle_radians: 20_f64.to_radians(),
                },
                visibility: DepthRasterOptions {
                    long_side_pixels: 2048,
                    min_pixel_metres: 1e-4,
                    absolute_bias_metres: 0.001,
                    pixel_bias: 0.,
                },
            },
        )
        .map_err(|e| format!("{:?}", e.diagnostics))?;
    let qualified = &report.view;
    assert_eq!(qualified.sources.len(), 1);
    let quality = model.geometry_quality();
    let affected: HashSet<_> = model
        .objects()
        .iter()
        .filter(|o| quality.affected_step_ids.contains(&o.step_id))
        .filter_map(|o| o.global_id.as_deref())
        .collect();
    let problem_bounds: Vec<_> = quality
        .affected_step_ids
        .iter()
        .map(|step_id| {
            model
                .objects()
                .iter()
                .find(|o| o.step_id == *step_id)
                .and_then(|o| o.bounds_local_metres.as_ref())
        })
        .collect();
    let unbounded_warning = problem_bounds.iter().any(Option::is_none);
    let local_cut = cut - model.frame_origin_metres()[2];
    let occluder_bounds: Vec<_> = problem_bounds
        .iter()
        .flatten()
        .filter(|bounds| {
            bounds.min_metres[2] <= local_cut + 1e-4
                && bounds.max_metres[2] >= local_cut - depth - 1e-4
        })
        .collect();
    let warnings: HashSet<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.severity != Severity::Info)
        .filter_map(|d| match &d.target {
            DiagnosticTarget::Object(k) => Some(k.clone()),
            _ => None,
        })
        .collect();
    let global_warning = report.diagnostics.iter().any(|d| {
        d.severity != Severity::Info
            && d.code != "identity.snapshot_local"
            && !matches!(&d.target, DiagnosticTarget::Object(_))
    });
    let keys = qualified
        .objects
        .iter()
        .map(|o| ObjectKey {
            identity: o.identity.clone(),
            source: qualified.sources[o.source.0].identity.clone(),
        })
        .collect::<Vec<_>>();
    let objects=qualified.coverage.iter().map(|c| {
        let key=keys[c.object.0].clone();
        let geometry_problem=matches!(&key.identity, Identity::Persistent(p) if affected.contains(p.value.as_str()));
        let eligibility=if geometry_problem || warnings.contains(&key) {
            LineEligibility::Ineligible(IneligibilityReason::UncertainSupport)
        } else {LineEligibility::Eligible};
        ComparisonObject{key,eligibility,cut:c.cut,projection:c.projection,occlusion:c.occlusion}
    }).collect();
    let offset = qualified.generation.scene_frame.origin_metres;
    let lines = qualified
        .segments
        .iter()
        .map(|line| {
            let mut seen = HashSet::<ComparisonContributor>::new();
            ComparisonLine {
                ends_metres: line
                    .ends_metres
                    .map(|p| [p[0] + offset[0], p[1] + offset[1]]),
                role: line.role,
                contributors: line
                    .contributors
                    .iter()
                    .map(|i| {
                        let a = &qualified.attributions[i.0];
                        ComparisonContributor {
                            object: keys[a.origin.object.0].clone(),
                            part: a.origin.part.clone(),
                            material: a.origin.material.map(|m| {
                                let m = &qualified.materials[m.0];
                                ScopedIdentity {
                                    source: qualified.sources[m.source.0].identity.clone(),
                                    identity: m.identity.clone(),
                                }
                            }),
                            kind: a.kind,
                            presentation: a.presentation.clone(),
                        }
                    })
                    .filter(|contributor| seen.insert(contributor.clone()))
                    .collect(),
                eligibility: if global_warning
                    || (line.role == ProjectionRole::Projected
                        && occluder_bounds
                            .iter()
                            .any(|b| overlaps_warning(line.ends_metres, b)))
                {
                    LineEligibility::Ineligible(IneligibilityReason::UncertainSupport)
                } else {
                    LineEligibility::Eligible
                },
                presentation: Presentation {
                    tone: Tone::Normal,
                    style: None,
                },
            }
        })
        .collect();
    let g = &qualified.generation;
    let mut frame = g.view.clone();
    frame.frame.origin_metres = [0., 0., cut];
    let stamp = |value| PolicyStamp {
        identity: id("trial.policy", value),
        revision: "1".into(),
        configuration: "trial-v4".into(),
    };
    let view = ComparisonView {
        result_id: g.result_id.clone(),
        snapshot_contract_version: g.generator.output_contract_version,
        context: ComparisonContext {
            coordinate_system: id("trial.frame", "world"),
            view: frame,
            generation: g.generator.clone(),
            preparation: stamp("ifclite30"),
            selection: stamp("depth-range"),
            materialization: stamp("headless-metres"),
            recipe: stamp("ifc-plan"),
            projection_configuration: "v4-bias-1mm".into(),
            scene_revision: g.scene_revision.clone(),
            preparation_revision: g.preparation.revision.clone(),
        },
        sources: qualified.sources.clone(),
        objects,
        lines,
        completion: qualified.completion,
        preparation: if quality.unlocalized || global_warning || unbounded_warning {
            PreparationQualification::UnlocalizedFailure
        } else {
            PreparationQualification::Qualified
        },
    };
    validate_snapshot(&view).map_err(|e| e.to_string())?;
    let captured_objects: HashSet<_> = view.objects.iter().map(|o| &o.key).collect();
    let mut features =
        model.feature_evidence(view.result_id.clone(), view.sources[0].identity.clone());
    features
        .objects
        .retain(|e| captured_objects.contains(&e.object));
    let warnings = imported
        .diagnostics
        .into_iter()
        .map(|d| format!("{}: {}", d.code, d.message))
        .chain(
            report
                .diagnostics
                .into_iter()
                .map(|d| format!("{}: {}", d.code, d.message)),
        )
        .collect();
    Ok(Capture {
        view,
        features,
        warnings,
    })
}

// A localized preparation failure can affect projected support outside the
// failed object's own strokes. Exclude overlapping candidate strokes in this
// trial before accepting individual points. A missing host bound blocks the trial.
fn overlaps_warning([a, b]: [[f64; 2]; 2], bounds: &Bounds3) -> bool {
    (0..2).all(|axis| {
        a[axis].max(b[axis]) >= bounds.min_metres[axis] - 1e-4
            && a[axis].min(b[axis]) <= bounds.max_metres[axis] + 1e-4
    })
}

pub fn object(id: &Identity) -> Option<&str> {
    match id {
        Identity::Persistent(p) => Some(p.value.as_str()),
        _ => None,
    }
}
