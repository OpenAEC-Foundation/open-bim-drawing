use super::*;

pub(super) fn spans(rings: &[Vec<Point>]) -> Vec<Span> {
    rings
        .iter()
        .flat_map(|r| (0..r.len()).map(|i| [r[i], r[(i + 1) % r.len()]]))
        .collect()
}

/// Length-weighted union of collinear supporting intervals, independent of splits/order.
pub(super) fn coverage(wanted: &[Span], actual: &[Span], eps: f64) -> f64 {
    let mut total = 0.;
    let mut covered = 0.;
    for &[a, b] in wanted {
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        if length == 0. {
            continue;
        }
        total += length;
        let d = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        let mut intervals = vec![];
        for &[p, q] in actual {
            let cross = |v: Point| ((v[0] - a[0]) * d[1] - (v[1] - a[1]) * d[0]).abs();
            if cross(p) > eps || cross(q) > eps {
                continue;
            }
            let t = |v: Point| (v[0] - a[0]) * d[0] + (v[1] - a[1]) * d[1];
            let (s, e) = (t(p).min(t(q)).max(0.), t(p).max(t(q)).min(length));
            if e > s {
                intervals.push((s, e));
            }
        }
        intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut end: f64 = 0.;
        for (s, e) in intervals {
            covered += (e - end.max(s)).max(0.);
            end = end.max(e);
        }
    }
    if total == 0. {
        1.
    } else {
        covered / total
    }
}

fn contains(ring: &[Point], p: Point) -> bool {
    let mut inside = false;
    for [a, b] in spans(&[ring.to_vec()]) {
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            inside = !inside;
        }
    }
    inside
}

/// Fixtures have disjoint or strictly nested simple rings; use even/odd nesting,
/// never signed winding or delivery order, to distinguish holes and islands.
fn nesting(rings: &[Vec<Point>], i: usize) -> usize {
    rings
        .iter()
        .enumerate()
        .filter(|(j, r)| *j != i && contains(r, rings[i][0]))
        .count()
}

pub(super) fn topology(rings: &[Vec<Point>]) -> (usize, usize) {
    let holes = (0..rings.len())
        .filter(|&i| nesting(rings, i) % 2 == 1)
        .count();
    (rings.len() - holes, holes)
}

pub(super) fn filled_area(rings: &[Vec<Point>]) -> f64 {
    (0..rings.len())
        .map(|i| {
            let origin = rings[i][0];
            let area = spans(&[rings[i].clone()])
                .iter()
                .map(|[a, b]| {
                    (a[0] - origin[0]) * (b[1] - origin[1])
                        - (a[1] - origin[1]) * (b[0] - origin[0])
                })
                .sum::<f64>()
                .abs()
                * 0.5;
            if nesting(rings, i).is_multiple_of(2) {
                area
            } else {
                -area
            }
        })
        .sum()
}

#[test]
fn coverage_is_split_order_and_direction_independent() {
    let a = [[[0., 0.], [4., 0.]]];
    let b = [[[4., 0.], [1., 0.]], [[0., 0.], [2., 0.]]];
    assert_eq!(coverage(&a, &b, 1e-4), 1.);
    assert_eq!(
        coverage(&a, &[[[0., 0.], [1., 0.]], [[2., 0.], [4., 0.]]], 1e-4),
        0.75
    );
}

fn point_distance_squared(v: Point, [p, q]: Span) -> f64 {
    let d = [q[0] - p[0], q[1] - p[1]];
    let length2 = d[0] * d[0] + d[1] * d[1];
    let t = if length2 == 0. {
        0.
    } else {
        (((v[0] - p[0]) * d[0] + (v[1] - p[1]) * d[1]) / length2).clamp(0., 1.)
    };
    (v[0] - p[0] - t * d[0]).powi(2) + (v[1] - p[1] - t * d[1]).powi(2)
}

