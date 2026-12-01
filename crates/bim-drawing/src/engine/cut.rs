// Adapted from Suite drawing.rs and Bjorn Fidder's OCS section.rs adaptation.
// LGPL-3.0-or-later; see docs/provenance/first-floor-plan-slice.md.
use super::*;
pub(crate) fn triangle(r: &ProjectionRequest<'_>, b: &BatchRef<'_>, t: usize) -> [[f64; 3]; 3] {
    let m = r.input.scene.mesh(b.mesh).unwrap();
    std::array::from_fn(|k| {
        let p = crate::validate::placed(&m, &b.placement, m.indices[3 * t + k] as usize);
        let o = r.input.view.frame.origin_metres;
        [p[0] - o[0], p[1] - o[1], o[2] - p[2]]
    })
}
pub(crate) fn cut(
    r: &ProjectionRequest<'_>,
    tables: &mut source::SourceTables,
) -> Result<StageOutput, ProjectionFailure> {
    let mut segments = vec![];
    for i in 0..r.input.scene.batch_count() {
        let b = r.input.scene.batch(BatchHandle(i)).unwrap();
        if !b.participation.cut {
            continue;
        }
        for t in b.triangles.clone() {
            let c = triangle(r, &b, t);
            let above = c.map(|p| p[2] <= 0.);
            let mut points = vec![];
            for k in 0..3 {
                if above[k] != above[(k + 1) % 3] {
                    let (a, b) = (c[k], c[(k + 1) % 3]);
                    let (a, b) = if a[2] >= b[2] { (a, b) } else { (b, a) };
                    let t = a[2] / (a[2] - b[2]);
                    points.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), 0.]);
                }
            }
            if points.len() == 2
                && length([points[0], points[1]]) > r.input.options.tolerances.min_segment_metres
            {
                segments.push(RawSegment {
                    ends: [points[0], points[1]],
                    contributors: vec![tables.attribution(&b, DerivationKind::CutIntersection)],
                });
            }
        }
    }
    Ok(StageOutput {
        segments,
        diagnostics: vec![],
    })
}
