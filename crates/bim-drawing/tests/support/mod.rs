#![allow(dead_code)]
use bim_drawing::{input::*, output::*};
pub struct Batch {
    pub mesh: usize,
    pub range: std::ops::Range<usize>,
    pub object: usize,
    pub material: Option<usize>,
    pub placement: Placement,
    pub flags: Participation,
    pub style: Option<String>,
    pub seam: Option<SeamGroup>,
}
pub struct FixtureScene {
    pub meshes: Vec<(Vec<f64>, Vec<u32>)>,
    pub batches: Vec<Batch>,
    pub ids: Vec<String>,
    pub local: bool,
    pub f32_meshes: Option<Vec<(Vec<f32>, Vec<u32>)>>,
    pub origin: [f64; 3],
    pub view: OrthographicView,
    pub options: ProjectionOptions,
}
pub fn placement() -> Placement {
    Placement {
        metres_per_unit: 1.,
        linear: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
        translation_metres: [0.; 3],
    }
}
impl FixtureScene {
    pub fn quad() -> Self {
        let mut s = Self::empty();
        s.add(
            vec![0., 0., -1., 1., 0., -1., 1., 1., -1., 0., 1., -1.],
            vec![0, 1, 2, 0, 2, 3],
            0,
        );
        s.batches[0].flags = Participation {
            cut: false,
            project: true,
            occlude: false,
        };
        s
    }
    pub fn cube() -> Self {
        let mut s = Self::empty();
        s.add(
            vec![
                0., 0., 0., 1., 0., 0., 1., 1., 0., 0., 1., 0., 0., 0., 1., 1., 0., 1., 1., 1., 1.,
                0., 1., 1.,
            ],
            vec![
                0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2,
                7, 6, 3, 0, 4, 3, 4, 7,
            ],
            0,
        );
        s.view.frame.origin_metres = [0., 0., 0.5];
        s.view.depth_metres = 1.;
        s
    }
    pub fn empty() -> Self {
        Self {
            meshes: vec![],
            batches: vec![],
            ids: vec!["A".into()],
            local: false,
            f32_meshes: None,
            origin: [0.; 3],
            view: OrthographicView {
                frame: ViewFrame {
                    origin_metres: [0.; 3],
                    right: [1., 0., 0.],
                    up: [0., 1., 0.],
                    forward: [0., 0., -1.],
                },
                depth_metres: 2.,
                crop: None,
            },
            options: ProjectionOptions {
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
            },
        }
    }
    pub fn triangle() -> Self {
        let mut s = Self::empty();
        s.add(vec![0., 0., -1., 0., 0., 1., 12., 0., 1.], vec![0, 1, 2], 0);
        s
    }
    pub fn add(&mut self, positions: Vec<f64>, indices: Vec<u32>, object: usize) {
        self.batches.push(Batch {
            mesh: self.meshes.len(),
            range: 0..indices.len() / 3,
            object,
            material: None,
            placement: placement(),
            flags: Participation {
                cut: true,
                project: false,
                occlude: false,
            },
            style: None,
            seam: None,
        });
        self.meshes.push((positions, indices));
    }
    pub fn request<'a>(&'a self, id: &'a str) -> ProjectionRequest<'a> {
        ProjectionRequest {
            input: ProjectionInput {
                scene: self,
                view: &self.view,
                options: &self.options,
            },
            context: ProjectionContextRef {
                result_id: PersistentIdRef {
                    scheme: "test",
                    value: id,
                },
                view_id: None,
                preparation: RevisionedIdRef {
                    identity: PersistentIdRef {
                        scheme: "test",
                        value: "fixture",
                    },
                    revision: "1",
                },
                style_catalog: Some(RevisionedIdRef {
                    identity: PersistentIdRef {
                        scheme: "test",
                        value: "styles",
                    },
                    revision: "1",
                }),
            },
            evidence: EvidenceMode::None,
        }
    }
}
impl ProjectionScene for FixtureScene {
    fn revision(&self) -> &str {
        "1"
    }
    fn frame(&self) -> SceneFrameRef<'_> {
        SceneFrameRef {
            coordinate_system: PersistentIdRef {
                scheme: "test",
                value: "world",
            },
            origin_metres: self.origin,
        }
    }
    fn source_count(&self) -> usize {
        1
    }
    fn source(&self, id: SourceHandle) -> Option<SourceRef<'_>> {
        (id.0 == 0).then_some(SourceRef {
            identity: PersistentIdRef {
                scheme: "fixture",
                value: "S",
            },
            revision: "1",
        })
    }
    fn object_count(&self) -> usize {
        self.ids.len()
    }
    fn object(&self, id: ObjectHandle) -> Option<ObjectRef<'_>> {
        self.ids.get(id.0).map(|id| ObjectRef {
            source: SourceHandle(0),
            identity: if self.local {
                IdentityRef::SnapshotLocal(id)
            } else {
                IdentityRef::Persistent(PersistentIdRef {
                    scheme: "fixture",
                    value: id,
                })
            },
        })
    }
    fn material_count(&self) -> usize {
        1
    }
    fn material(&self, id: MaterialHandle) -> Option<MaterialRef<'_>> {
        (id.0 == 0).then_some(MaterialRef {
            source: SourceHandle(0),
            identity: IdentityRef::Persistent(PersistentIdRef {
                scheme: "fixture",
                value: "concrete",
            }),
        })
    }
    fn mesh_count(&self) -> usize {
        self.meshes.len()
    }
    fn mesh(&self, id: MeshHandle) -> Option<MeshRef<'_>> {
        if let Some(m) = &self.f32_meshes {
            m.get(id.0).map(|(p, i)| MeshRef {
                positions: PositionBuffer::F32(p),
                indices: i,
            })
        } else {
            self.meshes.get(id.0).map(|(p, i)| MeshRef {
                positions: PositionBuffer::F64(p),
                indices: i,
            })
        }
    }
    fn batch_count(&self) -> usize {
        self.batches.len()
    }
    fn batch(&self, id: BatchHandle) -> Option<BatchRef<'_>> {
        self.batches.get(id.0).map(|b| BatchRef {
            mesh: MeshHandle(b.mesh),
            triangles: b.range.clone(),
            object: ObjectHandle(b.object),
            part: None,
            material: b.material.map(MaterialHandle),
            placement: b.placement.clone(),
            participation: b.flags.clone(),
            presentation: PresentationRef {
                tone: Tone::Normal,
                cut_style: b.style.as_deref(),
                projected_style: b.style.as_deref(),
            },
            seam_group: b.seam,
        })
    }
}
pub fn lines(v: &ProjectedView, role: ProjectionRole) -> Vec<[[f64; 2]; 2]> {
    v.segments
        .iter()
        .filter(|s| s.role == role)
        .map(|s| s.ends_metres)
        .collect()
}
pub fn sources_at(v: &ProjectedView, p: [f64; 2]) -> Vec<String> {
    let mut keys = vec![];
    for s in &v.segments {
        let [a, b] = s.ends_metres;
        let d = [b[0] - a[0], b[1] - a[1]];
        let q = [p[0] - a[0], p[1] - a[1]];
        if (d[0] * q[1] - d[1] * q[0]).abs() > 1e-6
            || q[0] * d[0] + q[1] * d[1] < -1e-8
            || q[0] * d[0] + q[1] * d[1] > d[0] * d[0] + d[1] * d[1] + 1e-8
        {
            continue;
        }
        for c in &s.contributors {
            let o = &v.objects[v.attributions[c.0].origin.object.0];
            let id = match &o.identity {
                Identity::Persistent(p) => &p.value,
                Identity::SnapshotLocal(p) => p,
            };
            keys.push(format!("{}:{}", v.sources[o.source.0].identity.value, id));
        }
    }
    keys.sort();
    keys.dedup();
    keys
}
