//! Current only. With one batch per mesh, occurrences are already unique.
//! Process each ordered topology partition separately and intern the surviving
//! contributors in source order. The general path handles shared meshes.
use super::*;
#[cfg(not(target_arch = "wasm32"))]
use rayon::prelude::*;

struct Partition {
    degenerate: Vec<usize>,
    findings: Findings,
    lines: Vec<(Endpoints, DerivationKind, Vec<usize>)>,
}

// Lexicographic order and equality are exactly the same as for the wide key.
// Reject instead of truncating. No rounding of the output coordinates.
fn pack([x, y, z]: VertexKey) -> Option<u64> {
    if !(-2097152..2097152).contains(&x)
        || !(-2097152..2097152).contains(&y)
        || !(-524288..524288).contains(&z)
    {
        return None;
    }
    Some((((x + 2097152) as u64) << 42) | (((y + 2097152) as u64) << 20) | ((z + 524288) as u64))
}

pub(in crate::engine) fn current(
    r: &ProjectionRequest<'_>,
    tables: &mut source::SourceTables,
) -> Result<(StageOutput, BTreeSet<usize>), ProjectionFailure> {
    let s = r.input.scene;
    let mut groups = BTreeMap::<_, Vec<usize>>::new();
    for i in 0..s.batch_count() {
        let b = s.batch(BatchHandle(i)).unwrap();
        if !b.participation.project {
            continue;
        }
        if b.mesh.0 != i {
            return feature_edges_policy(r, tables, true, true);
        }
        let scope = (b.object.0, s.adjacency_group(BatchHandle(i)).map(|g| g.0));
        groups.entry(scope).or_default().push(i);
    }
    let ordered: Vec<_> = groups.into_iter().collect();
    let mut diagnostics = vec![];
    let mut findings = Findings::default();
    let mut segments = vec![];
    // Keep only a bounded window of uninterned results live at once.
    for window in ordered.chunks(1024) {
        #[cfg(not(target_arch = "wasm32"))]
        let iter = window.par_iter();
        #[cfg(target_arch = "wasm32")]
        let iter = window.iter();
        let results: Vec<_> = iter
            .map(|(scope, ids)| partition(r, tables, Some(*scope), ids))
            .collect();
        for result in results {
            let part = result?;
            for i in part.degenerate {
                diagnostics.push(Diagnostic {
                    code: "derivation.degenerate_triangle".into(),
                    message: "Degenerate triangle excluded".into(),
                    severity: Severity::Warning,
                    stage: DiagnosticStage::Derivation,
                    target: DiagnosticTarget::InputBatch(i),
                });
            }
            findings.incomplete.extend(part.findings.incomplete);
            findings.diagnostics.extend(part.findings.diagnostics);
            for (ends, kind, ids) in part.lines {
                segments.push(attributed(r, tables, ends, kind, ids));
            }
        }
    }
    finish(tables, segments, diagnostics, findings)
}

fn partition(
    r: &ProjectionRequest<'_>,
    tables: &source::SourceTables,
    scope: AdjacencyScope,
    ids: &[usize],
) -> Result<Partition, ProjectionFailure> {
    // Fall back within this partition, before it can affect attribution.
    match collect_edges(r, tables, scope, ids, pack)? {
        Some(p) => Ok(p),
        None => Ok(collect_edges(r, tables, scope, ids, Some)?.expect("lossless wide key")),
    }
}

