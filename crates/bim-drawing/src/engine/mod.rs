pub(crate) mod source;
use crate::{input::*, output::*, validate::failure};
pub(crate) fn project(r: &ProjectionRequest<'_>) -> ProjectionResult {
    let s = r.input.scene;
    if (0..s.batch_count()).any(|i| {
        let b = s.batch(BatchHandle(i)).unwrap();
        !b.triangles.is_empty()
            && (b.participation.cut || b.participation.project || b.participation.occlude)
    }) {
        return Err(failure(
            r,
            "input.unsupported_request",
            "Geometry stages are not yet implemented",
        ));
    }
    let t = source::build_tables(s);
    let coverage = (0..s.object_count())
        .map(|i| ObjectCoverage {
            object: ObjectIndex(i),
            cut: WorkStatus::NotRequested,
            projection: WorkStatus::NotRequested,
            occlusion: WorkStatus::NotRequested,
        })
        .collect();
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
            segments: vec![],
            derivations: None,
            bounds: None,
            coverage,
            completion: Completion::Complete,
            visibility: VisibilityEvaluation::NotNeeded,
        },
        diagnostics: vec![],
    })
}
