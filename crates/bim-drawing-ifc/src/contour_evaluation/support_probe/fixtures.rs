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
}
fn borrow(p: &PersistentId) -> PersistentIdRef<'_> {
    PersistentIdRef {
        scheme: &p.scheme,
        value: &p.value,
    }
}
impl ProjectionScene for Scene {
    fn revision(&self) -> &str {
        "support-fixture-v1"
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
