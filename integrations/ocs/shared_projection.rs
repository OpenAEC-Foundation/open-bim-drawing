// Evaluation adapter for Open CAD Studio's pinned IFC2PLAN model.
// Copyright 2026 Bjorn Fidder. LGPL-3.0-or-later.
use super::{PlanLine, PlanModel, CUT_LAYER, PROJECTION_LAYER};
use bim_drawing::{input::*, output::*, project};
use std::collections::{BTreeMap, HashMap};

fn id<'a>(scheme: &'a str, value: &'a str) -> PersistentIdRef<'a> {
    PersistentIdRef { scheme, value }
}

struct Scene<'a> {
    model: &'a PlanModel,
    file: &'a str,
    objects: Vec<(u32, String)>,
    object_handles: BTreeMap<u32, usize>,
}

impl ProjectionScene for Scene<'_> {
    fn revision(&self) -> &str {
        &self.model.revision
    }
    fn frame(&self) -> SceneFrameRef<'_> {
        SceneFrameRef {
            coordinate_system: id("ocs.ifc.frame", self.file),
            origin_metres: self.model.anchor,
        }
    }
    fn source_count(&self) -> usize {
        1
    }
    fn source(&self, h: SourceHandle) -> Option<SourceRef<'_>> {
        (h.0 == 0).then_some(SourceRef {
            identity: id("ocs.ifc.input", self.file),
            revision: &self.model.revision,
        })
    }
    fn object_count(&self) -> usize {
        self.objects.len()
    }
    fn object(&self, h: ObjectHandle) -> Option<ObjectRef<'_>> {
        let (step, local) = self.objects.get(h.0)?;
        let element = self.model.sources.get(step)?;
        Some(ObjectRef {
            source: SourceHandle(0),
            identity: element
                .global_id
                .as_deref()
                .map(|v| IdentityRef::Persistent(id("ifc.globalid", v)))
                .unwrap_or(IdentityRef::SnapshotLocal(local)),
        })
    }
    fn material_count(&self) -> usize {
        0
    }
    fn material(&self, _: MaterialHandle) -> Option<MaterialRef<'_>> {
        None
    }
    fn mesh_count(&self) -> usize {
        self.model.meshes.len()
    }
    fn mesh(&self, h: MeshHandle) -> Option<MeshRef<'_>> {
        let mesh = self.model.meshes.get(h.0)?;
        Some(MeshRef {
            positions: PositionBuffer::F32(&mesh.positions),
            indices: &mesh.indices,
        })
    }
    fn batch_count(&self) -> usize {
        self.model.meshes.len()
    }
    fn batch(&self, h: BatchHandle) -> Option<BatchRef<'_>> {
        let mesh = self.model.meshes.get(h.0)?;
        Some(BatchRef {
            mesh: MeshHandle(h.0),
            triangles: 0..mesh.indices.len() / 3,
            object: ObjectHandle(*self.object_handles.get(&mesh.source)?),
            part: None,
            material: None,
            placement: Placement {
                metres_per_unit: 1.,
                linear: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
                translation_metres: [0.; 3],
            },
            participation: Participation {
                cut: true,
                project: true,
                occlude: true,
            },
            presentation: PresentationRef {
                tone: Tone::Normal,
                cut_style: None,
                projected_style: None,
            },
            seam_group: None,
        })
    }
}

