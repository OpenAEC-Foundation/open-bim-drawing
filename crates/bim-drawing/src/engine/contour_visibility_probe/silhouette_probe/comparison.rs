use super::*;
mod execution;
mod figures;
type Line = [[f64; 2]; 2];
pub(super) fn signature(r: &ProjectionRequest<'_>, cs: &[Candidate]) -> Option<Vec<String>> {
    if !cs.iter().all(|c| support_valid(r, c)) {
        return None;
    }
    let mut result=cs.iter().map(|c|{
        let mut ends=c.ends.map(|p|p.map(bits));ends.sort();
        let mut faces=c.faces.iter().map(|f|{
            let mut points=f.points.map(|p|p.map(bits));points.sort();
            json!({"object":f.object,"mesh":f.mesh,"points":points,"declarations":f.declarations,"placement":{"scale":f.placement.metres_per_unit,"linear":f.placement.linear,"translation":f.placement.translation_metres}}).to_string()
        }).collect::<Vec<_>>();faces.sort();
        json!({"ends":ends,"kinds":c.kinds,"faces":faces}).to_string()
    }).collect::<Vec<_>>();
    result.sort();
    Some(result)
}
fn on_segment(p: P3, line: [P3; 2]) -> bool {
    let d: P3 = std::array::from_fn(|k| line[1][k] - line[0][k]);
    let n = d.iter().map(|x| x * x).sum::<f64>();
    if n == 0. {
        return near(p, line[0]);
    }
    let t = (0..3).map(|k| (p[k] - line[0][k]) * d[k]).sum::<f64>() / n;
    (-1e-10..=1. + 1e-10).contains(&t) && near(p, lerp(line, t))
}
fn support_valid(r: &ProjectionRequest<'_>, c: &Candidate) -> bool {
    if c.faces.is_empty() || !c.ends.into_iter().all(|p| on_segment(p, c.original)) {
        return false;
    }
    let placement_key = |p: &Placement| {
        std::iter::once(p.metres_per_unit)
            .chain(p.linear.into_iter().flatten())
            .chain(p.translation_metres)
            .map(bits)
            .collect::<Vec<_>>()
    };
    let object = c.faces[0].object;
    if c.faces.iter().any(|f| f.object != object) {
        return false;
    }
    let mut expected = BTreeSet::new();
    for bi in 0..r.input.scene.batch_count() {
        let b = r.input.scene.batch(BatchHandle(bi)).unwrap();
        if !b.participation.project || b.object.0 != object {
            continue;
        }
        let mesh = r.input.scene.mesh(b.mesh).unwrap();
        for ordinal in b.triangles.clone() {
            let tri = cut::triangle(r, &b, &mesh, ordinal);
            if c.original
                .into_iter()
                .all(|p| tri.iter().any(|&v| near(p, v)))
            {
                expected.insert((b.mesh.0, ordinal, placement_key(&b.placement)));
            }
        }
    }
    let actual: BTreeSet<_> = c
        .faces
        .iter()
        .map(|f| (f.mesh, f.ordinal, placement_key(&f.placement)))
        .collect();
    if expected != actual || actual.len() != c.faces.len() {
        return false;
    }
    for face in &c.faces {
        let applicable: Vec<_> = (0..r.input.scene.batch_count())
            .filter(|&i| {
                let b = r.input.scene.batch(BatchHandle(i)).unwrap();
                b.object.0 == face.object
                    && b.mesh.0 == face.mesh
                    && b.triangles.contains(&face.ordinal)
                    && b.participation.project
                    && b.placement.metres_per_unit == face.placement.metres_per_unit
                    && b.placement.linear == face.placement.linear
                    && b.placement.translation_metres == face.placement.translation_metres
            })
            .collect();
        if applicable != face.declarations {
            return false;
        }
        let Some(&bi) = face.declarations.first() else {
            return false;
        };
        let b = r.input.scene.batch(BatchHandle(bi)).unwrap();
        let tri = cut::triangle(r, &b, &r.input.scene.mesh(b.mesh).unwrap(), face.ordinal);
        if !(0..3).all(|i| near(tri[i], face.points[i]))
            || !c
                .original
                .into_iter()
                .all(|p| (0..3).any(|i| near(p, tri[i])))
        {
            return false;
        }
    }
    true
}
fn line_ranges(carrier: Line, actual: &[Line], expand: f64) -> Vec<[f64; 2]> {
    let [a, b] = carrier;
    let n = (b[0] - a[0]).hypot(b[1] - a[1]);
    if n == 0. {
        return vec![];
    }
    let d = [(b[0] - a[0]) / n, (b[1] - a[1]) / n];
    let mut ranges = vec![];
    for &[p, q] in actual {
        let perp = |p: [f64; 2]| ((p[0] - a[0]) * d[1] - (p[1] - a[1]) * d[0]).abs();
        if perp(p) > 1e-4 || perp(q) > 1e-4 {
            continue;
        }
        let along = |p: [f64; 2]| (p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1];
        let lo = (along(p).min(along(q)) - expand).max(0.);
        let hi = (along(p).max(along(q)) + expand).min(n);
        if hi > lo {
            ranges.push([lo, hi]);
        }
    }
    normalize(ranges)
}
fn coverage_measure(
    wanted: &[Line],
    actual: &[Line],
    hidden: Option<[f64; 2]>,
    tolerance: f64,
) -> Value {
    if wanted.is_empty() {
        return json!({"matches":false,"uncomputed":true});
    }
    let (mut expected_length, mut covered, mut difference, mut outside) = (0., 0., 0., 0.);
    for &edge in wanted {
        let n = (edge[1][0] - edge[0][0]).hypot(edge[1][1] - edge[0][1]);
        let actual = line_ranges(edge, actual, 0.);
        let mut boundaries = vec![0., n];
        let expected = if let Some([a, b]) = hidden.filter(|_| {
            edge[0][1].abs() < 1e-8
                && edge[1][1].abs() < 1e-8
                && (edge[0][0] - edge[1][0]).abs() > 1e-12
        }) {
            let a = (a - edge[0][0]) / (edge[1][0] - edge[0][0]) * n;
            let b = (b - edge[0][0]) / (edge[1][0] - edge[0][0]) * n;
            let (lo, hi) = (a.min(b).clamp(0., n), a.max(b).clamp(0., n));
            boundaries.extend([lo, hi]);
            normalize(vec![[0., lo], [hi, n]])
        } else {
            vec![[0., n]]
        };
        let mut cuts = vec![0., n];
        for r in actual.iter().chain(&expected) {
            cuts.extend(r);
        }
        for &b in &boundaries {
            cuts.extend([(b - tolerance).clamp(0., n), (b + tolerance).clamp(0., n)]);
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for w in cuts.windows(2) {
            let mid = (w[0] + w[1]) * 0.5;
            let delta = w[1] - w[0];
            let inside = |rs: &Vec<[f64; 2]>| rs.iter().any(|r| r[0] <= mid && r[1] >= mid);
            let (a, e) = (inside(&actual), inside(&expected));
            if e {
                expected_length += delta;
                if a {
                    covered += delta;
                }
            }
            if a != e {
                difference += delta;
                if boundaries.iter().all(|b| (mid - b).abs() > tolerance) {
                    outside += delta;
                }
            }
        }
    }
    let extra: f64 = actual
        .iter()
        .map(|&line| {
            let n = (line[1][0] - line[0][0]).hypot(line[1][1] - line[0][1]);
            let present: f64 = line_ranges(line, wanted, 1e-4)
                .iter()
                .map(|r| r[1] - r[0])
                .sum();
            (n - present).max(0.)
        })
        .sum();
    json!({"matches":outside<=1e-8 && extra<=1e-8,"coverage":if expected_length>0. {Some(covered/expected_length)}else{None},"symmetric_difference_m":difference,"outside_boundary_bands_m":outside,"extra_length_with_multiplicity_m":extra,"boundary_tolerance_m":tolerance})
}
fn uv(ends: [P3; 2]) -> Line {
    ends.map(|p| [p[0], p[1]])
}
fn rectangle(x: f64, y: f64, w: f64, h: f64) -> Vec<Line> {
    let ps = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
    (0..4).map(|i| [ps[i], ps[(i + 1) % 4]]).collect()
}
#[test]
fn source_certificate_rejects_wrong_depth_and_lost_declarations() {
    with_request(&fixture("repeated-placements"), |r| {
        let c = derive(r, CANDIDATE_LIMIT).unwrap();
        assert!(c.iter().all(|c| support_valid(r, c)));
        let mut wrong = c[0].clone();
        wrong.ends[0][2] += 0.01;
        assert!(!support_valid(r, &wrong));
        let mut lost = c
            .iter()
            .find(|c| c.faces.iter().any(|f| f.declarations.len() > 1))
            .unwrap()
            .clone();
        lost.faces[0].declarations.pop();
        assert!(!support_valid(r, &lost));
    });
}
#[test]
fn source_certificate_requires_all_incident_faces() {
    with_request(&fixture("horizontal-cylinder-24"), |r| {
        let mut c = derive(r, CANDIDATE_LIMIT)
            .unwrap()
            .into_iter()
            .find(|c| c.faces.len() == 2)
            .unwrap();
        c.faces.pop();
        assert!(
            !support_valid(r, &c),
            "omitting one source face is not complete attribution"
        );
    });
}
#[test]
fn transformed_candidate_signature_rejects_lost_incident_support() {
    with_request(&fixture("horizontal-cylinder-24"), |r| {
        let mut cs = derive(r, CANDIDATE_LIMIT).unwrap();
        cs.iter_mut()
            .find(|c| c.faces.len() == 2)
            .unwrap()
            .faces
            .pop();
        assert!(signature(r, &cs).is_none());
    });
}
#[test]
fn missing_side_gap_bridge_and_missing_shadow_fail_independent_coverage() {
    let wanted = rectangle(0., 0., 2., 1.);
    assert_eq!(
        coverage_measure(&wanted, &wanted, None, 0.004)["matches"],
        true
    );
    assert_eq!(
        coverage_measure(&wanted, &wanted[..3], None, 0.004)["matches"],
        false
    );
    assert_eq!(
        coverage_measure(&wanted, &wanted, Some([0.75, 1.25]), 0.004)["matches"],
        false
    );
    let mut gap = rectangle(0., 0., 1., 1.);
    gap.extend(rectangle(1.001, 0., 1., 1.));
    let mut bridged = gap.clone();
    bridged.push([[1., 0.], [1.001, 0.]]);
    assert_eq!(
        coverage_measure(&gap, &bridged, None, 0.004)["matches"],
        false
    );
}
