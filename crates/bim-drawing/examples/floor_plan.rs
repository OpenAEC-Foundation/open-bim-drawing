//! A caller keeps its mesh and exposes borrowed views through ProjectionScene.
use bim_drawing::{input::*, output::*, project};
struct BoxScene;
fn id(value: &str) -> PersistentIdRef<'_> {
    PersistentIdRef {
        scheme: "example",
        value,
    }
}
impl ProjectionScene for BoxScene {
    fn revision(&self) -> &str {
        "model-1"
    }
    fn frame(&self) -> SceneFrameRef<'_> {
        SceneFrameRef {
            coordinate_system: id("project"),
            origin_metres: [0.; 3],
        }
    }
    fn source_count(&self) -> usize {
        1
    }
    fn source(&self, i: SourceHandle) -> Option<SourceRef<'_>> {
        (i.0 == 0).then_some(SourceRef {
            identity: id("S"),
            revision: "source-1",
        })
    }
    fn object_count(&self) -> usize {
        1
    }
    fn object(&self, i: ObjectHandle) -> Option<ObjectRef<'_>> {
        (i.0 == 0).then_some(ObjectRef {
            source: SourceHandle(0),
            identity: IdentityRef::Persistent(id("A")),
        })
    }
    fn material_count(&self) -> usize {
        0
    }
    fn material(&self, _: MaterialHandle) -> Option<MaterialRef<'_>> {
        None
    }
    fn mesh_count(&self) -> usize {
        1
    }
    fn mesh(&self, i: MeshHandle) -> Option<MeshRef<'_>> {
        // Unit box, evaluated geometry in metres; no IFC reader is needed here.
        const POSITIONS: &[f32] = &[
            0., 0., 0., 1., 0., 0., 1., 1., 0., 0., 1., 0., 0., 0., 1., 1., 0., 1., 1., 1., 1., 0.,
            1., 1.,
        ];
        const INDICES: &[u32] = &[
            0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7,
            6, 3, 0, 4, 3, 4, 7,
        ];
        (i.0 == 0).then_some(MeshRef {
            positions: PositionBuffer::F32(POSITIONS),
            indices: INDICES,
        })
    }
    fn batch_count(&self) -> usize {
        1
    }
    fn batch(&self, i: BatchHandle) -> Option<BatchRef<'_>> {
        (i.0 == 0).then_some(BatchRef {
            mesh: MeshHandle(0),
            triangles: 0..12,
            object: ObjectHandle(0),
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
fn main() {
    let scene = BoxScene;
    let view = OrthographicView {
        frame: ViewFrame {
            origin_metres: [0., 0., 0.5],
            right: [1., 0., 0.],
            up: [0., 1., 0.],
            forward: [0., 0., -1.],
        },
        depth_metres: 1.,
        crop: None,
    };
    let options = ProjectionOptions {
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
    };
    let report = project(ProjectionRequest {
        input: ProjectionInput {
            scene: &scene,
            view: &view,
            options: &options,
        },
        context: ProjectionContextRef {
            result_id: id("result-1"),
            view_id: Some(id("plan")),
            preparation: RevisionedIdRef {
                identity: id("shown-geometry"),
                revision: "1",
            },
            style_catalog: None,
        },
        evidence: EvidenceMode::None,
    })
    .expect("valid box projection");
    let cut = report
        .view
        .segments
        .iter()
        .filter(|s| s.role == ProjectionRole::Cut)
        .count();
    let projected = report.view.segments.len() - cut;
    assert!(cut > 0);
    assert!(report.view.derivations.is_none());
    println!("{cut} cut segments; {projected} projected segments; evidence: None");
    for object in &report.view.objects {
        let Identity::Persistent(identity) = &object.identity else {
            continue;
        };
        println!(
            "source object: {}:{}",
            report.view.sources[object.source.0].identity.value, identity.value
        );
    }
}
