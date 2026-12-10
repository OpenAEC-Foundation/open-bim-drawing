use super::*;
type Triangle = [[f64; 3]; 3];
pub(super) struct TriangleGrid {
    triangles: Vec<Triangle>,
    offsets: Vec<usize>,
    ids: Vec<u32>,
    record: TriangleGridRecord,
    limits: VisibilityLimits,
}
fn resource(r: &ProjectionRequest<'_>) -> ProjectionFailure {
    failure(
        r,
        "projection.resource_limit",
        "Triangle visibility index exceeds resource budget",
    )
}
fn zeros(r: &ProjectionRequest<'_>, n: usize) -> Result<Vec<usize>, ProjectionFailure> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| resource(r))?;
    v.resize(n, 0);
    Ok(v)
}
impl TriangleGrid {
    pub(super) fn build(
        r: &ProjectionRequest<'_>,
        edges: &[RawSegment],
        limits: VisibilityLimits,
    ) -> Result<Self, ProjectionFailure> {
        let mut triangles = Vec::new();
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        let mut bound = |p: [f64; 3]| {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        };
        for edge in edges {
            for p in edge.ends {
                bound(p);
            }
        }
        for bi in 0..r.input.scene.batch_count() {
            let b = r.input.scene.batch(BatchHandle(bi)).unwrap();
            if !b.participation.occlude {
                continue;
            }
            let mesh = r.input.scene.mesh(b.mesh).unwrap();
            for ti in b.triangles.clone() {
                let t = cut::triangle(r, &b, &mesh, ti);
                let poly = visibility::polygon_clip(
                    visibility::polygon_clip(t.to_vec(), 0., true),
                    r.input.view.depth_metres,
                    false,
                );
                for k in 1..poly.len().saturating_sub(1) {
                    if triangles.len() >= limits.triangles {
                        return Err(resource(r));
                    }
                    triangles.try_reserve(1).map_err(|_| resource(r))?;
                    let t = [poly[0], poly[k], poly[k + 1]];
                    for p in t {
                        bound(p);
                    }
                    triangles.push(t);
                }
            }
        }
        let o = &r.input.options.visibility;
        let pixel = ((hi[0] - lo[0]).max(hi[1] - lo[1]) / o.long_side_pixels as f64)
            .max(o.min_pixel_metres);
        let dims = std::array::from_fn::<_, 2, _>(|k| ((hi[k] - lo[k]) / pixel).floor() + 2.);
        if !pixel.is_finite()
            || dims
                .iter()
                .any(|d| !d.is_finite() || *d >= usize::MAX as f64)
        {
            return Err(resource(r));
        }
        let dims = dims.map(|d| d as usize);
        dims[0]
            .checked_mul(dims[1])
            .filter(|n| *n <= limits.cells)
            .ok_or_else(|| resource(r))?;
        let td = dims.map(|d| d.div_ceil(16));
        let count = td[0].checked_mul(td[1]).ok_or_else(|| resource(r))?;
        let tile = pixel * 16.;
        let bias = o.absolute_bias_metres + o.pixel_bias * pixel;
        if !tile.is_finite() || !bias.is_finite() {
            return Err(resource(r));
        }
        let mut grid = Self {
            triangles,
            offsets: zeros(r, count.checked_add(1).ok_or_else(|| resource(r))?)?,
            ids: vec![],
            limits,
            record: TriangleGridRecord {
                origin_uv_metres: lo,
                tile_dimensions: td,
                tile_metres: tile,
                sample_pixel_metres: pixel,
                depth_bias_metres: bias,
                edge_samples_per_pixel: 1.5,
                transition_bisections: 8,
                clipped_triangles: 0,
                triangle_tile_references: 0,
                point_queries: 0,
                triangle_tests: 0,
            },
        };
        let mut references = 0usize;
        for i in 0..grid.triangles.len() {
            let (a, b) = grid.tile_bounds(grid.triangles[i]);
            for y in a[1]..=b[1] {
                for x in a[0]..=b[0] {
                    references = references
                        .checked_add(1)
                        .filter(|n| *n <= limits.references)
                        .ok_or_else(|| resource(r))?;
                    let cell = y * td[0] + x;
                    grid.offsets[cell + 1] = grid.offsets[cell + 1]
                        .checked_add(1)
                        .ok_or_else(|| resource(r))?;
                }
            }
        }
        for i in 1..grid.offsets.len() {
            grid.offsets[i] = grid.offsets[i]
                .checked_add(grid.offsets[i - 1])
                .filter(|n| *n <= limits.references)
                .ok_or_else(|| resource(r))?;
        }
        let total = *grid.offsets.last().unwrap();
        grid.ids.try_reserve_exact(total).map_err(|_| resource(r))?;
        grid.ids.resize(total, 0);
        let mut cursor = zeros(r, count)?;
        cursor.copy_from_slice(&grid.offsets[..count]);
        for i in 0..grid.triangles.len() {
            let id = u32::try_from(i).map_err(|_| resource(r))?;
            let (a, b) = grid.tile_bounds(grid.triangles[i]);
            for y in a[1]..=b[1] {
                for x in a[0]..=b[0] {
                    let cell = y * td[0] + x;
                    grid.ids[cursor[cell]] = id;
                    cursor[cell] += 1;
                }
            }
        }
        grid.record.clipped_triangles = grid.triangles.len();
        grid.record.triangle_tile_references = total;
        Ok(grid)
    }
    fn tile(&self, p: [f64; 2]) -> [usize; 2] {
        std::array::from_fn(|k| {
            (((p[k] - self.record.origin_uv_metres[k]) / self.record.tile_metres)
                .floor()
                .max(0.) as usize)
                .min(self.record.tile_dimensions[k] - 1)
        })
    }
    fn tile_bounds(&self, t: Triangle) -> ([usize; 2], [usize; 2]) {
        let lo = std::array::from_fn(|k| t.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min));
        let hi = std::array::from_fn(|k| t.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max));
        (self.tile(lo), self.tile(hi))
    }
    pub(super) fn nearest_depth(
        &mut self,
        r: &ProjectionRequest<'_>,
        uv: [f64; 2],
    ) -> Result<Option<f64>, ProjectionFailure> {
        self.record.point_queries = self
            .record
            .point_queries
            .checked_add(1)
            .filter(|n| *n <= self.limits.queries)
            .ok_or_else(|| resource(r))?;
        let p = self.tile(uv);
        let cell = p[1] * self.record.tile_dimensions[0] + p[0];
        let mut nearest: Option<f64> = None;
        for i in self.offsets[cell]..self.offsets[cell + 1] {
            self.record.triangle_tests = self
                .record
                .triangle_tests
                .checked_add(1)
                .filter(|n| *n <= self.limits.tests)
                .ok_or_else(|| resource(r))?;
            if let Some(depth) =
                depth_at(self.triangles[self.ids[i] as usize], uv).map_err(|_| {
                    failure(
                        r,
                        "visibility.numerical_failure",
                        "Uncertain projected triangle depth",
                    )
                })?
            {
                nearest = Some(nearest.map_or(depth, |d| d.min(depth)));
            }
        }
        Ok(nearest)
    }
    pub(super) fn record(&self) -> TriangleGridRecord {
        self.record.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn impossible_allocation_returns_resource_failure() {
        let s = crate::test_support::FixtureScene::empty();
        let err = zeros(&s.request("allocation"), usize::MAX).unwrap_err();
        assert_eq!(err.diagnostics[0].code, "projection.resource_limit");
    }
}
// Translated/scaled barycentric coordinates avoid products of absolute scene coordinates.
fn depth_at(t: Triangle, p: [f64; 2]) -> Result<Option<f64>, ()> {
    for k in 0..2 {
        let lo = t.iter().map(|v| v[k]).fold(f64::INFINITY, f64::min);
        let hi = t.iter().map(|v| v[k]).fold(f64::NEG_INFINITY, f64::max);
        if p[k] < lo || p[k] > hi {
            return Ok(None);
        }
    }
    let a = [t[1][0] - t[0][0], t[1][1] - t[0][1]];
    let b = [t[2][0] - t[0][0], t[2][1] - t[0][1]];
    let scale = a.into_iter().chain(b).map(f64::abs).fold(0., f64::max);
    if scale == 0. {
        return Ok(None);
    }
    if !scale.is_finite() {
        return Err(());
    }
    let a = a.map(|v| v / scale);
    let b = b.map(|v| v / scale);
    let q = [(p[0] - t[0][0]) / scale, (p[1] - t[0][1]) / scale];
    let cross = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
    let det = cross(a, b);
    if det == 0. {
        return Ok(None);
    }
    let error = 32. * f64::EPSILON;
    if !det.is_finite() || det.abs() <= error {
        return Err(());
    }
    let u = cross(q, b) / det;
    let v = cross(a, q) / det;
    let tolerance = error / det.abs();
    if u < -tolerance || v < -tolerance || u + v > 1. + tolerance {
        return Ok(None);
    }
    let depth = t[0][2] + u * (t[1][2] - t[0][2]) + v * (t[2][2] - t[0][2]);
    if depth.is_finite() {
        Ok(Some(depth))
    } else {
        Err(())
    }
}
