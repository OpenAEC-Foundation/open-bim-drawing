use crate::*;
use bim_drawing::{input::*, output::*};
use sha2::{Digest, Sha256};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometrySelection {
    All,
    DepthRange,
}
pub struct PlanPreparation {
    pub cut_elevation_metres: f64,
    pub depth_metres: f64,
    pub boundary_margin_metres: f64,
    pub selection: GeometrySelection,
}
#[derive(Debug)]
pub struct PlanPreparationError {
    pub code: &'static str,
    pub message: String,
}
pub struct SelectionReport {
    pub total_objects: usize,
    pub selected_objects: usize,
    pub selected_batches: usize,
    pub selected_triangles: usize,
    pub excluded_outside_depth: Vec<ObjectHandle>,
    pub retained_unknown_bounds: Vec<ObjectHandle>,
}
pub struct PreparedPlan<'a> {
    model: &'a PreparedIfc,
    meshes: Vec<usize>,
    locals: Vec<String>,
    persistent: Vec<bool>,
    view: OrthographicView,
    cut: bool,
    selection: GeometrySelection,
    revision: String,
    report: SelectionReport,
}
impl PreparedIfc {
    /// Section or elevation in the prepared local metre frame. The line
    /// is unbounded, the viewing slab begins on the plane and extends
    /// along forward. Elevations participate in visibility without cut ink.
    pub fn prepare_vertical(
        &self,
        frame: ViewFrame,
        depth: f64,
        cut: bool,
    ) -> Result<PreparedPlan<'_>, PlanPreparationError> {
        if !frame.is_vertical() || !frame.origin_metres.iter().all(|v| v.is_finite()) {
            return Err(PlanPreparationError {
                code: "ifc.invalid_view",
                message: "Invalid vertical frame".into(),
            });
        }
        // Reuse the full object table and immutable mesh references. A
        // horizontal storey range would exclude valid vertical occluders.
        let mut p = self.prepare_plan(&PlanPreparation {
            cut_elevation_metres: self.anchor[2],
            depth_metres: depth,
            boundary_margin_metres: 0.,
            selection: GeometrySelection::All,
        })?;
        let key = format!(
            "vertical-v1|{}|{:?}|{:?}|{}",
            p.revision,
            frame.origin_metres.map(f64::to_bits),
            frame.right.map(f64::to_bits),
            cut
        );
        p.revision = Sha256::digest(key.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        p.view.frame = frame;
        p.cut = cut;
        Ok(p)
    }

    pub fn vertical_index(
        &self,
        frame: &ViewFrame,
    ) -> Result<bim_drawing::preview::PlanIndex, bim_drawing::preview::Unavailable> {
        bim_drawing::preview::PlanIndex::vertical(
            self.meshes
                .iter()
                .map(|m| (m.positions.as_slice(), m.indices.as_slice())),
            frame,
        )
    }

