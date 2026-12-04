use super::*;
use bim_drawing::{input::*, output::*};

struct Scene<'a> {
    case: &'a ProbeCase,
    positions: Vec<f64>,
    groups: Vec<(usize, Vec<u32>)>,
}
fn id(s: &str) -> PersistentIdRef<'_> {
    PersistentIdRef {
        scheme: "contour-experiment",
        value: s,
    }
}
fn borrowed(p: &PersistentId) -> PersistentIdRef<'_> {
    PersistentIdRef {
        scheme: &p.scheme,
        value: &p.value,
    }
}
impl ProjectionScene for Scene<'_> {
    fn revision(&self) -> &str {
        &self.case.revision
    }
    fn frame(&self) -> SceneFrameRef<'_> {
        SceneFrameRef {
            coordinate_system: id("XY"),
            origin_metres: self.case.external_origin,
        }
    }
    fn source_count(&self) -> usize {
        1
    }
    fn source(&self, i: SourceHandle) -> Option<SourceRef<'_>> {
        (i.0 == 0).then_some(SourceRef {
            identity: borrowed(&self.case.source),
            revision: &self.case.revision,
        })
    }
    fn object_count(&self) -> usize {
        self.case.objects.len()
    }
    fn object(&self, i: ObjectHandle) -> Option<ObjectRef<'_>> {
        self.case.objects.get(i.0).map(|object| ObjectRef {
            source: SourceHandle(0),
            identity: match object {
                Identity::Persistent(p) => IdentityRef::Persistent(borrowed(p)),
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
        self.groups.len()
    }
    fn mesh(&self, i: MeshHandle) -> Option<MeshRef<'_>> {
        self.groups.get(i.0).map(|(_, indices)| MeshRef {
            positions: PositionBuffer::F64(&self.positions),
            indices,
        })
    }
    fn batch_count(&self) -> usize {
        self.groups.len()
    }
    fn batch(&self, i: BatchHandle) -> Option<BatchRef<'_>> {
        self.groups.get(i.0).map(|(object, indices)| BatchRef {
            mesh: MeshHandle(i.0),
            triangles: 0..indices.len() / 3,
            object: ObjectHandle(*object),
            part: None,
            material: None,
            placement: fixtures::identity(),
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

pub(super) fn project(case: &ProbeCase) -> Vec<Span> {
    let scene = Scene {
        case,
        positions: evaluated(case).unwrap(),
        groups: scoped_triangles(case).unwrap(),
    };
    let (min, max) = scene
        .positions
        .chunks_exact(3)
        .map(|p| p[2])
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), z| {
            (a.min(z), b.max(z))
        });
    let [low, high] = case.clip.unwrap_or([min - 1., max + 1.]);
    let view = OrthographicView {
        frame: ViewFrame {
            origin_metres: [0., 0., high],
            right: [1., 0., 0.],
            up: [0., 1., 0.],
            forward: [0., 0., -1.],
        },
        depth_metres: high - low,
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
    let report = bim_drawing::project(ProjectionRequest {
        input: ProjectionInput {
            scene: &scene,
            view: &view,
            options: &options,
        },
        context: ProjectionContextRef {
            result_id: id(&case.id),
            view_id: None,
            preparation: RevisionedIdRef {
                identity: id("evaluated-fixture"),
                revision: &case.revision,
            },
            style_catalog: None,
        },
        evidence: EvidenceMode::None,
    })
    .unwrap();
    report
        .view
        .segments
        .into_iter()
        .map(|s| s.ends_metres)
        .collect()
}

#[test]
fn baseline_adapter_reproduces_analytic_box_exterior() {
    let c = fixtures::box_case();
    assert!(compare::coverage(&compare::spans(&c.expected), &project(&c), 1e-4) > 0.99999);
}

#[test]
fn silhouette_improvement_and_legitimate_interior_features_are_distinct() {
    let c = fixtures::cylinder();
    let footprint = compare::spans(&probe(&c).rings);
    let expected = compare::spans(&c.expected);
    assert!(compare::coverage(&expected, &footprint, 1e-4) > 0.99999);
    assert!(compare::coverage(&expected, &project(&c), 1e-4) < 0.6);
    let roof = fixtures::roof();
    assert!(
        project(&roof)
            .iter()
            .any(|[a, b]| (a[1] - 1.).abs() < 1e-4 && (b[1] - 1.).abs() < 1e-4),
        "current core retains the roof ridge"
    );
    assert!(compare::spans(&probe(&roof).rings)
        .iter()
        .all(|[a, b]| (a[1] - 1.).abs() > 1e-4 || (b[1] - 1.).abs() > 1e-4));
}
