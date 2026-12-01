// Suite/OCS scene-level welded adjacency, adapted to borrowed batches and f64.
// Modified 2026-12-01 for occurrence handling and direct attribution.
// LGPL-3.0-or-later; see docs/provenance/first-floor-plan-slice.md.
use super::*;
use std::collections::BTreeMap;
pub(crate) fn at([a, b]: [[f64; 3]; 2], t: f64) -> [f64; 3] {
    std::array::from_fn(|k| a[k] + t * (b[k] - a[k]))
}
pub(crate) fn clip([a, b]: [[f64; 3]; 2], depth: f64) -> Option<[[f64; 3]; 2]> {
    let (mut lo, mut hi) = (0f64, 1f64);
    let dz = b[2] - a[2];
    if dz.abs() > 1e-9 {
        let (u, v) = (-a[2] / dz, (depth - a[2]) / dz);
        lo = lo.max(u.min(v));
        hi = hi.min(u.max(v));
    } else if a[2] < 0. || a[2] > depth {
        return None;
    }
    (lo < hi).then(|| [at([a, b], lo), at([a, b], hi)])
}
struct Face {
    c: [[f64; 3]; 3],
    batches: Vec<usize>,
}
struct Edge {
    ends: [[f64; 3]; 2],
    normal: [f64; 3],
    faces: usize,
    sharp: bool,
    batches: Vec<usize>,
}
pub(crate) fn feature_edges(
    r: &ProjectionRequest<'_>,
    tables: &mut source::SourceTables,
) -> Result<StageOutput, ProjectionFailure> {
    let mut occurrences = BTreeMap::new();
    for i in 0..r.input.scene.batch_count() {
        let b = r.input.scene.batch(BatchHandle(i)).unwrap();
        if !b.participation.project {
            continue;
        }
        let placement: Vec<_> = std::iter::once(b.placement.metres_per_unit)
            .chain(b.placement.linear.into_iter().flatten())
            .chain(b.placement.translation_metres)
            .map(|v| if v == 0. { 0 } else { v.to_bits() })
            .collect();
        let mesh = r.input.scene.mesh(b.mesh).unwrap();
        for t in b.triangles.clone() {
            let f = occurrences
                .entry((b.object.0, b.mesh.0, t, placement.clone()))
                .or_insert_with(|| Face {
                    c: cut::triangle(r, &b, &mesh, t),
                    batches: vec![],
                });
            f.batches.push(i);
        }
    }
    let snap = r.input.options.tolerances.edge_snap_metres;
    let key = |p: [f64; 3]| p.map(|v| (v / snap).round() as i64);
    let mut map: BTreeMap<([i64; 3], [i64; 3]), Edge> = BTreeMap::new();
    let mut diagnostics = vec![];
    for Face { c, batches } in occurrences.into_values() {
        let lo = c.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
        let hi = c.iter().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
        if hi < 0. || lo > r.input.view.depth_metres {
            continue;
        }
        let u = std::array::from_fn::<_, 3, _>(|k| c[1][k] - c[0][k]);
        let v = std::array::from_fn::<_, 3, _>(|k| c[2][k] - c[0][k]);
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let len = n.iter().map(|v| v * v).sum::<f64>().sqrt();
        if !len.is_finite() {
            return Err(failure(
                r,
                "input.nonfinite_geometry",
                "Normal calculation overflow",
            ));
        }
        if len <= 1e-12 {
            diagnostics.push(Diagnostic {
                code: "derivation.degenerate_triangle".into(),
                message: "Degenerate triangle excluded".into(),
                severity: Severity::Warning,
                stage: DiagnosticStage::Derivation,
                target: DiagnosticTarget::InputBatch(batches[0]),
            });
            continue;
        }
        let n = n.map(|x| x / len);
        for k in 0..3 {
            let (a, b) = (c[k], c[(k + 1) % 3]);
            let (ka, kb) = (key(a), key(b));
            let id = if ka <= kb { (ka, kb) } else { (kb, ka) };
            let e = map.entry(id).or_insert_with(|| Edge {
                ends: [a, b],
                normal: n,
                faces: 0,
                sharp: false,
                batches: vec![],
            });
            e.faces += 1;
            e.sharp |= (0..3).map(|k| e.normal[k] * n[k]).sum::<f64>()
                < r.input.options.tolerances.crease_angle_radians.cos();
            e.batches.extend(&batches);
        }
    }
    let mut segments = vec![];
    for e in map.into_values() {
        if e.faces > 2 {
            diagnostics.push(Diagnostic {
                code: "derivation.ambiguous_topology".into(),
                message: "More than two incident faces; legacy face-count policy applied".into(),
                severity: Severity::Warning,
                stage: DiagnosticStage::Derivation,
                target: DiagnosticTarget::Global,
            });
        }
        if e.faces != 1 && !e.sharp {
            continue;
        }
        let Some(ends) = clip(e.ends, r.input.view.depth_metres) else {
            continue;
        };
        if length(ends) <= r.input.options.tolerances.min_segment_metres {
            continue;
        }
        let kind = if e.faces == 1 {
            DerivationKind::BoundaryEdge
        } else {
            DerivationKind::CreaseEdge
        };
        let mut contributors: Vec<_> = e
            .batches
            .into_iter()
            .map(|i| tables.attribution(&r.input.scene.batch(BatchHandle(i)).unwrap(), kind))
            .collect();
        contributors.sort_by_key(|i| i.0);
        contributors.dedup();
        segments.push(RawSegment { ends, contributors });
    }
    Ok(StageOutput {
        segments,
        diagnostics,
    })
}