    pub fn prepare_plan(
        &self,
        r: &PlanPreparation,
    ) -> Result<PreparedPlan<'_>, PlanPreparationError> {
        let cut = r.cut_elevation_metres - self.anchor[2];
        let low = cut - r.depth_metres - r.boundary_margin_metres;
        let high = cut + r.boundary_margin_metres;
        if ![
            cut,
            low,
            high,
            r.cut_elevation_metres,
            r.depth_metres,
            r.boundary_margin_metres,
        ]
        .iter()
        .all(|v| v.is_finite())
            || r.depth_metres <= 0.
            || r.boundary_margin_metres < 0.
        {
            return Err(PlanPreparationError {
                code: "ifc.invalid_view",
                message: "Invalid cut/depth/margin range".into(),
            });
        }
        let mut selected = vec![];
        let mut excluded = vec![];
        let mut unknown = vec![];
        for (i, o) in self.objects.iter().enumerate() {
            let keep = r.selection == GeometrySelection::All
                || o.bounds_local_metres.as_ref().is_none_or(|b| {
                    // Match the kernel's (position - view_origin) * -1
                    // before comparing depths; cut-depth can round differently.
                    let near = -(b.max_metres[2] - cut);
                    let far = -(b.min_metres[2] - cut);
                    far >= -r.boundary_margin_metres
                        && near <= r.depth_metres + r.boundary_margin_metres
                });
            selected.push(keep);
            if !keep {
                excluded.push(ObjectHandle(i));
            }
            if o.bounds_local_metres.is_none() {
                unknown.push(ObjectHandle(i));
            }
        }
        let meshes: Vec<_> = self
            .meshes
            .iter()
            .enumerate()
            .filter(|(_, m)| selected[m.object])
            .map(|(i, _)| i)
            .collect();
        let report = SelectionReport {
            total_objects: self.objects.len(),
            selected_objects: selected.iter().filter(|x| **x).count(),
            selected_batches: meshes.len(),
            selected_triangles: meshes
                .iter()
                .map(|i| self.meshes[*i].indices.len() / 3)
                .sum(),
            excluded_outside_depth: excluded,
            retained_unknown_bounds: unknown,
        };
        let key = format!(
            "ocs-compatible-v1|{}|{:?}|{:?}|{:016x}|{:016x}|{:016x}|{:?}",
            self.revision,
            self.csg_failure_policy,
            r.selection,
            r.cut_elevation_metres.to_bits(),
            r.depth_metres.to_bits(),
            r.boundary_margin_metres.to_bits(),
            meshes
        );
        let revision = Sha256::digest(key.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let mut counts = std::collections::HashMap::new();
        for id in self.objects.iter().filter_map(|o| o.global_id.as_deref()) {
            *counts.entry(id).or_insert(0usize) += 1;
        }
        Ok(PreparedPlan {
            model: self,
            persistent: self
                .objects
                .iter()
                .map(|o| {
                    o.global_id.as_deref().is_some_and(|id| {
                        counts[id] == 1 && !self.ambiguous_global_ids.contains(id)
                    })
                })
                .collect(),
            locals: self
                .objects
                .iter()
                .map(|o| format!("step:{}", o.step_id))
                .collect(),
            meshes,
            view: OrthographicView {
                frame: ViewFrame {
                    origin_metres: [0., 0., cut],
                    right: [1., 0., 0.],
                    up: [0., 1., 0.],
                    forward: [0., 0., -1.],
                },
                depth_metres: r.depth_metres,
                crop: None,
            },
            cut: true,
            selection: r.selection,
            revision,
            report,
        })
    }
}
impl PreparedPlan<'_> {
    pub fn selection_report(&self) -> &SelectionReport {
        &self.report
    }
    pub fn project(
        &self,
        result_id: PersistentIdRef<'_>,
        view_id: Option<PersistentIdRef<'_>>,
        options: &ProjectionOptions,
    ) -> ProjectionResult {
        self.project_with_profile(ProjectionProfile::SharedV2, result_id, view_id, options)
    }
    /// Legacy references require the original complete scene: filtering changes
    /// its global edge adjacency and depth-raster sampling grid.
    pub fn project_with_profile(
        &self,
        profile: ProjectionProfile,
        result_id: PersistentIdRef<'_>,
        view_id: Option<PersistentIdRef<'_>>,
        options: &ProjectionOptions,
    ) -> ProjectionResult {
        if profile == ProjectionProfile::OcsLegacyV1 && self.selection != GeometrySelection::All {
            return Err(ProjectionFailure {
                result_id: result_id.into(),
                diagnostics: vec![Diagnostic {
                    code: "legacy.requires_full_scene".into(),
                    message: "OCS v1 requires GeometrySelection::All".into(),
                    severity: Severity::Error,
                    stage: DiagnosticStage::Input,
                    target: DiagnosticTarget::Global,
                }],
            });
        }
        if self.selection == GeometrySelection::DepthRange {
            let all: Vec<_> = (0..self.model.meshes.len()).collect();
            let full = Scene {
                model: self.model,
                meshes: &all,
                locals: &self.locals,
                persistent: &self.persistent,
                cut: self.cut,
            };
            bim_drawing::validate_request_with_profile(
                &request(self, &full, result_id, view_id, options),
                profile,
            )?;
        }
        let selected = Scene {
            model: self.model,
            meshes: &self.meshes,
            locals: &self.locals,
            persistent: &self.persistent,
            cut: self.cut,
        };
        bim_drawing::project_with_profile(
            request(self, &selected, result_id, view_id, options),
            profile,
        )
    }
}
fn request<'a>(
    plan: &'a PreparedPlan<'_>,
    scene: &'a dyn ProjectionScene,
    result_id: PersistentIdRef<'a>,
    view_id: Option<PersistentIdRef<'a>>,
    options: &'a ProjectionOptions,
) -> ProjectionRequest<'a> {
    ProjectionRequest {
        input: ProjectionInput {
            scene,
            view: &plan.view,
            options,
        },
        context: ProjectionContextRef {
            result_id,
            view_id,
            preparation: RevisionedIdRef {
                identity: PersistentIdRef {
                    scheme: "bim-drawing-ifc.preparation",
                    value: "ocs-compatible-v1",
                },
                revision: &plan.revision,
            },
            style_catalog: None,
        },
        evidence: EvidenceMode::None,
    }
}
struct Scene<'a> {
    model: &'a PreparedIfc,
    meshes: &'a [usize],
    locals: &'a [String],
    persistent: &'a [bool],
    cut: bool,
}

