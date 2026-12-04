use super::*;
#[derive(Clone, Debug)]
pub(super) struct SurfaceSupport {
    pub edge: usize,
    pub triangle: usize,
    pub interval: [f64; 2],
    pub near: [P3; 2],
    pub far: [P3; 2],
    pub weights: [P3; 2],
    pub far_weights: [P3; 2],
    pub residual: f64,
    pub depth_error: f64,
    pub edge_on: bool,
}
#[derive(Clone, Debug)]
pub(super) struct LiftedSpan {
    pub edge: usize,
    pub interval: [f64; 2],
    pub ends: [P3; 2],
    pub supports: Vec<usize>,
}
#[derive(Clone, Debug)]
pub(super) struct Unresolved {
    pub edge: usize,
    pub interval: [f64; 2],
    pub reason: &'static str,
}
#[derive(Clone, Debug, Default)]
pub(super) struct RecoveryReport {
    pub spans: Vec<LiftedSpan>,
    pub supports: Vec<SurfaceSupport>,
    pub unresolved: Vec<Unresolved>,
    pub failure: Option<ProbeFailure>,
    pub pairs: usize,
    pub crossings: usize,
}
const EPS_UV: f64 = 1e-4;
const EPS_DEPTH: f64 = 1e-5;
fn at<const N: usize>(ends: [[f64; N]; 2], t: f64) -> [f64; N] {
    std::array::from_fn(|k| ends[0][k] + t * (ends[1][k] - ends[0][k]))
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn uv(p: P3) -> P2 {
    [p[0], p[1]]
}
fn point(tri: [P3; 3], w: P3) -> P3 {
    std::array::from_fn(|k| (0..3).map(|i| tri[i][k] * w[i]).sum())
}
fn clip(range: &mut [f64; 2], f: [f64; 2], minimum: f64) -> bool {
    let d = f[1] - f[0];
    if d == 0. {
        return f[0] >= minimum;
    }
    let t = (minimum - f[0]) / d;
    if d > 0. {
        range[0] = range[0].max(t);
    } else {
        range[1] = range[1].min(t);
    }
    range[1] > range[0]
}
fn sort_cuts(cuts: &mut Vec<f64>) {
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 32. * f64::EPSILON);
}
fn cert_weights(w: P3) -> P3 {
    let mut w = w.map(|v| v.max(0.));
    let sum = w.iter().sum::<f64>();
    for x in &mut w {
        *x /= sum;
    }
    w
}
fn add_support(
    output: &mut Vec<SurfaceSupport>,
    tri: [P3; 3],
    (edge, triangle): (usize, usize),
    interval: [f64; 2],
    [weights, far_weights]: [[P3; 2]; 2],
    line: [P2; 2],
    edge_on: bool,
) -> Result<(), ProbeFailure> {
    let near = weights.map(|w| point(tri, w));
    let far = far_weights.map(|w| point(tri, w));
    let residual = (0..2)
        .map(|i| {
            let q = at(line, interval[i]);
            (near[i][0] - q[0]).hypot(near[i][1] - q[1])
        })
        .fold(0., f64::max);
    if !residual.is_finite()
        || residual > EPS_UV
        || near.iter().chain(&far).flatten().any(|v| !v.is_finite())
    {
        return Err(ProbeFailure::NumericallyUnresolved);
    }
    output.push(SurfaceSupport {
        edge,
        triangle,
        interval,
        near,
        far,
        weights,
        far_weights,
        residual,
        depth_error: 0.,
        edge_on,
    });
    Ok(())
}
fn triangle_support(
    c: &SurfaceCatalogue,
    tri: [P3; 3],
    line: [P2; 2],
    edge: usize,
    triangle: usize,
) -> Result<Vec<SurfaceSupport>, ProbeFailure> {
    let mut result = vec![];
    let a = uv(tri[0]);
    let b = uv(tri[1]);
    let d = uv(tri[2]);
    let area = cross(sub(b, a), sub(d, a));
    let pairs = [(0, 1), (1, 2), (2, 0)];
    let &(i, j) = pairs
        .iter()
        .max_by(|&&(a, b), &&(c, d)| {
            let l = |i: usize, j: usize| (tri[i][0] - tri[j][0]).hypot(tri[i][1] - tri[j][1]);
            l(a, b).total_cmp(&l(c, d))
        })
        .unwrap();
    let axis = sub(uv(tri[j]), uv(tri[i]));
    let len = axis[0].hypot(axis[1]);
    if len == 0. {
        return Ok(result);
    }
    let numerical = 128. * f64::EPSILON * len * len;
    if area != 0. && area.abs() / len / len < 1e-10 {
        let overlaps = (0..2).all(|k| {
            line[0][k].min(line[1][k])
                <= tri.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max) + c.uv_error
                && line[0][k].max(line[1][k])
                    >= tri.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min) - c.uv_error
        });
        return if overlaps {
            Err(ProbeFailure::NumericallyUnresolved)
        } else {
            Ok(result)
        };
    }
    if area.abs() > numerical {
        let weights = |q: P2| {
            let x = cross(sub(q, a), sub(d, a)) / area;
            let y = cross(sub(b, a), sub(q, a)) / area;
            [1. - x - y, x, y]
        };
        let ww = line.map(weights);
        let depths = ww.map(|w| point(tri, w)[2]);
        let mut range = [0., 1.];
        let mut valid = true;
        for (&a, &b) in ww[0].iter().zip(&ww[1]) {
            let mut f = [a, b];
            if f[0].abs() < 64. * f64::EPSILON && f[1].abs() < 64. * f64::EPSILON {
                f = [0., 0.];
            }
            valid &= clip(&mut range, f, 0.);
        }
        if !valid && c.uv_error > 0. && c.uv_error <= EPS_UV {
            // Only a measured input conversion bound can rescue an outside edge.
            range = [0., 1.];
            valid = true;
            for (k, _) in ww[0].iter().enumerate() {
                let gradient = {
                    let x = weights([line[0][0] + 1., line[0][1]])[k] - ww[0][k];
                    let y = weights([line[0][0], line[0][1] + 1.])[k] - ww[0][k];
                    x.hypot(y)
                };
                valid &= clip(&mut range, [ww[0][k], ww[1][k]], -c.uv_error * gradient);
            }
        }
        valid &= clip(&mut range, depths, 0.) && clip(&mut range, depths.map(|z| -z), -c.depth);
        if valid && range[1] > range[0] {
            let raw = range.map(|t| at(ww, t));
            let ws = raw.map(cert_weights);
            let error = (0..2)
                .map(|i| (point(tri, raw[i])[2] - point(tri, ws[i])[2]).abs())
                .fold(0., f64::max);
            if error > EPS_DEPTH {
                return Err(ProbeFailure::NumericallyUnresolved);
            }
            add_support(
                &mut result,
                tri,
                (edge, triangle),
                range,
                [ws, ws],
                line,
                false,
            )?;
            result.last_mut().unwrap().depth_error = error;
        }
        return Ok(result);
    }
    // Exactly rank-one projection. Intersect edges in its 1D projected axis.
    let direction = [axis[0] / len, axis[1] / len];
    let origin = uv(tri[i]);
    if line
        .iter()
        .any(|p| cross(sub(*p, origin), direction).abs() > 1e-12 * len.max(1.))
    {
        return Ok(result);
    }
    let along = |p: P2| (p[0] - origin[0]) * direction[0] + (p[1] - origin[1]) * direction[1];
    let ss = tri.map(|p| along(uv(p)));
    let sline = line.map(along);
    let speed = sline[1] - sline[0];
    if speed == 0. {
        return Ok(result);
    }
    let mut cuts = vec![0., 1.];
    for s in ss {
        let t = (s - sline[0]) / speed;
        if t > 0. && t < 1. {
            cuts.push(t);
        }
    }
    sort_cuts(&mut cuts);
    for pair in cuts.windows(2) {
        let mid = (pair[0] + pair[1]) * 0.5;
        let s = sline[0] + mid * speed;
        let mut active = vec![];
        for (i, j) in pairs {
            if ss[i] == ss[j] || s < ss[i].min(ss[j]) || s > ss[i].max(ss[j]) {
                continue;
            }
            let ws: [P3; 2] = [0., 1.].map(|t| {
                let v = (sline[0] + t * speed - ss[i]) / (ss[j] - ss[i]);
                let mut w = [0.; 3];
                w[i] = 1. - v;
                w[j] = v;
                w
            });
            active.push(ws);
        }
        if active.is_empty() {
            continue;
        }
        active.sort_by(|x, y| point(tri, at(*x, mid))[2].total_cmp(&point(tri, at(*y, mid))[2]));
        let near = active[0];
        let far = *active.last().unwrap();
        let near_d = near.map(|w| point(tri, w)[2]);
        let far_d = far.map(|w| point(tri, w)[2]);
        let mut inner = vec![pair[0], pair[1]];
        for dd in [near_d, far_d] {
            for plane in [0., c.depth] {
                if dd[1] != dd[0] {
                    let t = (plane - dd[0]) / (dd[1] - dd[0]);
                    if t > pair[0] && t < pair[1] {
                        inner.push(t);
                    }
                }
            }
        }
        sort_cuts(&mut inner);
        for p in inner.windows(2) {
            let mid = (p[0] + p[1]) * 0.5;
            if far_d[0] + mid * (far_d[1] - far_d[0]) < 0.
                || near_d[0] + mid * (near_d[1] - near_d[0]) > c.depth
            {
                continue;
            }
            let make = |t: f64, front: bool| {
                let a = at(near, t);
                let b = at(far, t);
                let da = point(tri, a)[2];
                let db = point(tri, b)[2];
                let target = if front { da.max(0.) } else { db.min(c.depth) };
                if db == da {
                    cert_weights(a)
                } else {
                    cert_weights(at([a, b], (target - da) / (db - da)))
                }
            };
            let range = [p[0], p[1]];
            let nw = range.map(|t| make(t, true));
            let fw = range.map(|t| make(t, false));
            add_support(
                &mut result,
                tri,
                (edge, triangle),
                range,
                [nw, fw],
                line,
                true,
            )?;
        }
    }
    Ok(result)
}
fn support_at(s: &SurfaceSupport, t: f64) -> P3 {
    at(
        s.near,
        (t - s.interval[0]) / (s.interval[1] - s.interval[0]),
    )
}
pub(super) fn recover_edges(
    c: &SurfaceCatalogue,
    edges: &[[P2; 2]],
    limits: &ProbeLimits,
) -> RecoveryReport {
    let mut report = RecoveryReport::default();
    let run = |report: &mut RecoveryReport| -> Result<(), ProbeFailure> {
        if edges.len() > limits.edges || edges.iter().flatten().flatten().any(|v| !v.is_finite()) {
            return Err(ProbeFailure::ResourceLimit);
        }
        for (edge, &line) in edges.iter().enumerate() {
            let first = report.supports.len();
            for (triangle, t) in c.triangles.iter().enumerate() {
                if report.pairs >= limits.pairs {
                    return Err(ProbeFailure::ResourceLimit);
                }
                report.pairs += 1;
                match triangle_support(c, t.points, line, edge, triangle) {
                    Ok(s) => {
                        if report.supports.len() + s.len() > limits.intervals {
                            return Err(ProbeFailure::ResourceLimit);
                        }
                        report.supports.extend(s);
                    }
                    Err(ProbeFailure::NumericallyUnresolved) => {
                        report.unresolved.push(Unresolved {
                            edge,
                            interval: [0., 1.],
                            reason: "ill-conditioned projected surface",
                        });
                    }
                    Err(e) => return Err(e),
                }
            }
            if report.unresolved.iter().any(|u| u.edge == edge) {
                continue;
            }
            let mut cuts = vec![0., 1.];
            for s in &report.supports[first..] {
                cuts.extend(s.interval);
            }
            for i in first..report.supports.len() {
                for j in first..i {
                    if report.crossings >= limits.crossings {
                        return Err(ProbeFailure::ResourceLimit);
                    }
                    report.crossings += 1;
                    let (a, b) = (&report.supports[i], &report.supports[j]);
                    let lo = a.interval[0].max(b.interval[0]);
                    let hi = a.interval[1].min(b.interval[1]);
                    if hi <= lo {
                        continue;
                    }
                    let f0 = support_at(a, lo)[2] - support_at(b, lo)[2];
                    let f1 = support_at(a, hi)[2] - support_at(b, hi)[2];
                    if f0 * f1 < 0. {
                        cuts.push(lo + (hi - lo) * (-f0 / (f1 - f0)));
                    }
                }
            }
            sort_cuts(&mut cuts);
            for w in cuts.windows(2) {
                let range = [w[0], w[1]];
                if range[1] <= range[0] {
                    continue;
                }
                let mid = (w[0] + w[1]) * 0.5;
                let active: Vec<_> = (first..report.supports.len())
                    .filter(|&i| {
                        report.supports[i].interval[0] <= mid
                            && report.supports[i].interval[1] >= mid
                    })
                    .collect();
                if active.is_empty() {
                    report.unresolved.push(Unresolved {
                        edge,
                        interval: range,
                        reason: "no source surface in depth band",
                    });
                    continue;
                }
                let nearest = *active
                    .iter()
                    .min_by(|&&i, &&j| {
                        support_at(&report.supports[i], mid)[2]
                            .total_cmp(&support_at(&report.supports[j], mid)[2])
                    })
                    .unwrap();
                let near = &report.supports[nearest];
                let depth = support_at(near, mid)[2];
                let numerical = 256. * f64::EPSILON * depth.abs().max(1.);
                let uncertain = active.iter().any(|&i| {
                    let s = &report.supports[i];
                    let delta = (support_at(s, mid)[2] - depth).abs();
                    (delta > numerical && delta <= s.depth_error + near.depth_error + numerical)
                        || ((s.residual > 1e-12 || near.residual > 1e-12)
                            && delta > numerical
                            && i != nearest)
                });
                if uncertain {
                    report.unresolved.push(Unresolved {
                        edge,
                        interval: range,
                        reason: "uncertain projected support or depth ordering",
                    });
                    continue;
                }
                let supports: Vec<_> = active
                    .into_iter()
                    .filter(|&i| {
                        range.iter().all(|&t| {
                            (support_at(&report.supports[i], t)[2] - support_at(near, t)[2]).abs()
                                <= numerical
                        })
                    })
                    .collect();
                if supports.is_empty() {
                    return Err(ProbeFailure::NumericallyUnresolved);
                }
                if report.spans.len() >= limits.spans {
                    return Err(ProbeFailure::ResourceLimit);
                }
                report.spans.push(LiftedSpan {
                    edge,
                    interval: range,
                    ends: range.map(|t| support_at(near, t)),
                    supports,
                });
            }
        }
        Ok(())
    };
    if let Err(e) = run(&mut report) {
        report.failure = Some(e);
        report.spans.clear();
    }
    report
}
pub(super) fn recover_support(
    c: &SurfaceCatalogue,
    rings: &[Vec<P2>],
    limits: &ProbeLimits,
) -> RecoveryReport {
    let edges: Vec<_> = rings
        .iter()
        .flat_map(|ring| (0..ring.len()).map(|i| [ring[i], ring[(i + 1) % ring.len()]]))
        .collect();
    recover_edges(c, &edges, limits)
}
#[cfg(test)]
fn cat(scene: &fixtures::Scene) -> SurfaceCatalogue {
    catalogue::build_catalogue(
        &request(scene, &default_view(), &options()),
        scene.group(0),
        OutlineInputMode::WholeObject,
        &ProbeLimits::default(),
    )
    .unwrap()
}
#[test]
fn ramp_keeps_both_endpoint_depths() {
    let r = recover_edges(
        &cat(&fixtures::Scene::ramp()),
        &[[[0., 0.], [2., 0.]]],
        &ProbeLimits::default(),
    );
    assert!(!r.spans.is_empty());
    assert!(r.unresolved.is_empty());
    assert!((r.spans[0].ends[0][2] - 1.).abs() < 1e-12);
    assert!((r.spans.last().unwrap().ends[1][2] - 3.).abs() < 1e-12);
}
#[test]
fn nearest_support_switches_inside_one_contour_edge() {
    let scene = fixtures::crossing_ramps();
    let r = recover_edges(
        &cat(&scene),
        &[[[0., 0.], [2., 0.]]],
        &ProbeLimits::default(),
    );
    assert_eq!(r.spans.len(), 2, "must split the 1→2→1 depth profile");
    assert!((r.spans[0].interval[1] - 0.5).abs() < 1e-12);
    assert!((r.spans[0].ends[1][2] - 2.).abs() < 1e-12);
    assert!((r.spans[1].ends[1][2] - 1.).abs() < 1e-12);
    assert_ne!(
        r.supports[r.spans[0].supports[0]].triangle,
        r.supports[r.spans[1].supports[0]].triangle
    );
}
#[test]
fn equal_depth_surfaces_remain_a_set() {
    let mut scene = fixtures::Scene::ramp();
    scene.indices[0].extend([0, 1, 2, 0, 2, 3]);
    scene.batches[0].triangles = 0..4;
    let r = recover_edges(
        &cat(&scene),
        &[[[0., 0.], [2., 0.]]],
        &ProbeLimits::default(),
    );
    assert!(r.spans.iter().all(|s| s.supports.len() >= 2));
    assert!(!r.spans.is_empty());
}
#[test]
fn collinear_outline_spans_multiple_triangles() {
    let scene = fixtures::Scene::ramp();
    let r = recover_edges(
        &cat(&scene),
        &[[[0., 0.5], [2., 0.5]]],
        &ProbeLimits::default(),
    );
    assert_eq!(r.spans.len(), 2);
    assert!(r.unresolved.is_empty());
    assert!((r.spans[0].interval[1] - 0.5).abs() < 1e-12);
}
#[test]
fn edge_on_face_has_depth_range_not_fabricated_plane_depth() {
    let mut scene = fixtures::Scene::ramp();
    scene.positions[0] = vec![0., 0., 3., 2., 0., 1., 0., 0., 1.];
    scene.indices[0] = vec![0, 1, 2];
    scene.batches[0].triangles = 0..1;
    let r = recover_edges(
        &cat(&scene),
        &[[[0., 0.], [2., 0.]]],
        &ProbeLimits::default(),
    );
    assert!(!r.spans.is_empty());
    assert!(r.supports.iter().all(|s| s.edge_on));
    assert_eq!(r.supports[0].near[0][2], 1.);
    assert_eq!(r.supports[0].far[0][2], 3.);
}

