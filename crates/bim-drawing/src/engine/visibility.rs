// Suite/OCS depth-raster visibility, adapted to f64 and independent participation.
// Modified 2026-12-01 for request options, checked raster limits and result metadata.
// LGPL-3.0-or-later; see docs/provenance/first-floor-plan-slice.md.
use super::*;
pub(crate) struct VisibilityOutput {
    pub stage: StageOutput,
    pub evaluation: VisibilityEvaluation,
}
pub(super) fn polygon_clip(poly: Vec<[f64; 3]>, z: f64, above: bool) -> Vec<[f64; 3]> {
    let mut out = vec![];
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let inside = |p: [f64; 3]| if above { p[2] >= z } else { p[2] <= z };
        if inside(a) {
            out.push(a);
        }
        if inside(a) != inside(b) {
            let t = (z - a[2]) / (b[2] - a[2]);
            let mut p = edges::at([a, b], t);
            p[2] = z;
            out.push(p);
        }
    }
    out
}
pub(crate) fn visible(
    r: &ProjectionRequest<'_>,
    edges: Vec<RawSegment>,
) -> Result<VisibilityOutput, ProjectionFailure> {
    if edges.is_empty() {
        return Ok(VisibilityOutput {
            stage: StageOutput {
                segments: vec![],
                diagnostics: vec![],
            },
            evaluation: VisibilityEvaluation::NotNeeded,
        });
    }
    let mut faces = vec![];
    for i in 0..r.input.scene.batch_count() {
        let b = r.input.scene.batch(BatchHandle(i)).unwrap();
        if !b.participation.occlude {
            continue;
        }
        let mesh = r.input.scene.mesh(b.mesh).unwrap();
        for t in b.triangles.clone() {
            let c = cut::triangle(r, &b, &mesh, t);
            let lo = c.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
            let hi = c.iter().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
            if hi >= 0. && lo <= r.input.view.depth_metres {
                faces.push(c);
            }
        }
    }
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for c in faces
        .iter()
        .flatten()
        .chain(edges.iter().flat_map(|e| &e.ends))
    {
        for k in 0..2 {
            lo[k] = lo[k].min(c[k]);
            hi[k] = hi[k].max(c[k]);
        }
    }
    let o = &r.input.options.visibility;
    let pixel =
        ((hi[0] - lo[0]).max(hi[1] - lo[1]) / o.long_side_pixels as f64).max(o.min_pixel_metres);
    let dimensions = std::array::from_fn::<_, 2, _>(|k| ((hi[k] - lo[k]) / pixel).floor() + 2.);
    if !pixel.is_finite()
        || dimensions
            .iter()
            .any(|d| !d.is_finite() || *d > usize::MAX as f64)
    {
        return Err(failure(
            r,
            "projection.resource_limit",
            "Depth raster dimensions overflow",
        ));
    }
    let (w, h) = (dimensions[0] as usize, dimensions[1] as usize);
    let count = w
        .checked_mul(h)
        .filter(|n| *n <= 16_777_216)
        .ok_or_else(|| {
            failure(
                r,
                "projection.resource_limit",
                "Depth raster exceeds 16M cells",
            )
        })?;
    let mut depth = Vec::new();
    depth.try_reserve_exact(count).map_err(|_| {
        failure(
            r,
            "projection.resource_limit",
            "Depth raster allocation failed",
        )
    })?;
    depth.resize(count, f64::INFINITY);
    for face in faces {
        let polygon = polygon_clip(
            polygon_clip(face.to_vec(), 0., true),
            r.input.view.depth_metres,
            false,
        );
        for k in 1..polygon.len().saturating_sub(1) {
            draw_depth(
                &mut depth,
                (w, h),
                lo,
                pixel,
                [polygon[0], polygon[k], polygon[k + 1]],
            );
        }
    }
    let slack = o.absolute_bias_metres + o.pixel_bias * pixel;
    if !slack.is_finite() {
        return Err(failure(
            r,
            "projection.resource_limit",
            "Depth bias overflow",
        ));
    }
    let depth_at = |p: [f64; 3]| {
        let x = (((p[0] - lo[0]) / pixel).max(0.) as usize).min(w - 1);
        let y = (((p[1] - lo[1]) / pixel).max(0.) as usize).min(h - 1);
        depth[y * w + x]
    };
    let mut segments = vec![];
    for edge in edges {
        let [a, b] = edge.ends;
        let n = (length([a, b]) / pixel * 1.5).ceil().max(1.);
        if !n.is_finite() || n > 16_777_216. {
            return Err(failure(
                r,
                "projection.resource_limit",
                "Edge sampling exceeds 16M steps",
            ));
        }
        let steps = n as usize;
        let mut run: Option<([f64; 3], bool)> = None;
        let mut last = a;
        let mut emit = |s, e| {
            if length([s, e]) > r.input.options.tolerances.min_segment_metres {
                segments.push(RawSegment {
                    ends: [s, e],
                    contributors: edge.contributors.clone(),
                });
            }
        };
        for k in 0..=steps {
            let p = edges::at([a, b], k as f64 / steps as f64);
            let seen = p[2] <= depth_at(p) + slack;
            match run {
                None => run = Some((p, seen)),
                Some((s, was)) if was != seen => {
                    if was {
                        emit(s, last);
                    }
                    run = Some((last, seen));
                }
                _ => {}
            }
            last = p;
        }
        if let Some((s, true)) = run {
            emit(s, b);
        }
    }
    Ok(VisibilityOutput {
        stage: StageOutput {
            segments,
            diagnostics: vec![],
        },
        evaluation: VisibilityEvaluation::DepthRaster(DepthRasterRecord {
            origin_uv_metres: lo,
            width: w,
            height: h,
            pixel_metres: pixel,
            depth_bias_metres: slack,
            edge_samples_per_pixel: 1.5,
        }),
    })
}
fn draw_depth(
    depth: &mut [f64],
    (w, h): (usize, usize),
    lo: [f64; 2],
    pixel: f64,
    t: [[f64; 3]; 3],
) {
    let px = t.map(|c| [(c[0] - lo[0]) / pixel, (c[1] - lo[1]) / pixel, c[2]]);
    let area = (px[1][0] - px[0][0]) * (px[2][1] - px[0][1])
        - (px[2][0] - px[0][0]) * (px[1][1] - px[0][1]);
    if area.abs() < 1e-9 {
        return;
    }
    let x0 = px
        .iter()
        .map(|c| c[0])
        .fold(f64::INFINITY, f64::min)
        .floor()
        .max(0.0) as usize;
    let x1 = (px
        .iter()
        .map(|c| c[0])
        .fold(f64::NEG_INFINITY, f64::max)
        .ceil() as usize)
        .min(w - 1);
    let y0 = px
        .iter()
        .map(|c| c[1])
        .fold(f64::INFINITY, f64::min)
        .floor()
        .max(0.0) as usize;
    let y1 = (px
        .iter()
        .map(|c| c[1])
        .fold(f64::NEG_INFINITY, f64::max)
        .ceil() as usize)
        .min(h - 1);
    let edge = |a: [f64; 3], b: [f64; 3], x: f64, y: f64| {
        (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
    };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
            let (w0, w1, w2) = (
                edge(px[1], px[2], cx, cy) / area,
                edge(px[2], px[0], cx, cy) / area,
                edge(px[0], px[1], cx, cy) / area,
            );
            if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                continue;
            }
            let z = w0 * px[0][2] + w1 * px[1][2] + w2 * px[2][2];
            let cell = &mut depth[y * w + x];
            if z < *cell {
                *cell = z;
            }
        }
    }
}
