use super::*;
type Triangle = [[f64; 3]; 3];

const DENSE_TILE_THRESHOLD: usize = 64;
const LEAF_TRIANGLES: usize = 8;

#[derive(Clone, Copy)]
struct Bounds {
    min: [f64; 2],
    max: [f64; 2],
    near_depth: f64,
}
impl Bounds {
    fn of(t: Triangle) -> Self {
        Self {
            min: std::array::from_fn(|k| t.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min)),
            max: std::array::from_fn(|k| t.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max)),
            near_depth: near_depth(t),
        }
    }

    fn union(self, other: Self) -> Self {
        Self {
            min: std::array::from_fn(|k| self.min[k].min(other.min[k])),
            max: std::array::from_fn(|k| self.max[k].max(other.max[k])),
            near_depth: self.near_depth.min(other.near_depth),
        }
    }

    fn contains(self, point: [f64; 2]) -> bool {
        (0..2).all(|k| self.min[k] <= point[k] && point[k] <= self.max[k])
    }

    fn center(self, axis: usize) -> f64 {
        0.5 * self.min[axis] + 0.5 * self.max[axis]
    }
}

enum TileNodeKind {
    Branch([usize; 2]),
    Leaf(std::ops::Range<usize>),
}

struct TileNode {
    bounds: Bounds,
    kind: TileNodeKind,
}

// Partition the existing tile IDs in place. Median splits keep depth logarithmic
// even for overlapping or coincident triangles and do not duplicate references.
fn node_count(n: usize) -> usize {
    // At the last full level each partition holds between 4 and 8 items,
    // or is split into two leaves. Median halves differ by at most one.
    if n <= LEAF_TRIANGLES {
        return 1;
    }
    let parents = n.div_ceil(LEAF_TRIANGLES).next_power_of_two() / 2;
    let splits = (n - parents * LEAF_TRIANGLES).min(parents);
    2 * (parents + splits) - 1
}

