mod cut;
mod edges;
pub(crate) mod source;
pub(crate) struct RawSegment {
    pub ends: [[f64; 3]; 2],
    pub contributors: Vec<AttributionIndex>,
}
pub(crate) struct StageOutput {
    pub segments: Vec<RawSegment>,
    pub diagnostics: Vec<Diagnostic>,
}
pub(crate) fn length([a, b]: [[f64; 3]; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}
use crate::{input::*, output::*, validate::failure};
pub(crate) fn project(r: &ProjectionRequest<'_>) -> ProjectionResult {
    let s = r.input.scene;
    if (0..s.batch_count()).any(|i| {
        let b = s.batch(BatchHandle(i)).unwrap();
        !b.triangles.is_empty() && b.participation.occlude
    }) {
        return Err(failure(
            r,
            "input.unsupported_request",
            "Geometry stages are not yet implemented",
        ));
    }
    let mut t = source::build_tables(s);
    let stage = cut::cut(r, &mut t)?;
    let mut diagnostics = stage.diagnostics;
    let projected = edges::feature_edges(r, &mut t)?;
    diagnostics.extend(projected.diagnostics);
    let segments: Vec<_> = stage
        .segments
        .into_iter()
        .map(|s| (s, ProjectionRole::Cut))
        .chain(
            projected
                .segments
                .into_iter()
                .map(|s| (s, ProjectionRole::Projected)),
        )
        .map(|(s, role)| DrawingSegment {
            ends_metres: s.ends.map(|p| [p[0], p[1]]),
            role,
            contributors: s.contributors,
        })
        .collect();
    let bounds = segments
        .iter()
        .flat_map(|s| s.ends_metres)
        .fold(None, |b: Option<Bounds2>, p| {
            Some(match b {
                None => Bounds2 {
                    min_metres: p,
                    max_metres: p,
                },
                Some(b) => Bounds2 {
                    min_metres: std::array::from_fn(|k| b.min_metres[k].min(p[k])),
                    max_metres: std::array::from_fn(|k| b.max_metres[k].max(p[k])),
                },
            })
        });
    let mut coverage: Vec<_> = (0..s.object_count())
        .map(|i| ObjectCoverage {
            object: ObjectIndex(i),
            cut: WorkStatus::NotRequested,
            projection: WorkStatus::NotRequested,
            occlusion: WorkStatus::NotRequested,
        })
        .collect();
    let mut locals = std::collections::HashSet::new();
    for i in 0..s.batch_count() {
        let b = s.batch(BatchHandle(i)).unwrap();
        let c = &mut coverage[b.object.0];
        if b.participation.cut {
            c.cut = WorkStatus::Complete;
        }
        if b.participation.project {
            c.projection = WorkStatus::Complete;
        }
        if b.participation.occlude {
            c.occlusion = WorkStatus::Complete;
        }
        if (b.participation.cut || b.participation.project || b.participation.occlude)
            && matches!(t.objects[b.object.0].identity, Identity::SnapshotLocal(_))
            && locals.insert(b.object.0)
        {
            let o = &t.objects[b.object.0];
            diagnostics.push(Diagnostic {
                code: "identity.snapshot_local".into(),
                message: "Object identity is local to this snapshot".into(),
                severity: Severity::Warning,
                stage: DiagnosticStage::Input,
                target: DiagnosticTarget::Object(ObjectKey {
                    source: t.sources[o.source.0].identity.clone(),
                    identity: o.identity.clone(),
                }),
            });
        }
    }
    let f = s.frame();
    Ok(ProjectionReport {
        view: ProjectedView {
            generation: GenerationContext {
                result_id: r.context.result_id.into(),
                view_id: r.context.view_id.map(Into::into),
                scene_revision: s.revision().into(),
                preparation: (&r.context.preparation).into(),
                style_catalog: r.context.style_catalog.as_ref().map(Into::into),
                scene_frame: SceneFrame {
                    coordinate_system: f.coordinate_system.into(),
                    origin_metres: f.origin_metres,
                },
                view: r.input.view.clone(),
                options: r.input.options.clone(),
                generator: GeneratorStamp {
                    implementation: RevisionedId {
                        identity: PersistentId {
                            scheme: "crate".into(),
                            value: "bim-drawing".into(),
                        },
                        revision: env!("CARGO_PKG_VERSION").into(),
                    },
                    semantics: RevisionedId {
                        identity: PersistentId {
                            scheme: "bim-drawing".into(),
                            value: "downward-plan".into(),
                        },
                        revision: "1".into(),
                    },
                    output_contract_version: 1,
                },
                evidence: r.evidence,
            },
            sources: t.sources,
            objects: t.objects,
            materials: t.materials,
            attributions: t.attributions,
            segments,
            derivations: None,
            bounds,
            coverage,
            completion: Completion::Complete,
            visibility: VisibilityEvaluation::NotNeeded,
        },
        diagnostics,
    })
}
