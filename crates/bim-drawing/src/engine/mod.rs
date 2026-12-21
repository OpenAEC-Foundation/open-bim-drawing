mod consolidate;
#[cfg(test)]
mod contour_visibility_probe;
mod cut;
mod edges;
mod edges_current;
pub(crate) mod legacy_ocs;
pub(crate) mod source;
mod visibility;
mod visibility_current;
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
    project_scoped(r)
}
pub(crate) fn project_current(r: &ProjectionRequest<'_>) -> ProjectionResult {
    let mut tables = source::build_tables(r.input.scene);
    let cut = cut::cut(r, &mut tables)?;
    let candidates = edges_current::feature_edges(r, &mut tables)?;
    let visible = visibility_current::visible(r, candidates.stage.segments)?;
    let consolidated = consolidate::consolidate(r, cut.segments, visible.stage.segments, &tables)?;
    let mut diagnostics = cut.diagnostics;
    diagnostics.extend(candidates.stage.diagnostics);
    diagnostics.extend(visible.stage.diagnostics);
    diagnostics.extend(consolidated.diagnostics);
    let mut report = finish(
        r,
        tables,
        consolidated.segments,
        diagnostics,
        visible.evaluation,
        if r.input.view.frame.is_vertical() {
            "vertical-view"
        } else {
            "downward-plan"
        },
        if r.input.view.frame.is_vertical() {
            "1"
        } else {
            "4"
        },
    )?;
    report.view.generation.generator.output_contract_version = 2;
    for object in candidates.incomplete_objects {
        report.view.coverage[object].projection = WorkStatus::Incomplete;
        report.view.completion = Completion::Partial;
    }
    Ok(report)
}
fn project_scoped(r: &ProjectionRequest<'_>) -> ProjectionResult {
    let mut tables = source::build_tables(r.input.scene);
    let cut = cut::cut(r, &mut tables)?;
    let candidates = edges::feature_edges(r, &mut tables)?;
    let visible = visibility::visible(r, candidates.segments)?;
    let consolidated = consolidate::consolidate(r, cut.segments, visible.stage.segments, &tables)?;
    let mut diagnostics = cut.diagnostics;
    diagnostics.extend(candidates.diagnostics);
    diagnostics.extend(visible.stage.diagnostics);
    diagnostics.extend(consolidated.diagnostics);
    finish(
        r,
        tables,
        consolidated.segments,
        diagnostics,
        visible.evaluation,
        "downward-plan",
        "2",
    )
}

fn finish(
    r: &ProjectionRequest<'_>,
    mut t: source::SourceTables,
    mut segments: Vec<DrawingSegment>,
    mut diagnostics: Vec<Diagnostic>,
    visibility: VisibilityEvaluation,
    semantics: &str,
    revision: &str,
) -> ProjectionResult {
    let s = r.input.scene;
    // Default output retains only visible attribution, not a candidate archive.
    let used: std::collections::BTreeSet<_> = segments
        .iter()
        .flat_map(|s| s.contributors.iter().map(|c| c.0))
        .collect();
    let mut remap = vec![0; t.attributions.len()];
    let mut kept = Vec::with_capacity(used.len());
    for (i, a) in std::mem::take(&mut t.attributions).into_iter().enumerate() {
        if used.contains(&i) {
            remap[i] = kept.len();
            kept.push(a);
        }
    }
    t.attributions = kept;
    for segment in &mut segments {
        for contributor in &mut segment.contributors {
            contributor.0 = remap[contributor.0];
        }
    }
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
                        revision: env!("BIM_DRAWING_BUILD_REVISION").into(),
                    },
                    semantics: RevisionedId {
                        identity: PersistentId {
                            scheme: "bim-drawing".into(),
                            value: semantics.into(),
                        },
                        revision: revision.into(),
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
            visibility,
        },
        diagnostics,
    })
}
