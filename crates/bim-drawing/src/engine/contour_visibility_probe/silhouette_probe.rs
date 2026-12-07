//! Bounded direct-edge experiment. No production provider or profile.
mod comparison;
use super::*;
use std::collections::{BTreeMap, BTreeSet};
const BOUNDARY: u8 = 1;
const CREASE: u8 = 2;
const SILHOUETTE: u8 = 4;
const TRIANGLE_LIMIT: usize = 4096;
const EDGE_LIMIT: usize = 12288;
const CANDIDATE_LIMIT: usize = 4096;
#[derive(Clone, Debug)]
struct Face {
    object: usize,
    mesh: usize,
    ordinal: usize,
    placement: Placement,
    declarations: Vec<usize>,
    points: [P3; 3],
    normal: P3,
}
#[derive(Clone, Debug)]
struct Candidate {
    original: [P3; 2],
    ends: [P3; 2],
    faces: Vec<Face>,
    kinds: u8,
}
fn bits(v: f64) -> u64 {
    if v == 0. {
        0
    } else {
        v.to_bits()
    }
}
fn near(a: P3, b: P3) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() <= 1e-10)
}
fn derive(r: &ProjectionRequest<'_>, limit: usize) -> Result<Vec<Candidate>, String> {
    crate::validate_request(r).map_err(|e| format!("InvalidInput: {e:?}"))?;
    let mut faces: BTreeMap<(usize, usize, usize, Vec<u64>), Face> = BTreeMap::new();
    let mut delivered = 0;
    for bi in 0..r.input.scene.batch_count() {
        let b = r.input.scene.batch(BatchHandle(bi)).unwrap();
        if !b.participation.project {
            continue;
        }
        let placement: Vec<_> = std::iter::once(b.placement.metres_per_unit)
            .chain(b.placement.linear.into_iter().flatten())
            .chain(b.placement.translation_metres)
            .map(bits)
            .collect();
        let mesh = r.input.scene.mesh(b.mesh).unwrap();
        for ordinal in b.triangles.clone() {
            delivered += 1;
            if delivered > 16384 {
                return Err("ResourceLimit: delivered triangles".into());
            }
            let key = (b.object.0, b.mesh.0, ordinal, placement.clone());
            if let Some(face) = faces.get_mut(&key) {
                face.declarations.push(bi);
                continue;
            }
            if faces.len() >= TRIANGLE_LIMIT {
                return Err("ResourceLimit: unique triangles".into());
            }
            let points = cut::triangle(r, &b, &mesh, ordinal);
            let a: [f64; 3] = std::array::from_fn(|k| points[1][k] - points[0][k]);
            let d: [f64; 3] = std::array::from_fn(|k| points[2][k] - points[0][k]);
            let n = [
                a[1] * d[2] - a[2] * d[1],
                a[2] * d[0] - a[0] * d[2],
                a[0] * d[1] - a[1] * d[0],
            ];
            let size = n.iter().map(|n| n * n).sum::<f64>().sqrt();
            if !size.is_finite() || size <= 1e-12 {
                return Err("Unsupported: degenerate triangle".into());
            }
            faces.insert(
                key,
                Face {
                    object: b.object.0,
                    mesh: b.mesh.0,
                    ordinal,
                    placement: b.placement.clone(),
                    declarations: vec![bi],
                    points,
                    normal: n.map(|n| n / size),
                },
            );
        }
    }
    // Same grid/phase as existing feature selection; a noncoincident collision
    // is refused here rather than silently repairing an actual small gap.
    let snap = r.input.options.tolerances.edge_snap_metres;
    let scene_origin = r.input.scene.frame().origin_metres;
    let view_origin = r.input.view.frame.origin_metres;
    let phase = std::array::from_fn::<_, 3, _>(|k| {
        ((scene_origin[k] % snap) / snap + (view_origin[k] % snap) / snap).rem_euclid(1.)
    });
    let key = |p: P3| {
        let delta = [p[0], p[1], -p[2]];
        std::array::from_fn::<_, 3, _>(|k| (delta[k] / snap + phase[k] + 0.5).floor() as i64)
    };
    struct Edge {
        ends: [P3; 2],
        faces: Vec<(Face, bool)>,
    }
    let mut edges: BTreeMap<(usize, [i64; 3], [i64; 3]), Edge> = BTreeMap::new();
    for face in faces.into_values() {
        for i in 0..3 {
            let mut ends = [face.points[i], face.points[(i + 1) % 3]];
            let [a, b] = ends.map(key);
            if a == b {
                return Err("Unsupported: snapped degenerate edge".into());
            }
            let forward = a < b;
            let (a, b) = if forward {
                (a, b)
            } else {
                ends.swap(0, 1);
                (b, a)
            };
            let id = (face.object, a, b);
            if !edges.contains_key(&id) && edges.len() >= EDGE_LIMIT {
                return Err("ResourceLimit: adjacency edges".into());
            }
            let edge = edges.entry(id).or_insert_with(|| Edge {
                ends,
                faces: vec![],
            });
            if !near(ends[0], edge.ends[0]) || !near(ends[1], edge.ends[1]) {
                return Err("Unsupported: noncoincident grid collision".into());
            }
            edge.faces.push((face.clone(), forward));
        }
    }
    let mut result = vec![];
    for edge in edges.into_values() {
        if edge.faces.len() > 2 {
            return Err("Unsupported: more than two incident faces".into());
        }
        let mut kinds = 0;
        if edge.faces.len() == 1 {
            kinds |= BOUNDARY;
        } else {
            let ((a, ad), (b, bd)) = (&edge.faces[0], &edge.faces[1]);
            if ad == bd {
                return Err("Unsupported: inconsistent winding".into());
            }
            let dot = (0..3).map(|k| a.normal[k] * b.normal[k]).sum::<f64>();
            if dot < r.input.options.tolerances.crease_angle_radians.cos() {
                kinds |= CREASE;
            }
            let sign = |n: f64| {
                if n.abs() <= 1e-10 {
                    0
                } else if n > 0. {
                    1
                } else {
                    -1
                }
            };
            if sign(a.normal[2]) != sign(b.normal[2]) {
                kinds |= SILHOUETTE;
            }
        }
        if kinds == 0 {
            continue;
        }
        if let Some(ends) = super::super::edges::clip(edge.ends, r.input.view.depth_metres) {
            if length(ends) <= 1e-12 {
                continue;
            }
            if result.len() >= limit {
                return Err("ResourceLimit: candidates".into());
            }
            result.push(Candidate {
                original: edge.ends,
                ends,
                faces: edge.faces.into_iter().map(|(f, _)| f).collect(),
                kinds,
            });
        }
    }
    Ok(result)
}
fn packet_path(id: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/verification/contour-support/evidence")
        .join(format!("{id}.json"))
}
fn fixture(id: &str) -> Value {
    serde_json::from_slice(&std::fs::read(packet_path(id)).unwrap()).unwrap()
}
fn with_request<T>(p: &Value, f: impl FnOnce(&ProjectionRequest<'_>) -> T) -> T {
    let scene = scene(&p["scene"]).unwrap();
    let view = OrthographicView {
        frame: ViewFrame {
            origin_metres: array(&p["view"]["origin"]).unwrap(),
            right: [1., 0., 0.],
            up: [0., 1., 0.],
            forward: [0., 0., -1.],
        },
        depth_metres: number(&p["view"]["depth"]).unwrap(),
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
    let id = PersistentIdRef {
        scheme: "direct-silhouette-probe",
        value: "fixture",
    };
    let r = ProjectionRequest {
        input: ProjectionInput {
            scene: &scene,
            view: &view,
            options: &options,
        },
        context: ProjectionContextRef {
            result_id: id,
            view_id: None,
            preparation: RevisionedIdRef {
                identity: id,
                revision: scene.revision(),
            },
            style_catalog: None,
        },
        evidence: EvidenceMode::None,
    };
    crate::validate_request(&r).unwrap();
    f(&r)
}
fn candidates(id: &str) -> Result<Vec<Candidate>, String> {
    with_request(&fixture(id), |r| derive(r, CANDIDATE_LIMIT))
}
#[test]
fn cylinder_has_two_direct_side_silhouettes() {
    let c = candidates("horizontal-cylinder-24").unwrap();
    let sides: Vec<_> = c
        .iter()
        .filter(|c| c.kinds & SILHOUETTE != 0 && (c.ends[0][0] - c.ends[1][0]).abs() > 2.9)
        .collect();
    assert_eq!(sides.len(), 2);
    for side in sides {
        assert!((side.ends[0][1].abs() - 1.).abs() < 1e-8);
        assert_eq!(side.faces.len(), 2);
    }
    assert!(!c.iter().any(|c| c.kinds == 0));
}
#[test]
fn coincident_sources_keep_independent_adjacency_and_declarations() {
    let c = candidates("equal-id-two-sources").unwrap();
    assert_eq!(c.len(), 8);
    assert_eq!(
        c.iter()
            .flat_map(|c| c.faces.iter().map(|f| f.object))
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([0, 1])
    );
    let repeated = candidates("repeated-placements").unwrap();
    assert_eq!(repeated.len(), 8);
    assert!(repeated
        .iter()
        .any(|c| c.faces.iter().any(|f| f.declarations == [0, 1])));
    assert!(repeated.iter().any(|c| c.ends.iter().all(|p| p[0] >= 3.)));
}
#[test]
fn reversed_winding_and_delivery_order_preserve_candidates() {
    let p = fixture("ring-hole");
    let mut reversed = p.clone();
    for mesh in reversed["scene"]["meshes"].as_array_mut().unwrap() {
        let indices = mesh["indices"].as_array_mut().unwrap();
        for t in indices.as_chunks_mut::<3>().0 {
            t.swap(0, 2);
        }
        let groups: Vec<_> = indices
            .as_chunks::<3>()
            .0
            .iter()
            .rev()
            .flat_map(|t| t.to_vec())
            .collect();
        *indices = groups;
    }
    let key = |cs: Vec<Candidate>| {
        cs.into_iter()
            .map(|c| {
                let mut p = c.ends.map(|p| p.map(f64::to_bits));
                p.sort();
                p
            })
            .collect::<BTreeSet<_>>()
    };
    let a = with_request(&p, |r| derive(r, CANDIDATE_LIMIT).unwrap());
    assert_eq!(a.len(), 8);
    assert_eq!(
        key(a),
        key(with_request(&reversed, |r| derive(r, CANDIDATE_LIMIT).unwrap()))
    );
}
#[test]
fn invalid_topology_and_budget_refuse_instead_of_empty() {
    assert!(candidates("tied-surfaces").is_err());
    let mut p = fixture("ramp");
    p["scene"]["meshes"][0]["indices"] = json!([0, 1, 2, 0, 3, 2]);
    assert!(with_request(&p, |r| derive(r, CANDIDATE_LIMIT)).is_err());
    assert!(with_request(&fixture("ramp"), |r| derive(r, 0)).is_err());
}
#[test]
fn three_face_and_snapped_edge_diagnoses_are_independent() {
    for (positions, indices, triangles, reason) in [
        (
            vec![0., 0., 3., 2., 0., 3., 0., 1., 3., 0., -1., 3., 0., 0., 2.],
            vec![0, 1, 2, 1, 0, 3, 0, 1, 4],
            3,
            "Unsupported: more than two incident faces",
        ),
        (
            vec![0., 0., 3., 0.00001, 0., 3., 0., 1., 3.],
            vec![0, 1, 2],
            1,
            "Unsupported: snapped degenerate edge",
        ),
    ] {
        let mut p = control();
        p["scene"]["meshes"][0]["positions"] = json!(positions);
        p["scene"]["meshes"][0]["indices"] = json!(indices);
        p["scene"]["batches"][0]["triangles"] = json!([0, triangles]);
        assert_eq!(
            with_request(&p, |r| derive(r, CANDIDATE_LIMIT)).unwrap_err(),
            reason
        );
    }
}
#[test]
fn winding_and_order_independently_preserve_classification_and_support() {
    for id in ["ring-hole", "ramp", "horizontal-cylinder-24"] {
        let p = fixture(id);
        let original = with_request(&p, |r| {
            comparison::signature(r, &derive(r, CANDIDATE_LIMIT).unwrap()).unwrap()
        });
        for reverse in [false, true] {
            let mut transformed = p.clone();
            for mesh in transformed["scene"]["meshes"].as_array_mut().unwrap() {
                let indices = mesh["indices"].as_array_mut().unwrap();
                if reverse {
                    for t in indices.as_chunks_mut::<3>().0 {
                        t.swap(0, 2);
                    }
                } else {
                    *indices = indices
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .rev()
                        .flat_map(|t| t.to_vec())
                        .collect();
                }
            }
            let actual = with_request(&transformed, |r| {
                comparison::signature(r, &derive(r, CANDIDATE_LIMIT).unwrap()).unwrap()
            });
            assert_eq!(original, actual, "{id}, reverse={reverse}");
        }
    }
}
