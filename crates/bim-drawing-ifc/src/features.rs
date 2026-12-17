//! Optional complete-object evidence. Ordinary projection does not hash meshes.
use crate::*;
use bim_drawing::{
    compare::*,
    output::{Identity, ObjectKey},
};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug)]
pub(crate) struct GeometryFeature {
    bounds: [[f64; 3]; 2],
    orientation: [[f64; 3]; 3],
    digest: [u8; 32],
    class: GeometryFeatureClass,
}

impl PreparedIfc {
    /// Optional source evidence for comparison, scoped by the caller's persistent
    /// source occurrence. Missing/ambiguous IDs or unsupported placement/geometry
    /// produce no evidence. This does not certify projection or repair geometry.
    pub fn feature_evidence(
        &self,
        result_id: PersistentId,
        source: PersistentId,
    ) -> FeatureEvidenceSet {
        let cached = self.features.get_or_init(|| self.build_features());
        let objects = cached
            .iter()
            .enumerate()
            .filter_map(|(i, feature)| {
                let f = feature.as_ref()?;
                let global_id = self.objects[i].global_id.as_ref()?;
                if self.ambiguous_global_ids.contains(global_id) {
                    return None;
                }
                Some(ObjectFeatureEvidence {
                    object: ObjectKey {
                        source: source.clone(),
                        identity: Identity::Persistent(PersistentId {
                            scheme: "ifc.globalid".into(),
                            value: global_id.clone(),
                        }),
                    },
                    bounds_metres: f.bounds,
                    source_orientation: f.orientation,
                    normalized_shape_digest: f.digest,
                    class: f.class.clone(),
                })
            })
            .collect();
        FeatureEvidenceSet::new(result_id, objects)
    }

