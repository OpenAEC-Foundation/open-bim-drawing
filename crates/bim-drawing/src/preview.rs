//! Transient, approximate downward preview for a prepared scene. No source
//! attribution, comparison, CAD or persistence. Only full projections may be
//! used for those operations. Local coordinates in metres, Z up.
//! Edge and cut rules adapted from engine/{cut,edges}.rs (LGPL-3.0-or-later).
//! See docs/provenance/first-floor-plan-slice.md for original credits.
#[cfg(not(target_arch = "wasm32"))]
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
type P = [f64; 3];
type T = [P; 3];
type Q = [f64; 2];
/// Sketch only. A preview stroke is deliberately not a drawing segment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub cut: bool,
    pub ends: [Q; 2],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    InvalidInput,
    Limit,
}
use Unavailable::*;

fn xy(a: P) -> Q {
    [a[0], a[1]]
}
fn length(a: Q, b: Q) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}
fn at(a: P, b: P, t: f64) -> P {
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}
fn minus(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[derive(Clone, Copy)]
struct Edge {
    a: P,
    b: P,
}
struct Acc {
    a: P,
    b: P,
    n: P,
    count: u32,
    sharp: bool,
    sil: bool,
}
struct Part {
    lo: f64,
    hi: f64,
    tris: Vec<T>,
    edges: Vec<Edge>,
}
fn build(v: &[f32], idx: &[u32], anchor: P, frame: Option<&crate::input::ViewFrame>) -> Part {
    let mut lo = f64::INFINITY;
    let mut hi = -lo;
    let mut pts = Vec::new();
    let mut welded = HashMap::with_capacity(v.len() / 3);
    for p in v.as_chunks::<3>().0 {
        let a = [p[0] as f64, p[1] as f64, p[2] as f64];
        let a = if let Some(frame) = frame {
            let [u, v, d] = frame.coordinates(a);
            [u, v, -d]
        } else {
            a
        };
        lo = lo.min(a[2]);
        hi = hi.max(a[2]);
        let key: [i64; 3] =
            std::array::from_fn(|i| ((a[i] + anchor[i]) * 1e4 + 0.5).floor() as i64);
        let id = welded.len() as u32;
        pts.push((a, *welded.entry(key).or_insert(id)));
    }
    let mut tris = Vec::with_capacity(idx.len() / 3);
    let mut map = HashMap::<(u32, u32), Acc>::with_capacity(idx.len() / 2);
    let cos = 20f64.to_radians().cos();
    for ids in idx.as_chunks::<3>().0 {
        let t: [_; 3] = std::array::from_fn(|j| pts[ids[j] as usize]);
        let [a, b, c] = t.map(|x| x.0);
        tris.push([a, b, c]);
        let n = cross(minus(b, a), minus(c, a));
        let len = dot(n, n).sqrt();
        if len <= 1e-12 {
            continue;
        }
        let n = n.map(|x| x / len);
        for j in 0..3 {
            let (p, u) = t[j];
            let (q, w) = t[(j + 1) % 3];
            if u == w || length(xy(p), xy(q)) <= 1e-4 {
                continue;
            }
            let f = |z: f64| {
                if z > 1e-10 {
                    1
                } else if z < -1e-10 {
                    -1
                } else {
                    0
                }
            };
            map.entry((u.min(w), u.max(w)))
                .and_modify(|e| {
                    e.count += 1;
                    e.sharp |= dot(e.n, n) < cos;
                    e.sil |= f(n[2]) != f(e.n[2])
                })
                .or_insert(Acc {
                    a: p,
                    b: q,
                    n,
                    count: 1,
                    sharp: false,
                    sil: false,
                });
        }
    }
    let mut edges: Vec<_> = map
        .into_values()
        .filter_map(|e| {
            let sil = e.count == 2 && !e.sharp && e.sil;
            (e.count == 1 || e.sharp || sil).then_some(Edge { a: e.a, b: e.b })
        })
        .collect();
    edges.sort_unstable_by_key(|e| ((e.a[0] * 4.).floor() as i32, (e.a[1] * 4.).floor() as i32));
    Part {
        lo,
        hi,
        tris,
        edges,
    }
}
#[derive(Clone, Copy)]
struct Face {
    part: u32,
    triangle: u32,
    lo: P,
    hi: P,
    inv: f64,
}
impl Face {
    #[inline(always)]
    fn hides(&self, parts: &[Part], p: P, cut: f64) -> bool {
        if self.hi[2] <= p[2] + 0.001
            || self.lo[2] > cut
            || p[0] < self.lo[0]
            || p[0] > self.hi[0]
            || p[1] < self.lo[1]
            || p[1] > self.hi[1]
        {
            return false;
        }
        let [a, b, c] = parts[self.part as usize].tris[self.triangle as usize];
        let r = minus(p, a);
        let s = minus(b, a);
        let t = minus(c, a);
        let u = (r[0] * t[1] - r[1] * t[0]) * self.inv;
        let v = (s[0] * r[1] - s[1] * r[0]) * self.inv;
        if u < -1e-10 || v < -1e-10 || u + v > 1.0000000001 {
            return false;
        }
        let z = a[2] + u * s[2] + v * t[2];
        z > p[2] + 0.001 && z <= cut + 1e-10
    }
}
/// An owned spatial index shared by all cuts in one interactive session.
pub struct PlanIndex {
    origin_z: f64,
    bounds: [P; 2],
    parts: Vec<Part>,
    faces: Vec<Face>,
    cells: Vec<Vec<u32>>,
    origin: Q,
    step: f64,
    size: usize,
    span: f64,
}
impl PlanIndex {
    fn cell(&self, p: P) -> [usize; 2] {
        std::array::from_fn(|i| (((p[i] - self.origin[i]) / self.step) as usize).min(self.size - 1))
    }
    /// Meshes use flat XYZ coordinates and triangle indices. The frame
    /// translation is applied to weld keys and to the world-space cut only.
    pub fn new<'a>(
        meshes: impl Iterator<Item = (&'a [f32], &'a [u32])>,
        anchor: P,
    ) -> Result<Self, Unavailable> {
        Self::oriented(meshes, anchor, None)
    }

    /// Build an approximate index in the paper basis. The cut coordinate
    /// increases towards the viewer. Changing the angle needs a fresh index.
    pub fn vertical<'a>(
        meshes: impl Iterator<Item = (&'a [f32], &'a [u32])>,
        frame: &crate::input::ViewFrame,
    ) -> Result<Self, Unavailable> {
        if !frame.is_vertical() || !frame.origin_metres.iter().all(|v| v.is_finite()) {
            return Err(InvalidInput);
        }
        Self::oriented(meshes, [0.; 3], Some(frame))
    }

    fn oriented<'a>(
        meshes: impl Iterator<Item = (&'a [f32], &'a [u32])>,
        anchor: P,
        frame: Option<&crate::input::ViewFrame>,
    ) -> Result<Self, Unavailable> {
        if !anchor.iter().all(|v| v.is_finite()) {
            return Err(InvalidInput);
        }
        let mut input = Vec::new();
        let mut total = 0usize;
        for (v, i) in meshes {
            if !v.len().is_multiple_of(3) || !i.len().is_multiple_of(3) {
                return Err(InvalidInput);
            }
            if i.is_empty() {
                continue;
            }
            // Limit both persistent arrays and adjacency scratch (including
            // a single very large mesh). Oversize scenes can still use Current.
            total = total.saturating_add(v.len()).saturating_add(i.len());
            if total > 22_000_000 || i.len() > 2_400_000 || input.len() >= 120_000 {
                return Err(Limit);
            }
            if v.iter().any(|a| !a.is_finite()) || i.iter().any(|&a| a as usize >= v.len() / 3) {
                return Err(InvalidInput);
            }
            input.push((v, i));
        }
        if input.is_empty() {
            return Err(InvalidInput);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let meshes = input.into_par_iter();
        #[cfg(target_arch = "wasm32")]
        let meshes = input.into_iter();
        let parts: Vec<_> = meshes.map(|(v, i)| build(v, i, anchor, frame)).collect();
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for a in parts.iter().flat_map(|p| p.tris.iter().flatten()) {
            for i in 0..3 {
                lo[i] = lo[i].min(a[i]);
                hi[i] = hi[i].max(a[i]);
            }
        }
        let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(0.001);
        let size = if total < 100_000 { 64 } else { 640 };
        let mut g = Self {
            origin_z: anchor[2],
            bounds: [lo, hi],
            parts: vec![],
            faces: Vec::new(),
            cells: vec![vec![]; size * size],
            origin: xy(lo),
            step: span / size as f64,
            size,
            span,
        };
        let mut refs = 0;
        for (part, mesh) in parts.iter().enumerate() {
            for (triangle, t) in mesh.tris.iter().enumerate() {
                let [a, b, c] = *t;
                let area = cross(minus(b, a), minus(c, a))[2];
                if area.abs() < 1e-14 {
                    continue;
                }
                let l = std::array::from_fn(|i| a[i].min(b[i]).min(c[i]));
                let h = std::array::from_fn(|i| a[i].max(b[i]).max(c[i]));
                let id = g.faces.len() as u32;
                g.faces.push(Face {
                    part: part as u32,
                    triangle: triangle as u32,
                    lo: l,
                    hi: h,
                    inv: 1. / area,
                });
                let [x, y] = g.cell(l);
                let [u, v] = g.cell(h);
                refs += (v - y + 1) * (u - x + 1);
                if refs > 32_000_000 {
                    return Err(Limit);
                }
                for j in y..=v {
                    for i in x..=u {
                        g.cells[j * size + i].push(id)
                    }
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let cells = g.cells.par_iter_mut();
        #[cfg(target_arch = "wasm32")]
        let cells = g.cells.iter_mut();
        cells.for_each(|cell| {
            cell.sort_unstable_by(|a, b| {
                g.faces[*b as usize].hi[2].total_cmp(&g.faces[*a as usize].hi[2])
            })
        });
        g.parts = parts;
        Ok(g)
    }
    #[inline]
    fn hidden(&self, p: P, cut: f64, prev: &mut usize, work: &mut usize) -> bool {
        if *prev != usize::MAX && self.faces[*prev].hides(&self.parts, p, cut) {
            return true;
        }
        let [x, y] = self.cell(p);
        for &i in &self.cells[y * self.size + x] {
            *work += 1;
            let f = &self.faces[i as usize];
            if f.hi[2] <= p[2] + 0.001 {
                break;
            }
            if f.hides(&self.parts, p, cut) {
                *prev = i as usize;
                return true;
            }
        }
        false
    }
    pub fn bounds(&self) -> [P; 2] {
        self.bounds
    }
    pub fn origin_z(&self) -> f64 {
        self.origin_z
    }

    /// Orthographic reference diagram along +Y. Includes hidden edges;
    /// intended only to position a horizontal cut, never a facade drawing.
    pub fn side_edges(&self) -> impl Iterator<Item = [Q; 2]> + '_ {
        self.parts.iter().flat_map(|p| p.tris.iter()).flat_map(|t| {
            let [a, b, c] = t.map(|p| [p[0], p[2]]);
            [[a, b], [b, c], [c, a]]
        })
    }

    /// Cut at absolute elevation. Keep silhouettes, omit projected edges
    /// shorter than 8 mm and sample visibility on an approximate 1024 grid.
    pub fn sketch(&self, elevation: f64, depth: f64) -> Result<Vec<Stroke>, Unavailable> {
        let cut = elevation - self.origin_z;
        let low = cut - depth;
        if !cut.is_finite() || !low.is_finite() || low >= cut {
            return Err(InvalidInput);
        }
        let pitch = self.span / 1024.;
        let small = 0.008_f64;
        let scans = AtomicUsize::new(0);
        let budget = AtomicUsize::new(0);
        #[cfg(not(target_arch = "wasm32"))]
        let parts = self.parts.par_iter();
        #[cfg(target_arch = "wasm32")]
        let parts = self.parts.iter();
        let chunks: Result<Vec<_>, Unavailable> = parts
            .filter(|p| p.hi >= low && p.lo <= cut)
            .map(|p| {
                let mut out = vec![];
                if p.lo <= cut && p.hi >= cut {
                    for tri in &p.tris {
                        let mut point = None;
                        for i in 0..3 {
                            let a = tri[i];
                            let b = tri[(i + 1) % 3];
                            if (a[2] >= cut) != (b[2] >= cut) {
                                let q = xy(at(a, b, (cut - a[2]) / (b[2] - a[2])));
                                if let Some(first) = point {
                                    if length(first, q) > 1e-4 {
                                        out.push(Stroke {
                                            cut: true,
                                            ends: [first, q],
                                        })
                                    }
                                    break;
                                }
                                point = Some(q)
                            }
                        }
                    }
                }
                let projected = |edges: &[Edge]| -> Result<Vec<Stroke>, Unavailable> {
                    let mut prev = usize::MAX;
                    let mut out = vec![];
                    let mut work = 0;
                    let mut probes = 0;
                    for &Edge { a, b } in edges {
                        if a[2].max(b[2]) < low || a[2].min(b[2]) > cut {
                            continue;
                        }
                        let dz = b[2] - a[2];
                        let (a, b) = if dz == 0. {
                            (a, b)
                        } else {
                            let s = (low - a[2]) / dz;
                            let e = (cut - a[2]) / dz;
                            (at(a, b, s.min(e).max(0.)), at(a, b, s.max(e).min(1.)))
                        };
                        let len = length(xy(a), xy(b));
                        if len <= small {
                            continue;
                        }
                        let n = (len * 1.5 / pitch).ceil() as usize;
                        work += n + 1;
                        if probes > 4096 {
                            if scans.fetch_add(probes, Ordering::Relaxed) > 90_000_000 {
                                return Err(Limit);
                            }
                            probes = 0;
                        }
                        if work > 2048 {
                            if budget.fetch_add(work, Ordering::Relaxed) > 12_000_000 {
                                return Err(Limit);
                            }
                            work = 0;
                        }
                        let mut seen = |t, probes: &mut usize| {
                            !self.hidden(at(a, b, t), cut, &mut prev, probes)
                        };
                        let mut before = seen(0., &mut probes);
                        let mut start = 0.;
                        for k in 1..=n {
                            let end = k as f64 / n as f64;
                            let now = seen(end, &mut probes);
                            if probes > 1_000_000 {
                                return Err(Limit);
                            }
                            if now != before {
                                let mut l = (k - 1) as f64 / n as f64;
                                let mut h = end;
                                for _ in 0..8 {
                                    if (h - l) * len <= small.max(pitch / 256.) {
                                        break;
                                    }
                                    let mid = (l + h) * 0.5;
                                    if seen(mid, &mut probes) == before {
                                        l = mid
                                    } else {
                                        h = mid
                                    }
                                }
                                let split = if before { l } else { h };
                                if before {
                                    if (split - start) * len > 1e-4 {
                                        out.push(Stroke {
                                            cut: false,
                                            ends: [xy(at(a, b, start)), xy(at(a, b, split))],
                                        })
                                    }
                                } else {
                                    start = split
                                }
                                before = now
                            }
                        }
                        if before && (1. - start) * len > 1e-4 {
                            out.push(Stroke {
                                cut: false,
                                ends: [xy(at(a, b, start)), xy(b)],
                            })
                        }
                    }
                    if budget.fetch_add(work, Ordering::Relaxed) > 12_000_000 {
                        return Err(Limit);
                    }
                    Ok(out)
                };
                if p.edges.len() > 2048 {
                    #[cfg(not(target_arch = "wasm32"))]
                    let groups = p.edges.par_chunks(1024);
                    #[cfg(target_arch = "wasm32")]
                    let groups = p.edges.chunks(1024);
                    for ls in groups.map(projected).collect::<Result<Vec<_>, _>>()? {
                        out.extend(ls)
                    }
                } else {
                    out.extend(projected(&p.edges)?)
                }
                Ok(out)
            })
            .collect();
        Ok(chunks?.into_iter().flatten().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_asymmetric_cut_is_stable_across_absolute_levels() {
        let v = [1., 2., 0., 5., 2., 0., 1., 2., 2.];
        let index =
            PlanIndex::new(std::iter::once((&v[..], &[0, 1, 2][..])), [30., 40., 3.]).unwrap();
        let cut = |z| {
            index
                .sketch(z, 0.5)
                .unwrap()
                .into_iter()
                .find(|s| s.cut)
                .unwrap()
        };
        assert_eq!(cut(4.).ends, [[3., 2.], [1., 2.]]);
        assert_eq!(cut(4.5).ends, [[2., 2.], [1., 2.]]);
        assert!(index.sketch(6., 0.5).unwrap().is_empty());
        assert_eq!(index.sketch(4., 0.), Err(InvalidInput));
        assert_eq!(index.bounds(), [[1., 2., 0.], [5., 2., 2.]]);
        assert_eq!(index.side_edges().count(), 3);
    }
    #[test]
    fn occlusion_and_far_limit_are_recomputed_for_each_view() {
        let v = [
            0., 0., 0., 1., 0., 0., 0., 1., 0., -1., -1., 1., 4., -1., 1., -1., 4., 1.,
        ];
        let index =
            PlanIndex::new(std::iter::once((&v[..], &[0, 1, 2, 3, 4, 5][..])), [0.; 3]).unwrap();
        let lines = |z, d| index.sketch(z, d).unwrap();
        assert_eq!(lines(0.5, 1.).len(), 3);
        assert!(lines(0.5, 0.1).is_empty());
        assert_eq!(lines(1.5, 2.).len(), 3);
        assert!(lines(1.5, 2.)
            .iter()
            .all(|l| l.ends.iter().all(|p| p.contains(&-1.) || p.contains(&4.))));
        assert!(PlanIndex::new(std::iter::once((&v[..], &[0, 1, 9][..])), [0.; 3]).is_err());
    }
}