fn build_tile_tree(
    ids: &mut [u32],
    start: usize,
    bounds: &[Bounds],
    nodes: &mut [TileNode],
    offset: usize,
) -> usize {
    let enclosing = ids
        .iter()
        .map(|&id| bounds[id as usize])
        .reduce(Bounds::union)
        .unwrap();
    let (parent, children) = nodes.split_last_mut().unwrap();
    let kind = if ids.len() <= LEAF_TRIANGLES {
        TileNodeKind::Leaf(start..start + ids.len())
    } else {
        let extent = std::array::from_fn::<_, 2, _>(|k| enclosing.max[k] - enclosing.min[k]);
        let axis = usize::from(extent[1] > extent[0]);
        let mid = ids.len() / 2;
        ids.select_nth_unstable_by(mid, |a, b| {
            bounds[*a as usize]
                .center(axis)
                .total_cmp(&bounds[*b as usize].center(axis))
        });
        let (left, right) = ids.split_at_mut(mid);
        let count = node_count(mid);
        let (a, b) = children.split_at_mut(count);
        TileNodeKind::Branch([
            build_tile_tree(left, start, bounds, a, offset),
            build_tile_tree(right, start + mid, bounds, b, offset + count),
        ])
    };
    *parent = TileNode {
        bounds: enclosing,
        kind,
    };
    offset + nodes.len() - 1
}
pub(super) struct TriangleGrid {
    triangles: Vec<Triangle>,
    offsets: Vec<usize>,
    ids: Vec<u32>,
    record: TriangleGridRecord,
    limits: VisibilityLimits,
    tile_roots: Vec<Option<usize>>,
    nodes: Vec<TileNode>,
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
        let mut clipped = 0usize;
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
                let min = t.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
                let max = t.iter().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
                if max < 0. || min > r.input.view.depth_metres {
                    continue;
                }
                let (poly, used) = clip_triangle(t, r.input.view.depth_metres).map_err(|_| {
                    failure(
                        r,
                        "visibility.numerical_failure",
                        "Uncertain clipped triangle",
                    )
                })?;
                for k in 1..used.saturating_sub(1) {
                    let t = [poly[0], poly[k], poly[k + 1]];
                    for p in t {
                        bound(p);
                    }
                    // Keep the original bounds, sampling pitch and clipped count.
                    // Exclude only the exact zero-area case already rejected by depth_at.
                    clipped = clipped.checked_add(1).ok_or_else(|| resource(r))?;
                    let uv = t.map(|p| [p[0], p[1]]);
                    if matches!(orientation(uv[0], uv[1], uv[2]), Ok(0.0)) {
                        continue;
                    }
                    if triangles.len() >= limits.triangles {
                        return Err(failure(
                            r,
                            "projection.resource_limit",
                            &format!(
                                "Visibility index triangle limit exceeded (maximum {})",
                                limits.triangles
                            ),
                        ));
                    }
                    triangles.try_reserve(1).map_err(|_| resource(r))?;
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
        let mut bounds = Vec::new();
        bounds
            .try_reserve_exact(triangles.len())
            .map_err(|_| resource(r))?;
        bounds.extend(triangles.iter().copied().map(Bounds::of));
        let mut tile_roots = Vec::new();
        tile_roots
            .try_reserve_exact(count)
            .map_err(|_| resource(r))?;
        tile_roots.resize(count, None);
        let mut grid = Self {
            triangles,
            tile_roots,
            nodes: Vec::new(),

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
        for &bounds in &bounds {
            let (a, b) = grid.tile_bounds(bounds);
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
        for (i, &bounds) in bounds.iter().enumerate() {
            let id = u32::try_from(i).map_err(|_| resource(r))?;
            let (a, b) = grid.tile_bounds(bounds);
            for y in a[1]..=b[1] {
                for x in a[0]..=b[0] {
                    let cell = y * td[0] + x;
                    grid.ids[cursor[cell]] = id;
                    cursor[cell] += 1;
                }
            }
        }

        // Exact storage lets dense tiles partition disjoint ID and node slices.
        let mut size = 0usize;
        for range in grid.offsets.windows(2) {
            let n = range[1] - range[0];
            if n > DENSE_TILE_THRESHOLD {
                size = size.checked_add(node_count(n)).ok_or_else(|| resource(r))?;
            }
        }
        grid.nodes
            .try_reserve_exact(size)
            .map_err(|_| resource(r))?;
        grid.nodes.resize_with(size, || TileNode {
            bounds: bounds[0],
            kind: TileNodeKind::Leaf(0..0),
        });
        let mut nodes = grid.nodes.as_mut_slice();
        let mut ids = grid.ids.as_mut_slice();
        let mut jobs = Vec::new();
        for (root, range) in grid.tile_roots.iter_mut().zip(grid.offsets.windows(2)) {
            let (tile, rest) = ids.split_at_mut(range[1] - range[0]);
            ids = rest;
            if tile.len() > DENSE_TILE_THRESHOLD {
                let base = size - nodes.len();
                let (slice, rest) = nodes.split_at_mut(node_count(tile.len()));
                nodes = rest;
                jobs.try_reserve(1).map_err(|_| resource(r))?;
                jobs.push((tile, range[0], slice, base, root));
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        use rayon::prelude::*;
        #[cfg(not(target_arch = "wasm32"))]
        let iter = jobs.into_par_iter();
        #[cfg(target_arch = "wasm32")]
        let iter = jobs.into_iter();
        iter.for_each(|(tile, start, slice, base, root)| {
            *root = Some(build_tile_tree(tile, start, &bounds, slice, base));
        });
        grid.record.clipped_triangles = clipped;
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
    fn tile_bounds(&self, bounds: Bounds) -> ([usize; 2], [usize; 2]) {
        (self.tile(bounds.min), self.tile(bounds.max))
    }

    pub(super) fn cursor(&self) -> Cursor<'_> {
        Cursor {
            index: self,
            record: self.record.clone(),
            limits: self.limits,
            work_checks: 0,
            last_occluder: None,
        }
    }
}

// Traversal state belongs to one ordered stream. All streams borrow the same index.
pub(super) struct Cursor<'a> {
    index: &'a TriangleGrid,
    pub(super) record: TriangleGridRecord,
    pub(super) limits: VisibilityLimits,
    pub(super) work_checks: usize,
    pub(super) last_occluder: Option<usize>,
}
impl Cursor<'_> {
    pub(super) fn is_hidden(
        &mut self,
        r: &ProjectionRequest<'_>,
        point: [f64; 3],
    ) -> Result<bool, ProjectionFailure> {
        self.record.point_queries = self
            .record
            .point_queries
            .checked_add(1)
            .filter(|n| *n <= self.limits.queries)
            .ok_or_else(|| {
                failure(
                    r,
                    "projection.resource_limit",
                    &format!(
                        "Visibility point query limit exceeded (maximum {})",
                        self.limits.queries
                    ),
                )
            })?;
        let p = self.index.tile([point[0], point[1]]);
        let cell = p[1] * self.record.tile_dimensions[0] + p[0];
        let mut uncertain = false;
        // A triangle can cover adjacent tiles. Test it once at this point,
        // keeping a numerical failure pending unless another face hides us.
        let range = self.index.offsets[cell]..self.index.offsets[cell + 1];
        if !range.is_empty() {
            if let Some(id) = self.last_occluder {
                if self.triangle_hides(r, point, id, &mut uncertain)? {
                    return Ok(true);
                }
            }
        }
        let hidden = if let Some(node) = self.index.tile_roots[cell] {
            self.node_hides(r, point, node, &mut uncertain)?
        } else {
            self.triangles_hide(r, point, range, &mut uncertain)?
        };
        if !hidden {
            self.last_occluder = None;
        }
        // One proven foreground surface is sufficient. If the only possible
        // occluder could not be evaluated, keep the fail-closed behavior.
        if !hidden && uncertain {
            return Err(failure(
                r,
                "visibility.numerical_failure",
                "Uncertain projected triangle depth",
            ));
        }
        Ok(hidden)
    }

    fn charge_check(&mut self, r: &ProjectionRequest<'_>) -> Result<(), ProjectionFailure> {
        self.work_checks = self
            .work_checks
            .checked_add(1)
            .filter(|n| *n <= self.limits.tests)
            .ok_or_else(|| {
                failure(
                    r,
                    "projection.resource_limit",
                    &format!("Visibility work limit exceeded during index traversal or triangle testing (maximum {})", self.limits.tests),
                )
            })?;
        Ok(())
    }

    fn node_hides(
        &mut self,
        r: &ProjectionRequest<'_>,
        point: [f64; 3],
        node: usize,
        uncertain: &mut bool,
    ) -> Result<bool, ProjectionFailure> {
        // Both index traversal and triangle tests consume the same work budget.
        self.charge_check(r)?;
        let node = &self.index.nodes[node];
        if point[2] <= node.bounds.near_depth + self.record.depth_bias_metres
            || !node.bounds.contains([point[0], point[1]])
        {
            return Ok(false);
        }
        match node.kind {
            TileNodeKind::Branch([left, right]) => {
                let (near, far) = if self.index.nodes[left].bounds.near_depth
                    <= self.index.nodes[right].bounds.near_depth
                {
                    (left, right)
                } else {
                    (right, left)
                };
                Ok(self.node_hides(r, point, near, uncertain)?
                    || self.node_hides(r, point, far, uncertain)?)
            }
            TileNodeKind::Leaf(ref range) => {
                self.triangles_hide(r, point, range.clone(), uncertain)
            }
        }
    }

    fn triangles_hide(
        &mut self,
        r: &ProjectionRequest<'_>,
        point: [f64; 3],
        ids: std::ops::Range<usize>,
        uncertain: &mut bool,
    ) -> Result<bool, ProjectionFailure> {
        for i in ids {
            let id = self.index.ids[i] as usize;
            // Do not charge a second time for the same failed candidate.
            if self.last_occluder != Some(id) && self.triangle_hides(r, point, id, uncertain)? {
                self.last_occluder = Some(id);
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn triangle_hides(
        &mut self,
        r: &ProjectionRequest<'_>,
        point: [f64; 3],
        id: usize,
        uncertain: &mut bool,
    ) -> Result<bool, ProjectionFailure> {
        self.charge_check(r)?;
        let triangle = self.index.triangles[id];
        let bias = self.record.depth_bias_metres;
        if point[2] <= near_depth(triangle) + bias {
            return Ok(false);
        }
        self.record.triangle_tests += 1;
        match depth_at(triangle, [point[0], point[1]]) {
            Ok(depth) => Ok(depth.is_some_and(|z| point[2] > z + bias)),
            Err(()) => {
                *uncertain = true;
                Ok(false)
            }
        }
    }

    #[cfg(test)]
    pub(super) fn record(&self) -> TriangleGridRecord {
        self.record.clone()
    }
}

fn near_depth(t: Triangle) -> f64 {
    t.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min)
}

// Certified orientation supplies containment and same-point barycentric depth.
fn depth_at(t: Triangle, p: [f64; 2]) -> Result<Option<f64>, ()> {
    for k in 0..2 {
        let lo = t.iter().map(|v| v[k]).fold(f64::INFINITY, f64::min);
        let hi = t.iter().map(|v| v[k]).fold(f64::NEG_INFINITY, f64::max);
        if p[k] < lo || p[k] > hi {
            return Ok(None);
        }
    }
    let uv = t.map(|p| [p[0], p[1]]);
    let area = orientation(uv[0], uv[1], uv[2])?;
    if area == 0. {
        return Ok(None);
    }
    let subareas = [
        orientation(uv[1], uv[2], p)?,
        orientation(uv[2], uv[0], p)?,
        orientation(uv[0], uv[1], p)?,
    ];
    if subareas
        .iter()
        .any(|v| *v != 0. && v.is_sign_positive() != area.is_sign_positive())
    {
        return Ok(None);
    }
    let scale = (0..2)
        .flat_map(|k| [(t[1][k] - t[0][k]).abs(), (t[2][k] - t[0][k]).abs()])
        .fold(0., f64::max);
    if !scale.is_finite() {
        return Err(());
    }
    // At a certified interior point the subareas have the same sign.
    // For narrow triangles compute their magnitudes from the expansions,
    // then sum them without cancellation to normalize the weights.
    let (subareas, denominator) = if (area / scale / scale).abs() <= 32. * f64::EPSILON {
        let precise = [
            orientation_with_precision(uv[1], uv[2], p, true)?,
            orientation_with_precision(uv[2], uv[0], p, true)?,
            orientation_with_precision(uv[0], uv[1], p, true)?,
        ];
        let total: f64 = precise.iter().sum();
        if total == 0. || !total.is_finite() {
            return Err(());
        }
        (precise, total)
    } else {
        (subareas, area)
    };
    let weights = subareas.map(|v| v / denominator);
    let depth = weights[0] * t[0][2] + weights[1] * t[1][2] + weights[2] * t[2][2];
    if depth.is_finite() {
        // The point is inside the triangle: affine depth cannot fall outside
        // the vertex range. Remove round-off before using it as an occluder.
        let far = t.iter().map(|v| v[2]).fold(f64::NEG_INFINITY, f64::max);
        Ok(Some(depth.clamp(near_depth(t), far)))
    } else {
        Err(())
    }
}
// Error-free sums and FMA product residuals distinguish certified zero from
// cancellation. Fast signs use a conservative roundoff bound; uncertain cases
// accumulate the original coordinate differences as a fixed-size expansion.
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let x = a + b;
    let bv = x - a;
    (x, (a - (x - bv)) + (b - bv))
}
fn orientation(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Result<f64, ()> {
    orientation_with_precision(a, b, c, false)
}

fn orientation_with_precision(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
    use_expansion: bool,
) -> Result<f64, ()> {
    let u = [two_sum(b[0], -a[0]), two_sum(b[1], -a[1])];
    let v = [two_sum(c[0], -a[0]), two_sum(c[1], -a[1])];
    if u.iter()
        .chain(&v)
        .any(|p| !p.0.is_finite() || !p.1.is_finite())
    {
        return Err(());
    }
    let left = u[0].0 * v[1].0;
    let right = u[1].0 * v[0].0;
    let det = left - right;
    if !left.is_finite() || !right.is_finite() {
        return Err(());
    }
    if !use_expansion && det.abs() > 32. * f64::EPSILON * (left.abs() + right.abs()) {
        return Ok(det);
    }
    let mut expansion = [0.; 32];
    let mut len = 0;
    for (x, y, sign) in [(u[0], v[1], 1.), (u[1], v[0], -1.)] {
        for av in [x.0, x.1] {
            for bv in [y.0, y.1] {
                if av == 0. || bv == 0. {
                    continue;
                }
                let product = av * bv;
                if !product.is_finite() || product.abs() < f64::MIN_POSITIVE / f64::EPSILON {
                    return Err(());
                }
                for term in [sign * av.mul_add(bv, -product), sign * product] {
                    let mut next = [0.; 32];
                    let mut n = 0;
                    let mut q = term;
                    for value in &expansion[..len] {
                        let (sum, error) = two_sum(q, *value);
                        if error != 0. {
                            if n == 32 {
                                return Err(());
                            }
                            next[n] = error;
                            n += 1;
                        }
                        q = sum;
                    }
                    if q != 0. {
                        if n == 32 {
                            return Err(());
                        }
                        next[n] = q;
                        n += 1;
                    }
                    expansion = next;
                    len = n;
                }
            }
        }
    }
    let value = expansion[..len].iter().sum::<f64>();
    if value.is_finite() {
        Ok(value)
    } else {
        Err(())
    }
}

// A triangle clipped by two parallel planes needs at most five vertices.
// Fixed scratch capacity avoids per-face heap allocation, including rejected faces.
fn clip_triangle(t: Triangle, depth: f64) -> Result<([[f64; 3]; 8], usize), ()> {
    // Depth clipping can round an exactly edge-on face into a spurious sliver.
    // Certify zero projected area before creating any new vertices.
    if t.iter().any(|p| p[2] < 0. || p[2] > depth) {
        let [a, b, c] = t.map(|p| [p[0], p[1]]);
        if matches!(orientation(a, b, c), Ok(0.)) {
            return Ok(([[0.; 3]; 8], 0));
        }
    }
    let mut points = [[0.; 3]; 8];
    points[..3].copy_from_slice(&t);
    let mut len = 3;
    for (z, above) in [(0., true), (depth, false)] {
        let mut next = [[0.; 3]; 8];
        let mut used = 0;
        let mut push = |p: [f64; 3]| -> Result<(), ()> {
            if used >= next.len() || !p.iter().all(|v| v.is_finite()) {
                return Err(());
            }
            next[used] = p;
            used += 1;
            Ok(())
        };
        for i in 0..len {
            let (a, b) = (points[i], points[(i + 1) % len]);
            let inside = |p: [f64; 3]| if above { p[2] >= z } else { p[2] <= z };
            if inside(a) {
                push(a)?;
            }
            if inside(a) != inside(b) {
                let mut p = edges::at([a, b], (z - a[2]) / (b[2] - a[2]));
                p[2] = z;
                push(p)?;
            }
        }
        points = next;
        len = used;
    }
    Ok((points, len))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn review_exact_collinear_wall_does_not_fail_visibility() {
        assert_eq!(
            depth_at([[0., 0., 1.], [5., 15., 1.], [3., 9., 2.]], [1., 1.]).unwrap(),
            None
        );
    }
    #[test]
    fn clipping_rotated_edge_on_faces_does_not_create_occlusion() {
        let triangle = [[0., 0., -0.85], [0.014, -0.026, 1.2], [0., 0., -0.879]];
        let uv = [0.014, -0.026];
        let depth = 1.5;
        let reflected = triangle.map(|[x, y, z]| [x, y, depth - z]);
        for original in [triangle, reflected] {
            assert_eq!(depth_at(original, uv), Ok(None));
            let (clipped, used) = clip_triangle(original, depth).unwrap();
            for k in 1..used.saturating_sub(1) {
                let piece = [clipped[0], clipped[k], clipped[k + 1]];
                assert_eq!(
                    depth_at(piece, uv),
                    Ok(None),
                    "clipping created a false occluder from an edge-on face"
                );
            }
        }
    }

    #[test]
    fn review_rounded_zero_retains_certified_nonzero_coverage() {
        let e = 2f64.powi(-52);
        let result = depth_at(
            [[0., 0., 1.], [1., 1. - e, 1.], [1. - e, 1. - 2. * e, 1.]],
            [0., 0.],
        );
        assert_eq!(result, Ok(Some(1.)));
    }
    #[test]
    fn review_skinny_triangle_cannot_extrapolate_outside_coverage() {
        let result = depth_at(
            [[0., 0., 1.], [1., 1., 1.], [1., 1. + 1e-14, 4.]],
            [0.5, 0.5 - 1e-15],
        );
        assert!(
            matches!(result, Ok(None) | Err(())),
            "outside point acquired extrapolated depth: {result:?}"
        );
    }
    #[test]
    fn ifc_revision_regression_skinny_slope_keeps_same_point_depth() {
        let thin = 2f64.powi(-50);
        let t = [[0., 0., 0.25], [1., 0., 1.25], [0.5, thin, 0.75]];
        for triangle in [t, [t[2], t[1], t[0]]] {
            assert_eq!(depth_at(triangle, [0.5, thin * 0.5]), Ok(Some(0.75)));
            assert_eq!(depth_at(triangle, [0.125, thin * 0.5]), Ok(None));
        }
    }

    #[test]
    fn an_unrepresentable_determinant_still_fails_closed() {
        let small = 2f64.powi(-600);
        assert_eq!(
            depth_at([[0., 0., 1.], [small, 0., 1.], [0., small, 1.]], [0., 0.]),
            Err(())
        );
    }

    #[test]
    fn exact_storage_matches_median_partitions() {
        let mut counts = vec![1usize; 65537];
        for n in 1..counts.len() {
            if n > LEAF_TRIANGLES {
                counts[n] = 1 + counts[n / 2] + counts[n - n / 2];
            }
            assert_eq!(node_count(n), counts[n], "n={n}");
        }
    }

    #[test]
    fn impossible_allocation_returns_resource_failure() {
        let s = crate::test_support::FixtureScene::empty();
        let err = zeros(&s.request("allocation"), usize::MAX).unwrap_err();
        assert_eq!(err.diagnostics[0].code, "projection.resource_limit");
    }
}
