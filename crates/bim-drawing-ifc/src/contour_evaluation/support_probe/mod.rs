//! Test-only geometric support recovery, not opaque overlay causation.
mod catalogue;
mod fixtures;
mod lift;
mod packet;
mod report;
use bim_drawing::{input::*, output::*};
use std::collections::BTreeMap;

type P3 = [f64; 3];
type P2 = [f64; 2];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutlineInputMode {
    WholeObject,
    ClippedShell,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProbeFailure {
    InvalidInput,
    Unsupported,
    ResourceLimit,
    NumericallyUnresolved,
}
#[derive(Clone, Copy, Debug)]
struct ProbeLimits {
    triangles: usize,
    edges: usize,
    intervals: usize,
    spans: usize,
    crossings: usize,
    pairs: usize,
}
impl Default for ProbeLimits {
    fn default() -> Self {
        Self {
            triangles: 4096,
            edges: 512,
            intervals: 8192,
            spans: 4096,
            crossings: 131072,
            pairs: 2097152,
        }
    }
}
#[derive(Clone, Debug)]
struct GroupScope {
    source: SourceHandle,
    object: ObjectHandle,
    batches: Vec<BatchHandle>,
}
#[derive(Clone, Debug)]
struct TriangleRef {
    mesh: MeshHandle,
    ordinal: usize,
    placement: Placement,
    declarations: Vec<BatchHandle>,
}
#[derive(Clone, Debug)]
struct SurfaceTriangle {
    points: [P3; 3],
    origin: TriangleRef,
}
#[derive(Clone, Debug)]
struct HelperTriangle {
    points: [P3; 3],
    weights: [P3; 3],
    parent: usize,
}
#[derive(Clone, Debug)]
struct SurfaceCatalogue {
    triangles: Vec<SurfaceTriangle>,
    helper: Vec<HelperTriangle>,
    frame: SceneFrame,
    source: SourceSnapshot,
    object: Identity,
    scope: GroupScope,
    depth: f64,
    conversion: f64,
    uv_error: f64,
    mode: OutlineInputMode,
}

fn id(s: &str) -> PersistentIdRef<'_> {
    PersistentIdRef {
        scheme: "support-probe",
        value: s,
    }
}
fn request<'a>(
    scene: &'a dyn ProjectionScene,
    view: &'a OrthographicView,
    options: &'a ProjectionOptions,
) -> ProjectionRequest<'a> {
    ProjectionRequest {
        input: ProjectionInput {
            scene,
            view,
            options,
        },
        context: ProjectionContextRef {
            result_id: id("probe"),
            view_id: None,
            preparation: RevisionedIdRef {
                identity: id("fixture"),
                revision: scene.revision(),
            },
            style_catalog: None,
        },
        evidence: EvidenceMode::None,
    }
}
fn options() -> ProjectionOptions {
    ProjectionOptions {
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
    }
}
fn default_view() -> OrthographicView {
    OrthographicView {
        frame: ViewFrame {
            origin_metres: [0., 0., 4.],
            right: [1., 0., 0.],
            up: [0., 1., 0.],
            forward: [0., 0., -1.],
        },
        depth_metres: 4.,
        crop: None,
    }
}

#[test]
fn catalogue_preserves_frame_source_and_occurrence() {
    let mut scene = fixtures::Scene::ramp();
    scene.add_occurrence("second-source", [0.; 3]);
    let (view, opts) = (default_view(), options());
    let r = request(&scene, &view, &opts);
    let a = catalogue::build_catalogue(
        &r,
        scene.group(0),
        OutlineInputMode::WholeObject,
        &ProbeLimits::default(),
    )
    .unwrap();
    let b = catalogue::build_catalogue(
        &r,
        scene.group(1),
        OutlineInputMode::WholeObject,
        &ProbeLimits::default(),
    )
    .unwrap();
    assert_eq!(a.frame.coordinate_system, scene.frame_id);
    assert_ne!(a.source.identity, b.source.identity);
    assert_eq!(a.object, b.object);
    assert_eq!(a.triangles[0].points[0], [0., 0., 1.]);
}
#[test]
fn delivery_dedup_includes_placement_and_attribution() {
    let mut scene = fixtures::Scene::ramp();
    scene.batches.push(scene.batches[0].clone());
    let mut placed = scene.batches[0].clone();
    placed.placement.translation_metres[0] = 3.;
    scene.batches.push(placed);
    let (view, opts) = (default_view(), options());
    let c = catalogue::build_catalogue(
        &request(&scene, &view, &opts),
        scene.group(0),
        OutlineInputMode::WholeObject,
        &ProbeLimits::default(),
    )
    .unwrap();
    assert_eq!(c.triangles.len(), 4);
    assert_eq!(c.triangles[0].origin.declarations.len(), 2);
    assert_eq!(scene.batch_count(), 3);
}
#[test]
fn clipped_vertices_retain_original_triangle_barycentrics() {
    let scene = fixtures::Scene::ramp();
    let mut view = default_view();
    view.depth_metres = 2.;
    let opts = options();
    let c = catalogue::build_catalogue(
        &request(&scene, &view, &opts),
        scene.group(0),
        OutlineInputMode::ClippedShell,
        &ProbeLimits::default(),
    )
    .unwrap();
    assert!(c
        .helper
        .iter()
        .any(|t| t.points.iter().any(|p| (p[2] - 2.).abs() < 1e-12)));
    for t in &c.helper {
        for (p, w) in t.points.iter().zip(t.weights) {
            assert!((w.iter().sum::<f64>() - 1.).abs() < 1e-12);
            let original = c.triangles[t.parent].points;
            for k in 0..3 {
                assert!((p[k] - (0..3).map(|i| w[i] * original[i][k]).sum::<f64>()).abs() < 1e-12);
            }
        }
    }
}
#[test]
fn invalid_or_mixed_scope_is_explicit() {
    let mut scene = fixtures::Scene::ramp();
    scene.batches.push(scene.batches[0].clone());
    scene.batches[1].part = Some(Identity::SnapshotLocal("different".into()));
    let (view, opts) = (default_view(), options());
    assert!(matches!(
        catalogue::build_catalogue(
            &request(&scene, &view, &opts),
            scene.group(0),
            OutlineInputMode::WholeObject,
            &ProbeLimits::default()
        ),
        Err(ProbeFailure::Unsupported)
    ));
    scene.indices[0][0] = 999;
    assert!(matches!(
        catalogue::build_catalogue(
            &request(&scene, &view, &opts),
            scene.group(0),
            OutlineInputMode::WholeObject,
            &ProbeLimits::default()
        ),
        Err(ProbeFailure::InvalidInput)
    ));
}
