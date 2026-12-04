use super::*;
#[derive(Clone, Debug)]
pub(super) struct Batch {
    pub mesh: usize,
    pub object: usize,
    pub triangles: std::ops::Range<usize>,
    pub placement: Placement,
    pub project: bool,
    pub occlude: bool,
    pub style: Option<String>,
    pub part: Option<String>,
}
#[derive(Clone, Debug)]
pub(super) struct Scene {
    pub revision: String,
    pub positions: Vec<Vec<f64>>,
    pub indices: Vec<Vec<u32>>,
    pub sources: Vec<SourceSnapshot>,
    pub objects: Vec<SourceObject>,
    pub batches: Vec<Batch>,
    pub frame_id: PersistentId,
    pub origin: P3,
}
impl Scene {
    pub fn ramp() -> Self {
        let pid = |value: &str| PersistentId {
            scheme: "fixture".into(),
            value: value.into(),
        };
        Self {
            revision: "support-fixture-v1".into(),
            positions: vec![vec![0., 0., 3., 2., 0., 1., 2., 1., 1., 0., 1., 3.]],
            indices: vec![vec![0, 1, 2, 0, 2, 3]],
            sources: vec![SourceSnapshot {
                identity: pid("source-a"),
                revision: "1".into(),
            }],
            objects: vec![SourceObject {
                source: SourceIndex(0),
                identity: Identity::Persistent(pid("same-global-id")),
            }],
            batches: vec![Batch {
                mesh: 0,
                object: 0,
                triangles: 0..2,
                placement: super::super::fixtures::identity(),
                project: true,
                occlude: true,
                style: None,
                part: None,
            }],
            frame_id: pid("survey-frame"),
            origin: [0.; 3],
        }
    }
    pub fn add_occurrence(&mut self, source: &str, translation: P3) {
        let n = self.objects.len();
        self.sources.push(SourceSnapshot {
            identity: PersistentId {
                scheme: "fixture".into(),
                value: source.into(),
            },
            revision: "1".into(),
        });
        self.objects.push(SourceObject {
            source: SourceIndex(self.sources.len() - 1),
            identity: self.objects[0].identity.clone(),
        });
        let mut b = self.batches[0].clone();
        b.object = n;
        b.placement.translation_metres = translation;
        self.batches.push(b);
    }
    pub fn group(&self, object: usize) -> GroupScope {
        GroupScope {
            source: SourceHandle(self.objects[object].source.0),
            object: ObjectHandle(object),
            batches: self
                .batches
                .iter()
                .enumerate()
                .filter(|(_, b)| b.object == object && b.project)
                .map(|(i, _)| BatchHandle(i))
                .collect(),
        }
    }
    pub fn from_case(case: &super::super::ProbeCase) -> Self {
        let borrowed = super::super::baseline::scene(case);
        Self::copy(&borrowed)
    }
    pub fn copy(scene: &dyn ProjectionScene) -> Self {
        let frame = scene.frame();
        Self {
            revision: scene.revision().into(),
            frame_id: frame.coordinate_system.into(),
            origin: frame.origin_metres,
            sources: (0..scene.source_count())
                .map(|i| {
                    let s = scene.source(SourceHandle(i)).unwrap();
                    SourceSnapshot {
                        identity: s.identity.into(),
                        revision: s.revision.into(),
                    }
                })
                .collect(),
            objects: (0..scene.object_count())
                .map(|i| {
                    let o = scene.object(ObjectHandle(i)).unwrap();
                    SourceObject {
                        source: SourceIndex(o.source.0),
                        identity: o.identity.into(),
                    }
                })
                .collect(),
            positions: (0..scene.mesh_count())
                .map(|i| match scene.mesh(MeshHandle(i)).unwrap().positions {
                    PositionBuffer::F32(p) => p.iter().map(|&v| v as f64).collect(),
                    PositionBuffer::F64(p) => p.to_vec(),
                })
                .collect(),
            indices: (0..scene.mesh_count())
                .map(|i| scene.mesh(MeshHandle(i)).unwrap().indices.to_vec())
                .collect(),
            batches: (0..scene.batch_count())
                .map(|i| {
                    let b = scene.batch(BatchHandle(i)).unwrap();
                    Batch {
                        mesh: b.mesh.0,
                        object: b.object.0,
                        triangles: b.triangles,
                        placement: b.placement,
                        project: b.participation.project,
                        occlude: b.participation.occlude,
                        style: b.presentation.projected_style.map(str::to_owned),
                        part: b.part.map(|p| match p {
                            IdentityRef::Persistent(p) => format!("{}:{}", p.scheme, p.value),
                            IdentityRef::SnapshotLocal(s) => s.into(),
                        }),
                    }
                })
                .collect(),
        }
    }
}
fn borrow(p: &PersistentId) -> PersistentIdRef<'_> {
    PersistentIdRef {
        scheme: &p.scheme,
        value: &p.value,
    }
}
pub(super) fn crossing_ramps() -> Scene {
    let mut s = Scene::ramp();
    s.positions[0].extend([0., 0., 1., 2., 0., 3., 2., 1., 3., 0., 1., 1.]);
    s.indices[0].extend([4, 5, 6, 4, 6, 7]);
    s.batches[0].triangles = 0..4;
    s
}
impl ProjectionScene for Scene {
    fn revision(&self) -> &str {
        &self.revision
    }
    fn frame(&self) -> SceneFrameRef<'_> {
        SceneFrameRef {
            coordinate_system: borrow(&self.frame_id),
            origin_metres: self.origin,
        }
    }
    fn source_count(&self) -> usize {
        self.sources.len()
    }
    fn source(&self, i: SourceHandle) -> Option<SourceRef<'_>> {
        self.sources.get(i.0).map(|s| SourceRef {
            identity: borrow(&s.identity),
            revision: &s.revision,
        })
    }
    fn object_count(&self) -> usize {
        self.objects.len()
    }
    fn object(&self, i: ObjectHandle) -> Option<ObjectRef<'_>> {
        self.objects.get(i.0).map(|o| ObjectRef {
            source: SourceHandle(o.source.0),
            identity: match &o.identity {
                Identity::Persistent(p) => IdentityRef::Persistent(borrow(p)),
                Identity::SnapshotLocal(s) => IdentityRef::SnapshotLocal(s),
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
        self.positions.len()
    }
    fn mesh(&self, i: MeshHandle) -> Option<MeshRef<'_>> {
        self.positions.get(i.0).map(|p| MeshRef {
            positions: PositionBuffer::F64(p),
            indices: &self.indices[i.0],
        })
    }
    fn batch_count(&self) -> usize {
        self.batches.len()
    }
    fn batch(&self, i: BatchHandle) -> Option<BatchRef<'_>> {
        self.batches.get(i.0).map(|b| BatchRef {
            mesh: MeshHandle(b.mesh),
            triangles: b.triangles.clone(),
            object: ObjectHandle(b.object),
            part: b.part.as_deref().map(IdentityRef::SnapshotLocal),
            material: None,
            placement: b.placement.clone(),
            participation: Participation {
                cut: true,
                project: b.project,
                occlude: b.occlude,
            },
            presentation: PresentationRef {
                tone: Tone::Normal,
                cut_style: None,
                projected_style: b.style.as_deref(),
            },
            seam_group: None,
        })
    }
}
