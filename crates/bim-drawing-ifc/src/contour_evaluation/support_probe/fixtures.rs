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
    pub part: Option<Identity>,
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
                        part: b.part.map(Into::into),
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

#[derive(Clone, Copy, Debug)]
pub(super) enum Oracle {
    Ramp,
    Cross,
    Constant(f64),
    Roof,
    Cylinder,
    RepeatedRamp,
    None,
}
#[derive(Clone, Debug)]
pub(super) struct Case {
    pub id: String,
    pub scene: Scene,
    pub view: OrthographicView,
    pub mode: OutlineInputMode,
    pub oracle: Oracle,
    pub hidden: Option<[f64; 2]>,
    pub subpixel: bool,
    pub direct: Option<Vec<[P2; 2]>>,
}
impl Case {
    pub fn new(id: &str, scene: Scene, oracle: Oracle) -> Self {
        Self {
            id: id.into(),
            scene,
            view: default_view(),
            mode: OutlineInputMode::WholeObject,
            oracle,
            hidden: None,
            subpixel: false,
            direct: None,
        }
    }
    pub fn expected_depth(&self, p: P2) -> Option<f64> {
        Some(match self.oracle {
            Oracle::Ramp => 1. + p[0],
            Oracle::Cross => (1. + p[0]).min(3. - p[0]),
            Oracle::Constant(d) => d,
            Oracle::Roof => {
                if (p[1]).abs() < 1e-8 || (p[1] - 2.).abs() < 1e-8 {
                    4.
                } else {
                    3. + (p[1] - 1.).abs()
                }
            }
            Oracle::RepeatedRamp => 1. + if p[0] > 2.5 { p[0] - 3. } else { p[0] },
            Oracle::Cylinder => {
                let mut z: f64 = -1.;
                for i in 0..24 {
                    let a = i as f64 * std::f64::consts::TAU / 24.;
                    let b = (i + 1) as f64 * std::f64::consts::TAU / 24.;
                    let (y0, y1) = (a.cos(), b.cos());
                    if p[1] >= y0.min(y1) - 1e-8
                        && p[1] <= y0.max(y1) + 1e-8
                        && (y1 - y0).abs() > 1e-12
                    {
                        let t = ((p[1] - y0) / (y1 - y0)).clamp(0., 1.);
                        z = z.max(a.sin() + t * (b.sin() - a.sin()));
                    }
                }
                self.view.frame.origin_metres[2] - z
            }
            Oracle::None => return None,
        })
    }
}
impl Scene {
    pub fn quad(&mut self, points: [P3; 4], object: usize, project: bool) {
        let mesh = self.positions.len();
        self.positions.push(points.into_iter().flatten().collect());
        self.indices.push(vec![0, 1, 2, 0, 2, 3]);
        self.batches.push(Batch {
            mesh,
            object,
            triangles: 0..2,
            placement: super::super::fixtures::identity(),
            project,
            occlude: true,
            style: None,
            part: None,
        });
    }
}
pub(super) fn rebased_case() -> Case {
    let mut scene = Scene::ramp();
    for p in &mut scene.positions[0] {
        *p *= 1000.;
    }
    scene.batches[0].placement.metres_per_unit = 0.001;
    scene.batches[0].placement.translation_metres = [1e9, 2e9, 3e9];
    let mut c = Case::new("mm-rebased", scene, Oracle::Ramp);
    c.view.frame.origin_metres = [1e9, 2e9, 3e9 + 4.];
    c
}
pub(super) fn cases() -> Vec<Case> {
    let mut cases = vec![
        Case::new("ramp", Scene::ramp(), Oracle::Ramp),
        Case::new("crossing", crossing_ramps(), Oracle::Cross),
    ];
    for (name, width, own) in [
        ("occluder", 0.5, false),
        ("self-occluder", 0.5, true),
        ("subpixel-occluder", 0.0001, false),
    ] {
        let mut scene = crossing_ramps();
        let object = if own {
            0
        } else {
            scene.objects.push(SourceObject {
                source: SourceIndex(0),
                identity: Identity::SnapshotLocal("occluder".into()),
            });
            1
        };
        let x = if width < 0.001 { 0.95 } else { 0.75 };
        scene.quad(
            [
                [x, -0.1, 2.5],
                [x + width, -0.1, 2.5],
                [x + width, 0.2, 2.5],
                [x, 0.2, 2.5],
            ],
            object,
            false,
        );
        let mut c = Case::new(name, scene, Oracle::Cross);
        c.hidden = Some([x, x + width]);
        c.subpixel = width < 0.001;
        cases.push(c);
    }
    let mut tied = Scene::ramp();
    tied.indices[0].extend([0, 1, 2, 0, 2, 3]);
    tied.batches[0].triangles = 0..4;
    cases.push(Case::new("tied-surfaces", tied, Oracle::Ramp));
    let mut stacked = Scene::ramp();
    for p in stacked.positions[0].as_chunks_mut::<3>().0 {
        p[2] = 1.;
    }
    stacked.quad(
        [[0., 0., 3.], [2., 0., 3.], [2., 1., 3.], [0., 1., 3.]],
        0,
        true,
    );
    cases.push(Case::new("stacked-surfaces", stacked, Oracle::Constant(1.)));
    for (old, oracle) in [
        (super::super::fixtures::cylinder(), Oracle::Cylinder),
        (super::super::fixtures::ring(), Oracle::Constant(4.)),
        (super::super::fixtures::gap(), Oracle::Constant(4.)),
        (super::super::fixtures::roof(), Oracle::Roof),
    ] {
        let mut c = Case::new(&old.id, Scene::from_case(&old), oracle);
        if matches!(oracle, Oracle::Cylinder) {
            c.view.frame.origin_metres[2] = 2.;
        }
        cases.push(c);
    }
    let mut clip = Case::new("ramp-clipped", Scene::ramp(), Oracle::Ramp);
    clip.view.depth_metres = 2.;
    clip.mode = OutlineInputMode::ClippedShell;
    cases.push(clip);
    for mode in [
        OutlineInputMode::WholeObject,
        OutlineInputMode::ClippedShell,
    ] {
        let old = super::super::fixtures::box_case();
        let mut c = Case::new(
            if mode == OutlineInputMode::WholeObject {
                "box-whole-band"
            } else {
                "box-clipped-no-caps"
            },
            Scene::from_case(&old),
            Oracle::Constant(0.),
        );
        c.view.frame.origin_metres[2] = 2.;
        c.view.depth_metres = 2.;
        c.mode = mode;
        cases.push(c);
    }
    let mut contact = Scene::ramp();
    for p in contact.positions[0].as_chunks_mut::<3>().0 {
        p[2] = 4.;
    }
    cases.push(Case::new("coplanar-contact", contact, Oracle::Constant(0.)));
    for (name, thin) in [("edge-on-control", 0.), ("near-edge-on-control", 1e-12)] {
        let mut s = Scene::ramp();
        s.positions[0] = vec![0., 0., 3., 2., 0., 1., 0., thin, 1.];
        s.indices[0] = vec![0, 1, 2];
        s.batches[0].triangles = 0..1;
        let mut c = Case::new(
            name,
            s,
            if thin == 0. {
                Oracle::Ramp
            } else {
                Oracle::None
            },
        );
        c.direct = Some(vec![[[0., 0.], [2., 0.]]]);
        cases.push(c);
    }
    cases.push(rebased_case());
    let mut repeated = Scene::ramp();
    repeated.batches.push(repeated.batches[0].clone());
    let mut b = repeated.batches[0].clone();
    b.placement.translation_metres[0] = 3.;
    repeated.batches.push(b);
    cases.push(Case::new(
        "repeated-placements",
        repeated,
        Oracle::RepeatedRamp,
    ));
    let mut sources = Scene::ramp();
    sources.add_occurrence("source-b", [0.; 3]);
    cases.push(Case::new("equal-id-two-sources", sources, Oracle::Ramp));
    for old in super::super::ifc_cases::cases().iter().filter(|c| {
        c.id.contains("placed-walls")
            || c.id == "ifc-millimetre-walls-40"
            || c.id == "ifc-wall-with-opening-41"
    }) {
        let scene = Scene::from_case(old);
        let mut c = Case::new(&old.id, scene, Oracle::Constant(1.));
        let min = c
            .scene
            .positions
            .iter()
            .flat_map(|p| p.as_chunks::<3>().0.iter().map(|p| p[2]))
            .fold(f64::INFINITY, f64::min);
        let max = c
            .scene
            .positions
            .iter()
            .flat_map(|p| p.as_chunks::<3>().0.iter().map(|p| p[2]))
            .fold(f64::NEG_INFINITY, f64::max);
        c.view.frame.origin_metres[2] = max + 1.;
        c.view.depth_metres = max - min + 2.;
        cases.push(c);
    }
    assert_eq!(cases.len(), 24);
    cases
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
            part: b.part.as_ref().map(|p| match p {
                Identity::Persistent(p) => IdentityRef::Persistent(borrow(p)),
                Identity::SnapshotLocal(s) => IdentityRef::SnapshotLocal(s),
            }),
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