/// Exact piecewise-quadratic lower envelope in f64, for these small polygonal
/// fixtures. Endpoints alone miss the middle of a gap. No coordinate snapping.
pub(super) fn directed_distance(wanted: &[Span], actual: &[Span]) -> f64 {
    if wanted.is_empty() {
        return 0.;
    }
    if actual.is_empty() {
        return f64::INFINITY;
    }
    let mut maximum: f64 = 0.;
    for &[a, b] in wanted {
        let v = [b[0] - a[0], b[1] - a[1]];
        let at = |t: f64| [a[0] + t * v[0], a[1] + t * v[1]];
        let mut cuts = vec![0., 1.];
        for &[p, q] in actual {
            let d = [q[0] - p[0], q[1] - p[1]];
            let l = d[0] * d[0] + d[1] * d[1];
            let speed = v[0] * d[0] + v[1] * d[1];
            if speed != 0. {
                for target in [0., l] {
                    let t = (target - (a[0] - p[0]) * d[0] - (a[1] - p[1]) * d[1]) / speed;
                    if t > 0. && t < 1. {
                        cuts.push(t);
                    }
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for pair in cuts.windows(2) {
            let (lo, hi) = (pair[0], pair[1]);
            // Parameterize locally on [0,1] to avoid coefficient cancellation.
            let polynomials: Vec<_> = actual
                .iter()
                .map(|&s| {
                    let f0 = point_distance_squared(at(lo), s);
                    let fm = point_distance_squared(at((lo + hi) * 0.5), s);
                    let f1 = point_distance_squared(at(hi), s);
                    let aa = 2. * (f1 + f0 - 2. * fm);
                    [aa, f1 - f0 - aa, f0]
                })
                .collect();
            let mut candidates = vec![0., 1.];
            for i in 0..polynomials.len() {
                for j in 0..i {
                    let aa = polynomials[i][0] - polynomials[j][0];
                    let bb = polynomials[i][1] - polynomials[j][1];
                    let cc = polynomials[i][2] - polynomials[j][2];
                    if aa.abs() < 1e-20 {
                        if bb.abs() > 1e-20 {
                            candidates.push(-cc / bb);
                        }
                    } else {
                        let disc = bb * bb - 4. * aa * cc;
                        if disc >= 0. {
                            // Preserve the small root when subtraction cancels.
                            let q = -0.5 * (bb + disc.sqrt().copysign(bb));
                            if q == 0. {
                                candidates.push(-bb / (2. * aa));
                            } else {
                                candidates.extend([q / aa, cc / q]);
                            }
                        }
                    }
                }
            }
            for t in candidates
                .into_iter()
                .filter(|t| t.is_finite() && *t >= 0. && *t <= 1.)
            {
                let p = at(lo + t * (hi - lo));
                let nearest = actual
                    .iter()
                    .map(|&s| point_distance_squared(p, s))
                    .fold(f64::INFINITY, f64::min);
                maximum = maximum.max(nearest);
            }
        }
    }
    maximum.sqrt()
}

#[test]
fn distance_detects_interior_gap_and_is_independent_of_split_points() {
    let whole = [[[0., 0.], [4., 0.]]];
    let gap = [[[0., 0.], [1., 0.]], [[3., 0.], [4., 0.]]];
    assert!((directed_distance(&whole, &gap) - 1.).abs() < 1e-12);
    assert_eq!(directed_distance(&gap, &whole), 0.);
    assert!((directed_distance(&whole, &[[[0., 2.], [4., 2.]]]) - 2.).abs() < 1e-12);
}

#[test]
fn filled_area_preserves_precision_far_from_local_origin() {
    let ring = vec![
        [-1000006.1, -2000002.],
        [-1000005.9, -2000002.],
        [-1000005.9, -1999998.],
        [-1000006.1, -1999998.],
    ];
    let width = ring[1][0] - ring[0][0];
    assert!(
        (filled_area(&[ring]) - width * 4.).abs() < 1e-12,
        "area must not multiply large absolute coordinates"
    );
}

#[test]
fn asymmetric_nearest_support_crossover_has_exact_maximum_distance() {
    let wanted = [[[0., 0.], [4., 0.]]];
    let actual = [[[0.1, 0.], [0.1, 1.]], [[3.1, 0.], [3.1, 1.]]];
    assert!((directed_distance(&wanted, &actual) - 1.5).abs() < 1e-12);
}