fn collect_edges<K: Ord + Copy + Send>(
    r: &ProjectionRequest<'_>,
    tables: &source::SourceTables,
    scope: AdjacencyScope,
    ids: &[usize],
    encode: impl Fn(VertexKey) -> Option<K>,
) -> Result<Option<Partition>, ProjectionFailure> {
    let key = vertex_key(r);
    let crease = r.input.options.tolerances.crease_angle_radians.cos();
    let mut invalid = BTreeSet::new();
    let mut result = Partition {
        degenerate: vec![],
        findings: Findings::default(),
        lines: vec![],
    };
    let mut faces = Vec::new();
    let mut half = Vec::new();
    let resource = |_| failure(r, "projection.resource_limit", "Edge allocation failed");
    for &i in ids {
        let b = r.input.scene.batch(BatchHandle(i)).unwrap();
        let mesh = r.input.scene.mesh(b.mesh).unwrap();
        for t in b.triangles.clone() {
            let c = cut::triangle(r, &b, &mesh, t);
            let Some((n, len)) = face_normal(r, c)? else {
                continue;
            };
            let [Some(a), Some(d), Some(e)] = c.map(|v| encode(key(v))) else {
                return Ok(None);
            };
            let keys = [a, d, e];
            if len <= 1e-12 {
                for k in 0..3 {
                    let (a, b) = (keys[k], keys[(k + 1) % 3]);
                    invalid.insert((a.min(b), a.max(b)));
                }
                result.findings.incomplete.insert(b.object.0);
                result.degenerate.push(i);
                continue;
            }
            let id = faces.len();
            faces.try_reserve(1).map_err(resource)?;
            faces.push((c, n.map(|x| x / len), i));
            half.try_reserve(3).map_err(resource)?;
            for k in 0..3 {
                let (a, b) = (keys[k], keys[(k + 1) % 3]);
                // The ordinal breaks all ties in original face and corner order.
                half.push((a.min(b), a.max(b), id * 3 + k, a <= b));
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    half.par_sort_unstable();
    #[cfg(target_arch = "wasm32")]
    half.sort_unstable();
    let mut j = 0;
    while j < half.len() {
        let (a, b, ix, forward) = half[j];
        let (c, n, _) = faces[ix / 3];
        let mut edge = Edge::new([c[ix % 3], c[(ix + 1) % 3]], n, a == b, forward);
        let start = j;
        while j < half.len() && half[j].0 == a && half[j].1 == b {
            let (_, _, ix, direction) = half[j];
            let (c, n, _) = faces[ix / 3];
            edge.add([c[ix % 3], c[(ix + 1) % 3]], n, direction, true, crease);
            j += 1;
        }
        let Some((ends, kind)) =
            result
                .findings
                .classify(r, tables, scope, &edge, invalid.contains(&(a, b)), true)
        else {
            continue;
        };
        let mut batches = vec![];
        for &(_, _, ix, _) in &half[start..j] {
            let i = faces[ix / 3].2;
            if batches.last() != Some(&i) {
                batches.push(i)
            }
        }
        result.lines.push((ends, kind, batches));
    }
    Ok(Some(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::FixtureScene;

    #[test]
    fn packed_keys_are_ordered_and_never_wrap() {
        let keys = [
            [-2097152, -2097152, -524288],
            [-1, 2097151, 524287],
            [0, -2097152, -524288],
            [0, 0, -1],
            [0, 0, 0],
            [2097151, 2097151, 524287],
        ];
        let packed = keys.map(|k| pack(k).unwrap());
        assert_eq!(packed[0], 0);
        assert_eq!(packed[5], u64::MAX);
        assert!(packed.windows(2).all(|p| p[0] < p[1]));
        for k in [
            [2097152, 0, 0],
            [0, -2097153, 0],
            [0, 0, 524288],
            [i64::MAX, 0, 0],
        ] {
            assert!(pack(k).is_none());
        }
    }

    #[test]
    fn compact_and_wide_paths_match_ordered_occurrences() {
        let mut s = FixtureScene::quad();
        s.meshes[0].1.extend([0, 2, 1, 1, 1, 1]);
        s.batches[0].range.end += 2;
        for i in 0..132 {
            s.add(
                vec![0., 0., -0.8, 2., 0., -1., 1., 1., -0.8],
                vec![0, 1, 2],
                0,
            );
            let b = s.batches.last_mut().unwrap();
            b.flags.project = true;
            b.placement.translation_metres[0] = i as f64;
        }
        s.adjacency_groups = (0..s.batches.len())
            .map(|i| Some(AdjacencyGroup(i % 131)))
            .collect();
        for x in [0., 1000000.] {
            s.batches[0].placement.translation_metres[0] = x;
            let r = s.request("order");
            let mut a = source::build_tables(&s);
            let mut b = source::build_tables(&s);
            let (left, inc) = feature_edges_policy(&r, &mut a, true, true).unwrap();
            let (right, other) = current(&r, &mut b).unwrap();
            assert_eq!(inc, other);
            assert_eq!(
                format!("{:?}", left.diagnostics),
                format!("{:?}", right.diagnostics)
            );
            assert_eq!(a.attributions, b.attributions);
            assert_eq!(left.segments.len(), right.segments.len());
            for (p, q) in left.segments.iter().zip(right.segments) {
                assert_eq!(p.ends, q.ends);
                assert_eq!(p.contributors, q.contributors);
            }
        }
    }
}