pub(super) fn drawing_lines(
    model: &PlanModel,
    file: &str,
    cut: f64,
    depth: f64,
) -> Result<Vec<PlanLine>, String> {
    let file = if file.is_empty() {
        "ocs-preview-input"
    } else {
        file
    };
    let objects: Vec<_> = model
        .sources
        .keys()
        .map(|&step| (step, format!("step:{step}")))
        .collect();
    let object_handles = objects
        .iter()
        .enumerate()
        .map(|(i, (step, _))| (*step, i))
        .collect();
    let scene = Scene {
        model,
        file,
        objects,
        object_handles,
    };
    let view = OrthographicView {
        frame: ViewFrame {
            origin_metres: [0., 0., cut - model.anchor[2]],
            right: [1., 0., 0.],
            up: [0., 1., 0.],
            forward: [0., 0., -1.],
        },
        depth_metres: depth,
        crop: None,
    };
    let options = ProjectionOptions {
        identity_policy: IdentityPolicy::AllowSnapshotLocalObjects,
        tolerances: GeometryTolerances {
            edge_snap_metres: 1e-4,
            min_segment_metres: 1e-4,
            crease_angle_radians: 20f64.to_radians(),
        },
        visibility: DepthRasterOptions {
            long_side_pixels: 2048,
            min_pixel_metres: 1e-4,
            absolute_bias_metres: 0.02,
            pixel_bias: 4.,
        },
    };
    let report = project(ProjectionRequest {
        input: ProjectionInput {
            scene: &scene,
            view: &view,
            options: &options,
        },
        context: ProjectionContextRef {
            result_id: id("ocs.preview.result", &model.revision),
            view_id: None,
            preparation: RevisionedIdRef {
                identity: id("ocs.preview.preparation", "ifc-lite-plan-model"),
                revision: "1",
            },
            style_catalog: None,
        },
        evidence: EvidenceMode::None,
    })
    .map_err(|e| {
        format!(
            "Shared projection failed: {}",
            e.diagnostics
                .iter()
                .map(|d| format!("{}: {}", d.code, d.message))
                .collect::<Vec<_>>()
                .join("; ")
        )
    })?;
    // Keep diagnostics visible without logging millions of individual edges.
    let mut counts = BTreeMap::<&str, usize>::new();
    for d in &report.diagnostics {
        *counts.entry(&d.code).or_default() += 1;
    }
    for (code, count) in counts {
        log::warn!("bim-drawing preview: {code} ({count})");
    }
    log::info!(
        "bim-drawing preview: {} segments, semantic profile {}",
        report.view.segments.len(),
        report.view.generation.generator.semantics.revision
    );
    let mut lines: Vec<PlanLine> = vec![];
    let mut lookup = HashMap::new();
    // Preserve OCS's CAD-level exact-endpoint cut precedence; no f32 output conversion.
    for role in [ProjectionRole::Cut, ProjectionRole::Projected] {
        for segment in report.view.segments.iter().filter(|s| s.role == role) {
            let [from, to] = segment.ends_metres;
            let key = |p: [f64; 2]| p.map(|v| (v * 1_000_000.).round() as i64);
            let ends = [key(from), key(to)];
            if ends[0] == ends[1] {
                continue;
            }
            let sources: Vec<_> = segment
                .contributors
                .iter()
                .map(|c| scene.objects[report.view.attributions[c.0].origin.object.0].0)
                .collect();
            if sources.is_empty() {
                return Err("A shared plan line has no IFC source".into());
            }
            let i = *lookup
                .entry((ends[0].min(ends[1]), ends[0].max(ends[1])))
                .or_insert(lines.len());
            if i == lines.len() {
                let mm = |p: [f64; 2]| {
                    [
                        (p[0] + model.anchor[0]) * 1000.,
                        (p[1] + model.anchor[1]) * 1000.,
                        0.,
                    ]
                };
                lines.push(PlanLine {
                    start: mm(from),
                    end: mm(to),
                    layer: if role == ProjectionRole::Cut {
                        CUT_LAYER
                    } else {
                        PROJECTION_LAYER
                    },
                    sources,
                });
            } else {
                lines[i].sources.extend(sources);
            }
        }
    }
    for l in &mut lines {
        l.sources.sort_unstable();
        l.sources.dedup();
    }
    if lines.is_empty() {
        return Err("No lines at this cut height or within the view depth.".into());
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ifc_plan::{entities, load_model, source, IfcElement, Mesh, PROJECTION_LAYER};
    use std::collections::BTreeMap;

    fn quad() -> PlanModel {
        PlanModel {
            meshes: vec![
                Mesh {
                    source: 7,
                    positions: vec![0., 0., -1., 1., 0., -1., 1., 1., -1., 0., 1., -1.],
                    indices: vec![0, 1, 2],
                },
                Mesh {
                    source: 7,
                    positions: vec![0., 0., -1., 1., 0., -1., 1., 1., -1., 0., 1., -1.],
                    indices: vec![0, 2, 3],
                },
            ],
            anchor: [1_000_000., 2_000_000., 100.],
            storeys: vec![],
            project_global_id: Some("0000000000000000000001".into()),
            revision: "adapter-test".into(),
            sources: BTreeMap::from([(
                7,
                IfcElement {
                    global_id: Some("0000000000000000000007".into()),
                    ifc_type: "IFCWALL".into(),
                },
            )]),
        }
    }

    #[test]
    fn shared_batches_keep_one_object_and_external_millimetres() {
        let lines = drawing_lines(&quad(), "quad.ifc", 100., 2.).unwrap();
        assert_eq!(lines.len(), 4, "shared diagonal must disappear");
        assert!(lines
            .iter()
            .all(|l| l.layer == PROJECTION_LAYER && l.sources == [7]));
        let points: Vec<_> = lines.iter().flat_map(|l| [l.start, l.end]).collect();
        for (axis, low, high) in [
            (0, 1_000_000_000., 1_000_001_000.),
            (1, 2_000_000_000., 2_000_001_000.),
        ] {
            assert!(
                (points.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min) - low).abs() < 0.01
            );
            assert!(
                (points
                    .iter()
                    .map(|p| p[axis])
                    .fold(f64::NEG_INFINITY, f64::max)
                    - high)
                    .abs()
                    < 0.01
            );
        }
    }

    #[test]
    fn shared_local_identity_still_preserves_ocs_xdata() {
        let mut model = quad();
        model.sources.get_mut(&7).unwrap().global_id = None;
        let lines = entities(&model, "quad.ifc", 100., 2.).unwrap();
        assert_eq!(lines.len(), 4);
        for line in lines {
            let data = source::read(line.common()).unwrap();
            assert_eq!(data.elements.len(), 1);
            assert_eq!(data.elements[0].step_id, 7);
        }
    }

    #[test]
    fn shared_real_ifc_two_walls_preserves_source_and_scale() {
        let model = load_model(super::super::TWO_WALLS_FIXTURE).unwrap();
        let lines = entities(&model, "two-walls.ifc", 1.2, 2.).unwrap();
        assert!(!lines.is_empty());
        let ids: std::collections::BTreeSet<_> = lines
            .iter()
            .flat_map(|l| {
                source::read(l.common())
                    .unwrap()
                    .elements
                    .into_iter()
                    .map(|e| e.step_id)
            })
            .collect();
        assert_eq!(ids, std::collections::BTreeSet::from([40, 41]));
        let geometry = drawing_lines(&model, "two-walls.ifc", 1.2, 2.).unwrap();
        let points: Vec<_> = geometry.iter().flat_map(|l| [l.start, l.end]).collect();
        let min = points.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        let max = points
            .iter()
            .map(|p| p[0])
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            (min + 100.).abs() < 0.05 && (max - 6100.).abs() < 0.05,
            "{min}..{max}"
        );
    }

    #[test]
    fn shared_invalid_depth_does_not_fall_back() {
        assert!(drawing_lines(&quad(), "quad.ifc", 100., 0.).is_err());
    }

    fn assert_covered(expected: &[PlanLine], actual: &[PlanLine]) {
        // Compare full collinear interval coverage, not endpoint subdivision/count.
        let tolerance = 0.1; // CAD millimetres: the declared 1e-4 metre comparison scale.
        for line in expected {
            let a = line.start;
            let b = line.end;
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            let dir = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
            let mut intervals: Vec<_> = actual
                .iter()
                // Consolidated cut spans can now exactly match a projected span,
                // so OCS's cut-first endpoint rule removes that duplicate. A cut
                // may cover a legacy projected line, never the other way round.
                .filter(|other| {
                    (other.layer == line.layer
                        || (line.layer == PROJECTION_LAYER && other.layer == CUT_LAYER))
                        && other.sources == line.sources
                })
                .filter_map(|other| {
                    let points = [other.start, other.end];
                    if points.iter().any(|p| {
                        ((p[0] - a[0]) * dir[1] - (p[1] - a[1]) * dir[0]).abs() > tolerance
                    }) {
                        return None;
                    }
                    let t = points.map(|p| (p[0] - a[0]) * dir[0] + (p[1] - a[1]) * dir[1]);
                    Some((t[0].min(t[1]), t[0].max(t[1])))
                })
                .collect();
            intervals.sort_by(|x, y| x.0.total_cmp(&y.0));
            let mut covered = 0.;
            for (lo, hi) in intervals {
                if lo > covered + tolerance {
                    break;
                }
                if hi > covered {
                    covered = hi;
                }
            }
            assert!(
                covered >= len - tolerance,
                "Missing {:?} {:?} {:?} -> {:?}: covered {covered} of {len}",
                line.layer,
                line.sources,
                a,
                b
            );
        }
    }

    #[test]
    fn shared_real_ifc_matches_legacy_line_and_source_coverage() {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/ifc-xref");
        for file in ["two-walls.ifc", "wall-with-opening.ifc", "wall-moved.ifc"] {
            let model = load_model(&std::fs::read(root.join(file)).unwrap()).unwrap();
            for cut in [0.8, 1.2, 2.4] {
                let high = (cut - model.anchor[2]) as f32;
                let legacy = super::super::drawing_lines(
                    super::super::section::plan_at(&model.meshes, high - 3., high),
                    model.anchor,
                )
                .unwrap();
                let shared = drawing_lines(&model, file, cut, 3.).unwrap();
                assert_covered(&legacy, &shared);
                assert_covered(&shared, &legacy);
            }
        }
    }
}