#[test]
fn nearby_support_does_not_win_by_tolerance() {
    let r = recover_edges(
        &cat(&fixtures::Scene::ramp()),
        &[[[0., -0.00005], [2., -0.00005]]],
        &ProbeLimits::default(),
    );
    assert!(r.spans.is_empty());
    assert!(!r.unresolved.is_empty());
}

#[test]
fn measured_conversion_cannot_promote_an_outside_front_face() {
    for front_first in [false, true] {
        let mut scene = fixtures::Scene::ramp();
        let back = [0., 0., 1., 2., 0., 1., 0., 2., 1.];
        let front = [0., 1e-8, 3., 2., 1e-8, 3., 0., 1.50000003, 3.];
        scene.positions[0] = if front_first {
            [front.as_slice(), back.as_slice()].concat()
        } else {
            [back.as_slice(), front.as_slice()].concat()
        };
        scene.indices[0] = vec![0, 1, 2, 3, 4, 5];
        let c = cat(&scene);
        assert!(c.uv_error > 2.9e-8 && c.uv_error < 3.1e-8);
        let r = recover_edges(&c, &[[[0.1, 0.], [0.9, 0.]]], &ProbeLimits::default());
        assert!(
            r.spans.is_empty(),
            "nearby corrected front cannot displace exact depth3 support"
        );
        assert!(!r.unresolved.is_empty());
    }
}
#[test]
fn near_edge_on_refuses_uncertifiable_depth() {
    let mut scene = fixtures::Scene::ramp();
    scene.positions[0] = vec![0., 0., 3., 2., 0., 1., 0., 1e-12, 1.];
    scene.indices[0] = vec![0, 1, 2];
    scene.batches[0].triangles = 0..1;
    let r = recover_edges(
        &cat(&scene),
        &[[[0., 0.], [2., 0.]]],
        &ProbeLimits::default(),
    );
    assert!(r.spans.is_empty());
    assert!(r.unresolved[0].reason.contains("conditioned"));
}
#[test]
fn work_budget_is_not_empty() {
    let limits = ProbeLimits {
        edges: 0,
        ..ProbeLimits::default()
    };
    let r = recover_edges(
        &cat(&fixtures::Scene::ramp()),
        &[[[0., 0.], [2., 0.]]],
        &limits,
    );
    assert_eq!(r.failure, Some(ProbeFailure::ResourceLimit));
}
#[test]
fn depth_modes_expose_caps_and_missing_boundaries() {
    let case = super::super::fixtures::box_case();
    let scene = fixtures::Scene::from_case(&case);
    let mut view = default_view();
    view.frame.origin_metres[2] = 2.;
    view.depth_metres = 2.;
    let opts = options();
    let r = request(&scene, &view, &opts);
    let whole = catalogue::build_catalogue(
        &r,
        scene.group(0),
        OutlineInputMode::WholeObject,
        &ProbeLimits::default(),
    )
    .unwrap();
    let clipped = catalogue::build_catalogue(
        &r,
        scene.group(0),
        OutlineInputMode::ClippedShell,
        &ProbeLimits::default(),
    )
    .unwrap();
    let (status, rings) = catalogue::outline(&whole);
    assert_eq!(status, "Contours");
    assert!(!recover_support(&whole, &rings, &ProbeLimits::default())
        .spans
        .is_empty());
    assert_eq!(catalogue::outline(&clipped).0, "Empty");
    assert!(!clipped.triangles.is_empty());
}
#[test]
fn reordered_and_retessellated_inputs_preserve_qualified_depth() {
    let mut s = fixtures::Scene::ramp();
    s.positions[0].extend([1., 0.5, 2.]);
    s.indices[0] = vec![2, 3, 4, 0, 1, 4, 3, 0, 4, 1, 2, 4];
    s.batches[0].triangles = 0..4;
    let r = recover_edges(&cat(&s), &[[[0., 0.], [2., 0.]]], &ProbeLimits::default());
    assert!(r.unresolved.is_empty());
    for span in &r.spans {
        for p in span.ends {
            assert!((p[2] - (1. + p[0])).abs() < 1e-12);
        }
    }
    assert!(!r.spans.is_empty());
}
#[test]
fn rebasing_and_mm_units_preserve_world_support() {
    let mut s = fixtures::Scene::ramp();
    for p in &mut s.positions[0] {
        *p *= 1000.;
    }
    s.batches[0].placement.metres_per_unit = 0.001;
    s.batches[0].placement.translation_metres = [1e9, 2e9, 3e9];
    let mut view = default_view();
    view.frame.origin_metres = [1e9, 2e9, 3e9 + 4.];
    let opts = options();
    let c = catalogue::build_catalogue(
        &request(&s, &view, &opts),
        s.group(0),
        OutlineInputMode::WholeObject,
        &ProbeLimits::default(),
    )
    .unwrap();
    let r = recover_edges(&c, &[[[0., 0.], [2., 0.]]], &ProbeLimits::default());
    assert!(r.unresolved.is_empty());
    assert_eq!(r.spans[0].ends[0], [0., 0., 1.]);
    assert_eq!(r.spans.last().unwrap().ends[1], [2., 0., 3.]);
}