    fn build_features(&self) -> Vec<Option<GeometryFeature>> {
        let mut meshes = vec![vec![]; self.objects.len()];
        for mesh in &self.meshes {
            meshes[mesh.object].push(mesh);
        }
        meshes
            .iter()
            .enumerate()
            .map(|(i, meshes)| {
                let source = self.source_geometry[i]?;
                if (source.assembly_digest.is_some()
                    || source.faceted.is_some()
                    || source.swept.is_some())
                    && (self.geometry_quality.unlocalized
                        || self
                            .geometry_quality
                            .affected_step_ids
                            .contains(&self.objects[i].step_id))
                {
                    return None;
                }
                let orientation = source.orientation;
                for r in 0..3 {
                    for c in 0..3 {
                        let dot: f64 = (0..3).map(|k| orientation[r][k] * orientation[c][k]).sum();
                        if !dot.is_finite() || (dot - if r == c { 1. } else { 0. }).abs() > 1e-9 {
                            return None;
                        }
                    }
                }
                let bounds = self.objects[i].bounds_local_metres.as_ref()?;
                let min = bounds.min_metres;
                let max = bounds.max_metres;
                if !(0..3).all(|a| max[a] - min[a] > 2e-6) {
                    return None;
                }
                let evaluated_bounds = [
                    std::array::from_fn(|a| min[a] + self.anchor[a]),
                    std::array::from_fn(|a| max[a] + self.anchor[a]),
                ];
                if let Some(faceted) = source.faceted {
                    // The authored shape is exact, audited and independent of
                    // external feature relationships. Its digest survives the
                    // f32 world-coordinate rounding in the evaluated mesh.
                    let triangle_count = meshes.iter().map(|m| m.indices.len() / 3).sum::<usize>();
                    if triangle_count == 0 {
                        return None;
                    }
                    let mut hash = Sha256::new();
                    hash.update(b"bim-drawing-ifc/evaluated-direct-faceted-body/1\0");
                    hash.update(faceted.digest);
                    hash.update((triangle_count as u64).to_le_bytes());
                    return Some(GeometryFeature {
                        bounds: if matches_evaluated_bounds(faceted.bounds_metres, evaluated_bounds)
                        {
                            faceted.bounds_metres
                        } else {
                            evaluated_bounds
                        },
                        orientation,
                        digest: hash.finalize().into(),
                        class: GeometryFeatureClass::EvaluatedMesh,
                    });
                }
                let mut triangles = Vec::new();
                let mut box_geometry = source.assembly_digest.is_none().then(Vec::new);
                for mesh in meshes {
                    for indices in mesh.indices.as_chunks::<3>().0 {
                        let mut triangle = [[0i64; 3]; 3];
                        let mut corners = [[0i64; 3]; 3];
                        for (end, index) in indices.iter().enumerate() {
                            for axis in 0..3 {
                                let position = mesh.positions[*index as usize * 3 + axis] as f64;
                                // Digest rounding must never repair a dent.
                                corners[end][axis] = if position == min[axis] {
                                    0
                                } else if position == max[axis] {
                                    1000
                                } else {
                                    box_geometry = None;
                                    0
                                };
                                let relative = (position - min[axis]) * 1e6;
                                if !relative.is_finite() || relative.abs() >= (1u64 << 52) as f64 {
                                    return None;
                                }
                                triangle[end][axis] = relative.round() as i64;
                            }
                        }
                        if triangle[0] == triangle[1]
                            || triangle[1] == triangle[2]
                            || triangle[2] == triangle[0]
                        {
                            return None;
                        }
                        // Cyclic rotation preserves winding. Sorting the vertices
                        // independently would lose inward/outward distinctions.
                        let start = (0..3).min_by_key(|i| triangle[*i]).unwrap();
                        triangles.push(std::array::from_fn::<_, 3, _>(|j| {
                            triangle[(start + j) % 3]
                        }));
                        if let Some(geometry) = &mut box_geometry {
                            geometry.push(corners);
                        }
                    }
                }
                if triangles.is_empty() {
                    return None;
                }
                triangles.sort_unstable();
                let class = box_geometry
                    .as_deref()
                    .and_then(complete_box)
                    .map_or(GeometryFeatureClass::EvaluatedMesh, |outward| {
                        GeometryFeatureClass::CompleteAxisAlignedBox { outward }
                    });
                if let Some(swept) = source.swept {
                    // This is a cross-check on the source frame, not a way to
                    // infer motion from similar bounds or evaluated triangles.
                    if !matches_evaluated_bounds(swept.bounds_metres, evaluated_bounds) {
                        return None;
                    }
                    return Some(GeometryFeature {
                        bounds: swept.bounds_metres,
                        orientation,
                        digest: swept.digest,
                        class,
                    });
                }
                let mut hash = Sha256::new();
                if let Some(local_digest) = source.assembly_digest {
                    // A distinct domain is used only for newly supported bodies.
                    // All existing single-body evidence remains byte-compatible.
                    hash.update(b"bim-drawing-ifc/evaluated-rectangular-assembly/1\0");
                    hash.update(local_digest);
                } else {
                    hash.update(b"bim-drawing-ifc/evaluated-triangles-micrometre/1\0");
                }
                hash.update((triangles.len() as u64).to_le_bytes());
                for triangle in &triangles {
                    for point in triangle {
                        for coordinate in point {
                            hash.update(coordinate.to_le_bytes());
                        }
                    }
                }
                Some(GeometryFeature {
                    bounds: evaluated_bounds,
                    orientation,
                    digest: hash.finalize().into(),
                    class,
                })
            })
            .collect()
    }
}

fn matches_evaluated_bounds(source: [[f64; 3]; 2], evaluated: [[f64; 3]; 2]) -> bool {
    const MAX_SOURCE_BOUND_ERROR_METRES: f64 = 0.00005;
    source
        .iter()
        .flatten()
        .zip(evaluated.iter().flatten())
        .all(|(source, evaluated)| (source - evaluated).abs() <= MAX_SOURCE_BOUND_ERROR_METRES)
}