impl ProjectionScene for Scene<'_> {
    fn revision(&self) -> &str {
        &self.model.revision
    }
    fn frame(&self) -> SceneFrameRef<'_> {
        let id = &self.model.source.coordinate_system;
        SceneFrameRef {
            coordinate_system: PersistentIdRef {
                scheme: &id.scheme,
                value: &id.value,
            },
            origin_metres: self.model.anchor,
        }
    }
    fn source_count(&self) -> usize {
        1
    }
    fn source(&self, h: SourceHandle) -> Option<SourceRef<'_>> {
        let id = &self.model.source.identity;
        (h.0 == 0).then_some(SourceRef {
            identity: PersistentIdRef {
                scheme: &id.scheme,
                value: &id.value,
            },
            revision: &self.model.revision,
        })
    }
    fn object_count(&self) -> usize {
        self.model.objects.len()
    }
    fn object(&self, h: ObjectHandle) -> Option<ObjectRef<'_>> {
        let o = self.model.objects.get(h.0)?;
        Some(ObjectRef {
            source: SourceHandle(0),
            identity: match o.global_id.as_ref().filter(|_| self.persistent[h.0]) {
                Some(g) => IdentityRef::Persistent(PersistentIdRef {
                    scheme: "ifc.globalid",
                    value: g,
                }),
                None => IdentityRef::SnapshotLocal(&self.locals[h.0]),
            },
        })
    }
    fn material_count(&self) -> usize {
        0
    }
    fn material(&self, _: MaterialHandle) -> Option<MaterialRef<'_>> {
        None
    }
    fn mesh_count(&self) -> usize {
        self.meshes.len()
    }
    fn mesh(&self, h: MeshHandle) -> Option<MeshRef<'_>> {
        let m = self.model.meshes.get(*self.meshes.get(h.0)?)?;
        Some(MeshRef {
            positions: PositionBuffer::F32(&m.positions),
            indices: &m.indices,
        })
    }
    fn batch_count(&self) -> usize {
        self.meshes.len()
    }
    fn batch(&self, h: BatchHandle) -> Option<BatchRef<'_>> {
        let m = self.model.meshes.get(*self.meshes.get(h.0)?)?;
        Some(BatchRef {
            mesh: MeshHandle(h.0),
            triangles: 0..m.indices.len() / 3,
            object: ObjectHandle(m.object),
            part: None,
            material: None,
            placement: Placement {
                metres_per_unit: 1.,
                linear: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
                translation_metres: [0.; 3],
            },
            participation: Participation {
                cut: self.cut,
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_global_ids_remain_distinct_snapshot_objects() {
        let mut m = model();
        m.objects[1].global_id = m.objects[0].global_id.clone();
        let mut o = options();
        o.identity_policy = IdentityPolicy::AllowSnapshotLocalObjects;
        let p = m.prepare_plan(&prep(GeometrySelection::All)).unwrap();
        for profile in [ProjectionProfile::SharedV2, ProjectionProfile::OcsLegacyV1] {
            let report = p
                .project_with_profile(
                    profile,
                    PersistentIdRef {
                        scheme: "test",
                        value: "duplicate",
                    },
                    None,
                    &o,
                )
                .unwrap();
            assert_ne!(
                report.view.objects[0].identity,
                report.view.objects[1].identity
            );
            assert!(report
                .view
                .objects
                .iter()
                .all(|o| matches!(o.identity, Identity::SnapshotLocal(_))));
        }
    }
    #[test]
    fn legacy_requires_complete_geometry_and_records_its_semantics() {
        let m = model();
        for selection in [GeometrySelection::All, GeometrySelection::DepthRange] {
            let p = m.prepare_plan(&prep(selection)).unwrap();
            let r = p.project_with_profile(
                ProjectionProfile::OcsLegacyV1,
                PersistentIdRef {
                    scheme: "test",
                    value: "legacy",
                },
                None,
                &options(),
            );
            if selection == GeometrySelection::All {
                assert_eq!(
                    r.unwrap()
                        .view
                        .generation
                        .generator
                        .semantics
                        .identity
                        .value,
                    "ocs-legacy-plan"
                );
            } else {
                assert_eq!(
                    r.unwrap_err().diagnostics[0].code,
                    "legacy.requires_full_scene"
                );
            }
        }
    }
    #[test]
    fn filtering_preserves_an_occluders_actual_effect() {
        let mut m = model();
        let mut third = m.objects[0].clone();
        third.step_id = 99;
        third.global_id = Some("0000000000000000000099".into());
        m.objects.push(third);
        let quad = |object, z: f32, lo: f32, hi: f32| IfcMesh {
            object,
            positions: vec![lo, lo, z, hi, lo, z, hi, hi, z, lo, hi, z],
            indices: vec![0, 1, 2, 0, 2, 3],
        };
        m.meshes = vec![
            quad(0, 0., 0., 4.),
            quad(1, 1., -1., 5.),
            quad(2, -10., 0., 4.),
        ];
        for mesh in &m.meshes {
            let points = mesh.positions.as_chunks::<3>().0;
            m.objects[mesh.object].bounds_local_metres = Some(Bounds3 {
                min_metres: std::array::from_fn(|k| {
                    points
                        .iter()
                        .map(|p| p[k] as f64)
                        .fold(f64::INFINITY, f64::min)
                }),
                max_metres: std::array::from_fn(|k| {
                    points
                        .iter()
                        .map(|p| p[k] as f64)
                        .fold(f64::NEG_INFINITY, f64::max)
                }),
            });
        }
        let mut r = prep(GeometrySelection::All);
        r.cut_elevation_metres = m.anchor[2] + 2.;
        r.depth_metres = 4.;
        let a = run(&m.prepare_plan(&r).unwrap(), &options()).unwrap();
        r.selection = GeometrySelection::DepthRange;
        let plan = m.prepare_plan(&r).unwrap();
        assert_eq!(plan.selection_report().selected_objects, 2);
        let b = run(&plan, &options()).unwrap();
        assert_eq!(
            format!("{:?}", a.view.segments),
            format!("{:?}", b.view.segments)
        );
        assert!(!b.view.segments.is_empty());
        let target_visible = |v: &ProjectedView| {
            v.segments.iter().any(|s| {
                s.contributors
                    .iter()
                    .any(|c| v.attributions[c.0].origin.object.0 == 0)
            })
        };
        assert!(!target_visible(&b.view), "occluder must hide target edges");
        m.meshes.retain(|mesh| mesh.object != 1);
        let revealed = run(&m.prepare_plan(&r).unwrap(), &options()).unwrap();
        assert!(
            target_visible(&revealed.view),
            "removing occluder must reveal target edges"
        );
    }
    #[test]
    fn far_plane_rounding_keeps_projected_face_with_zero_margin() {
        let mut m = model();
        m.meshes = vec![IfcMesh {
            object: 0,
            positions: vec![0., 0., -1e-17, 1., 0., -1e-17, 0., 1., -1e-17],
            indices: vec![0, 1, 2],
        }];
        m.objects[0].bounds_local_metres = Some(Bounds3 {
            min_metres: [0., 0., -1e-17f32 as f64],
            max_metres: [1., 1., -1e-17f32 as f64],
        });
        m.objects.truncate(1);
        let mut r = prep(GeometrySelection::All);
        r.cut_elevation_metres = m.anchor[2] + 1.;
        r.depth_metres = 1.;
        r.boundary_margin_metres = 0.;
        let a = run(&m.prepare_plan(&r).unwrap(), &options()).unwrap();
        r.selection = GeometrySelection::DepthRange;
        let b = run(&m.prepare_plan(&r).unwrap(), &options()).unwrap();
        assert!(!a.view.segments.is_empty());
        assert_eq!(a.view.segments.len(), b.view.segments.len());
    }
    #[test]
    fn vertical_section_flips_horizontally_and_keeps_real_height() {
        let mut m = model();
        m.anchor = [400000., 500000., 20.];
        // Replace fixture geometry with two asymmetric sloping faces.
        m.meshes.truncate(1);
        m.meshes[0].positions = vec![1., -1., 0., 1., 1., 2., 4., 1., 4.];
        m.meshes[0].indices = vec![0, 1, 2];
        let id = PersistentIdRef {
            scheme: "test",
            value: "view",
        };
        for sign in [1., -1.] {
            let frame = ViewFrame::vertical([0., 0., 0.], [sign, 0.]).unwrap();
            let p = m.prepare_vertical(frame, 0.5, true).unwrap();
            assert!(p.project(id, None, &options()).is_err());
            assert!(p
                .project_with_profile(ProjectionProfile::OcsLegacyV1, id, None, &options())
                .is_err());
            let v = p
                .project_with_profile(ProjectionProfile::Current, id, None, &options())
                .unwrap()
                .view;
            let cuts: Vec<_> = v
                .segments
                .iter()
                .filter(|s| s.role == ProjectionRole::Cut)
                .collect();
            assert_eq!(cuts.len(), 1);
            assert!(cuts[0].ends_metres.contains(&[sign, 1.]));
            assert!(cuts[0].ends_metres.contains(&[2.5 * sign, 2.]));
            assert!(!cuts[0].contributors.is_empty());
            assert!(v
                .segments
                .iter()
                .flat_map(|s| s.ends_metres)
                .all(|p| p[1] <= 3.00001));
        }
    }

    #[test]
    fn rotated_elevation_has_no_cut_or_out_of_depth_geometry() {
        let mut m = model();
        m.meshes.truncate(1);
        m.meshes[0].positions = vec![0., 0., 0., 3., 4., 0., 3., 4., 2.];
        m.meshes[0].indices = vec![0, 1, 2];
        let frame = ViewFrame::vertical([0.8, -0.6, 0.], [0.6, 0.8]).unwrap();
        for depth in [0.8, 2.] {
            let plan = m.prepare_vertical(frame.clone(), depth, false).unwrap();
            let v = plan
                .project_with_profile(
                    ProjectionProfile::Current,
                    PersistentIdRef {
                        scheme: "test",
                        value: "front",
                    },
                    None,
                    &options(),
                )
                .unwrap()
                .view;
            assert_eq!(v.segments.is_empty(), depth < 1.);
            assert!(v
                .segments
                .iter()
                .all(|s| s.role == ProjectionRole::Projected));
            if depth > 1. {
                assert!(v
                    .segments
                    .iter()
                    .flat_map(|s| s.ends_metres)
                    .any(|p| (p[0] - 5.).abs() < 1e-8 && (p[1] - 2.).abs() < 1e-8));
            }
        }
        assert!(ViewFrame::vertical([0.; 3], [0.; 2]).is_none());
    }
    fn model() -> PreparedIfc {
        let id = || PersistentId {
            scheme: "test".into(),
            value: "source".into(),
        };
        load_ifc(
            include_bytes!("../tests/fixtures/two-walls.ifc"),
            &IfcLoadOptions {
                source: IfcSourceDescriptor {
                    identity: id(),
                    coordinate_system: id(),
                },
                profile: IfcPreparationProfile::OcsCompatibleV1,
            },
        )
        .unwrap()
        .model
    }
    fn prep(selection: GeometrySelection) -> PlanPreparation {
        PlanPreparation {
            cut_elevation_metres: 1.2,
            depth_metres: 3.,
            boundary_margin_metres: 1e-4,
            selection,
        }
    }
    fn options() -> ProjectionOptions {
        ProjectionOptions {
            identity_policy: IdentityPolicy::RequirePersistentObjects,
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
        }
    }
    fn out_of_view(m: &mut PreparedIfc) {
        m.objects[0].bounds_local_metres = Some(Bounds3 {
            min_metres: [-1., -2., 200.],
            max_metres: [1., 2., 203.],
        });
        for mesh in &mut m.meshes {
            if mesh.object == 0 {
                for p in mesh.positions.as_chunks_mut::<3>().0 {
                    p[2] += 200.;
                }
            }
        }
    }
    fn run(p: &PreparedPlan<'_>, o: &ProjectionOptions) -> ProjectionResult {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let value = format!(
            "result-{}",
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        p.project(
            PersistentIdRef {
                scheme: "test",
                value: &value,
            },
            None,
            o,
        )
    }
    #[test]
    fn selected_mesh_handles_are_dense_and_object_keys_stable() {
        let mut m = model();
        out_of_view(&mut m);
        let p = m
            .prepare_plan(&prep(GeometrySelection::DepthRange))
            .unwrap();
        assert_eq!(p.meshes, [1]);
        assert_eq!(p.report.selected_objects, 1);
        let s = Scene {
            model: &m,
            meshes: &p.meshes,
            locals: &p.locals,
            persistent: &p.persistent,
            cut: p.cut,
        };
        assert_eq!(s.object_count(), 2);
        assert_eq!(s.mesh_count(), 1);
        assert_eq!(s.batch(BatchHandle(0)).unwrap().object, ObjectHandle(1));
        assert_eq!(s.batch(BatchHandle(0)).unwrap().mesh, MeshHandle(0));
        let r = run(&p, &options()).unwrap();
        assert_eq!(r.view.objects.len(), 2);
    }
    #[test]
    fn all_batches_of_selected_object_survive() {
        let mut m = model();
        out_of_view(&mut m);
        let mesh = &m.meshes[1];
        m.meshes.push(IfcMesh {
            object: 1,
            positions: mesh.positions.clone(),
            indices: mesh.indices.clone(),
        });
        let p = m
            .prepare_plan(&prep(GeometrySelection::DepthRange))
            .unwrap();
        assert_eq!(p.meshes, [1, 2]);
        assert_eq!(p.report.selected_batches, 2);
        assert_eq!(
            p.report.selected_triangles,
            m.meshes[1].indices.len() / 3 * 2
        );
    }
    #[test]
    fn new_view_reuses_buffers_without_backend_pass() {
        let before = crate::BACKEND_PASSES.with(|n| n.get());
        let m = model();
        assert_eq!(crate::BACKEND_PASSES.with(|n| n.get()), before + 1);
        let a = m.prepare_plan(&prep(GeometrySelection::All)).unwrap();
        let mut r = prep(GeometrySelection::DepthRange);
        r.cut_elevation_metres = 2.4;
        let b = m.prepare_plan(&r).unwrap();
        for p in [&a, &b] {
            let s = Scene {
                model: &m,
                meshes: &p.meshes,
                locals: &p.locals,
                persistent: &p.persistent,
                cut: p.cut,
            };
            let PositionBuffer::F32(v) = s.mesh(MeshHandle(0)).unwrap().positions else {
                panic!("precision changed")
            };
            assert_eq!(v.as_ptr(), m.meshes[0].positions.as_ptr());
            assert!(!run(p, &options()).unwrap().view.segments.is_empty());
        }
        assert_eq!(crate::BACKEND_PASSES.with(|n| n.get()), before + 1);
    }
    #[test]
    fn unknown_bounds_are_retained() {
        let mut m = model();
        out_of_view(&mut m);
        m.objects[0].bounds_local_metres = None;
        let p = m
            .prepare_plan(&prep(GeometrySelection::DepthRange))
            .unwrap();
        assert_eq!(p.report.selected_objects, 2);
        assert_eq!(p.report.retained_unknown_bounds, [ObjectHandle(0)]);
    }
    #[test]
    fn out_of_view_local_identity_still_fails_strict() {
        let mut m = model();
        out_of_view(&mut m);
        m.objects[0].global_id = None;
        for selection in [GeometrySelection::All, GeometrySelection::DepthRange] {
            let p = m.prepare_plan(&prep(selection)).unwrap();
            let e = run(&p, &options()).unwrap_err();
            assert_eq!(e.diagnostics[0].code, "input.local_identity_forbidden");
        }
    }
    #[test]
    fn out_of_view_extreme_coordinates_still_fail() {
        let mut m = model();
        out_of_view(&mut m);
        m.meshes[0].positions[0] = 1e30;
        for selection in [GeometrySelection::All, GeometrySelection::DepthRange] {
            let p = m.prepare_plan(&prep(selection)).unwrap();
            let e = run(&p, &options()).unwrap_err();
            assert_eq!(e.diagnostics[0].code, "input.invalid_buffer");
        }
    }
    #[test]
    fn excluded_local_warning_is_participation_dependent() {
        let mut m = model();
        out_of_view(&mut m);
        m.objects[0].global_id = None;
        let mut o = options();
        o.identity_policy = IdentityPolicy::AllowSnapshotLocalObjects;
        let full = run(&m.prepare_plan(&prep(GeometrySelection::All)).unwrap(), &o).unwrap();
        let selected = run(
            &m.prepare_plan(&prep(GeometrySelection::DepthRange))
                .unwrap(),
            &o,
        )
        .unwrap();
        assert!(full
            .diagnostics
            .iter()
            .any(|d| d.code == "identity.snapshot_local"));
        assert!(!selected
            .diagnostics
            .iter()
            .any(|d| d.code == "identity.snapshot_local"));
    }
    #[test]
    fn empty_selection_is_complete() {
        let m = model();
        let mut r = prep(GeometrySelection::DepthRange);
        r.cut_elevation_metres = 50.;
        let result = run(&m.prepare_plan(&r).unwrap(), &options()).unwrap();
        assert!(result.view.segments.is_empty());
        assert_eq!(result.view.completion, Completion::Complete);
    }
}