// Deliberately bounded proof: 8 welded corners, 12 distinct triangles, every
// face covered exactly once and every edge closed with consistent winding.
// Extra bodies, opening edges, open shells and duplicate deliveries fail.
fn complete_box(triangles: &[[[i64; 3]; 3]]) -> Option<bool> {
    if triangles.len() != 12 {
        return None;
    }
    let vertices: BTreeSet<_> = triangles.iter().flatten().copied().collect();
    if vertices.len() != 8 {
        return None;
    }
    let max: [i64; 3] = std::array::from_fn(|a| vertices.iter().map(|p| p[a]).max().unwrap_or(0));
    if max.iter().any(|a| *a <= 2)
        || vertices
            .iter()
            .any(|p| (0..3).any(|a| p[a] != 0 && p[a] != max[a]))
    {
        return None;
    }
    let mut faces: [Vec<[[i64; 3]; 3]>; 6] = std::array::from_fn(|_| vec![]);
    let mut unique = BTreeSet::new();
    let mut edges = BTreeMap::<([i64; 3], [i64; 3]), (usize, i32)>::new();
    let mut winding = None;
    for triangle in triangles {
        let mut unordered = *triangle;
        unordered.sort_unstable();
        if !unique.insert(unordered) {
            return None;
        }
        let (axis, side) = (0..3).find_map(|a| {
            (triangle[0][a] == triangle[1][a] && triangle[1][a] == triangle[2][a])
                .then_some((a, usize::from(triangle[0][a] != 0)))
        })?;
        let u = (axis + 1) % 3;
        let v = (axis + 2) % 3;
        let cross = (triangle[1][u] - triangle[0][u]) as i128
            * (triangle[2][v] - triangle[0][v]) as i128
            - (triangle[1][v] - triangle[0][v]) as i128 * (triangle[2][u] - triangle[0][u]) as i128;
        if cross.abs() != max[u] as i128 * max[v] as i128 {
            return None;
        }
        let outward = (cross > 0) == (side == 1);
        if winding.is_some_and(|w| w != outward) {
            return None;
        }
        winding = Some(outward);
        faces[axis * 2 + side].push(*triangle);
        for i in 0..3 {
            let a = triangle[i];
            let b = triangle[(i + 1) % 3];
            let (key, direction) = if a < b { ((a, b), 1) } else { ((b, a), -1) };
            let edge = edges.entry(key).or_default();
            edge.0 += 1;
            edge.1 += direction;
        }
    }
    if faces.iter().any(|f| f.len() != 2)
        || edges
            .values()
            .any(|(count, direction)| *count != 2 || *direction != 0)
    {
        return None;
    }
    winding
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_submicrometre_dent_is_not_silently_repaired_into_a_complete_box() {
        let id = || PersistentId {
            scheme: "test".into(),
            value: "source".into(),
        };
        let mut model = load_ifc(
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
        .model;
        model.meshes[0].positions[0] += 0.0000001;
        let result = model.feature_evidence(id(), id());
        assert_eq!(result.objects[0].class, GeometryFeatureClass::EvaluatedMesh);
    }
    fn box_triangles() -> Vec<[[i64; 3]; 3]> {
        let point = |n: usize| {
            [
                ((n & 1) * 4_000_000) as i64,
                (((n >> 1) & 1) * 200_000) as i64,
                (((n >> 2) & 1) * 3_000_000) as i64,
            ]
        };
        let faces = [
            [0, 2, 3, 1],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 4, 6, 2],
            [1, 3, 7, 5],
        ];
        faces
            .into_iter()
            .flat_map(|q| {
                [
                    [point(q[0]), point(q[1]), point(q[2])],
                    [point(q[0]), point(q[2]), point(q[3])],
                ]
            })
            .collect()
    }
    #[test]
    fn box_proof_rejects_open_duplicate_and_inconsistently_wound_meshes() {
        let mut triangles = box_triangles();
        assert_eq!(complete_box(&triangles), Some(true));
        triangles.pop();
        assert_eq!(complete_box(&triangles), None);
        let mut triangles = box_triangles();
        triangles[0] = triangles[1];
        assert_eq!(complete_box(&triangles), None);
        let mut triangles = box_triangles();
        triangles[0].swap(1, 2);
        assert_eq!(complete_box(&triangles), None);
        for t in &mut triangles {
            t.swap(1, 2);
        }
        assert_eq!(complete_box(&triangles), None);
        let mut triangles = box_triangles();
        for t in &mut triangles {
            t.swap(1, 2);
        }
        assert_eq!(complete_box(&triangles), Some(false));
        triangles.extend(box_triangles());
        assert_eq!(complete_box(&triangles), None);
    }
}
