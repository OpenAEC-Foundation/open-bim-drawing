//! Bounded experiment only. No production provider, contour depth or region claim.
mod baseline;
mod compare;
mod fixtures;
mod ifc_cases;
mod report;
mod support_probe;
use bim_drawing::input::Placement;
use bim_drawing::output::{Identity, PersistentId};

type Point = [f64; 2];
type Span = [Point; 2];

#[derive(Clone, Debug)]
struct ProbeCase {
    id: String,
    positions: Vec<f32>,
    indices: Vec<u32>,
    expected: Vec<Vec<Point>>,
    placement: Placement,
    external_origin: [f64; 3],
    source: PersistentId,
    coordinate_system: PersistentId,
    revision: String,
    objects: Vec<Identity>,
    batches: Vec<ProbeBatch>,
    clip: Option<[f64; 2]>,
    note: &'static str,
}

#[derive(Clone, Debug)]
struct ProbeBatch {
    triangles: std::ops::Range<usize>,
    object: usize,
    attribution: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProbeStatus {
    Contours,
    EmptyProjectedArea,
    InvalidInput,
    OverBudget,
    Unsupported,
}

#[derive(Debug)]
struct ProbeResult {
    status: ProbeStatus,
    rings: Vec<Vec<Point>>,
    axis_range: Option<[f64; 2]>,
    conversion_error: f64,
    elapsed: std::time::Duration,
    groups: Vec<(Identity, std::ops::Range<usize>)>,
    submitted_triangles: usize,
}

fn evaluated(case: &ProbeCase) -> Result<Vec<f64>, ProbeStatus> {
    let p = &case.placement;
    if case.positions.is_empty()
        || !case.positions.len().is_multiple_of(3)
        || !case.indices.len().is_multiple_of(3)
        || case.positions.iter().any(|v| !v.is_finite())
        || case
            .indices
            .iter()
            .any(|i| *i as usize >= case.positions.len() / 3)
        || !p.metres_per_unit.is_finite()
        || p.metres_per_unit <= 0.
        || p.linear
            .iter()
            .flatten()
            .chain(&p.translation_metres)
            .chain(&case.external_origin)
            .any(|v| !v.is_finite())
        || case.objects.is_empty()
        || case
            .clip
            .is_some_and(|[lo, hi]| !lo.is_finite() || !hi.is_finite() || lo >= hi)
    {
        return Err(ProbeStatus::InvalidInput);
    }
    let mut positions = Vec::with_capacity(case.positions.len());
    for xyz in case.positions.as_chunks::<3>().0.iter() {
        for i in 0..3 {
            // Cancel the external translation before adding small local geometry.
            // This preserves the f64 project frame without routing it through f32.
            let value = (p.translation_metres[i] - case.external_origin[i])
                + (0..3)
                    .map(|j| p.linear[i][j] * xyz[j] as f64 * p.metres_per_unit)
                    .sum::<f64>();
            if !value.is_finite() || !(value as f32).is_finite() {
                return Err(ProbeStatus::InvalidInput);
            }
            positions.push(value);
        }
    }
    Ok(positions)
}

fn scoped_triangles(case: &ProbeCase) -> Result<Vec<(usize, Vec<u32>)>, ProbeStatus> {
    let implicit = vec![ProbeBatch {
        triangles: 0..case.indices.len() / 3,
        object: 0,
        attribution: 0,
    }];
    let batches = if case.batches.is_empty() {
        &implicit
    } else {
        &case.batches
    };
    let mut output = std::collections::BTreeMap::<usize, (u8, Vec<u32>)>::new();
    let mut delivered = std::collections::BTreeSet::new();
    for b in batches {
        if b.object >= case.objects.len()
            || b.triangles.start > b.triangles.end
            || b.triangles.end > case.indices.len() / 3
        {
            return Err(ProbeStatus::InvalidInput);
        }
        let group = output.entry(b.object).or_insert((b.attribution, vec![]));
        if group.0 != b.attribution {
            return Err(ProbeStatus::Unsupported);
        }
        for t in b.triangles.clone() {
            if delivered.insert((b.object, t)) {
                group.1.extend_from_slice(&case.indices[3 * t..3 * t + 3]);
            }
        }
    }
    Ok(output
        .into_iter()
        .map(|(i, (_, indices))| (i, indices))
        .collect())
}

/// Test-only Sutherland-Hodgman clipping of shell triangles. It deliberately
/// does not create caps or interpret the shell as a volume.
fn clip_triangle(triangle: [[f64; 3]; 3], clip: Option<[f64; 2]>) -> Vec<[[f64; 3]; 3]> {
    let mut polygon = triangle.to_vec();
    if let Some([low, high]) = clip {
        for (limit, above) in [(low, true), (high, false)] {
            let mut next = vec![];
            for i in 0..polygon.len() {
                let a = polygon[i];
                let b = polygon[(i + 1) % polygon.len()];
                let inside = |p: [f64; 3]| if above { p[2] >= limit } else { p[2] <= limit };
                if inside(a) {
                    next.push(a);
                }
                if inside(a) != inside(b) {
                    let t = (limit - a[2]) / (b[2] - a[2]);
                    next.push(std::array::from_fn(|k| {
                        if k == 2 {
                            limit
                        } else {
                            a[k] + t * (b[k] - a[k])
                        }
                    }));
                }
            }
            polygon = next;
        }
    }
    (1..polygon.len().saturating_sub(1))
        .map(|i| [polygon[0], polygon[i], polygon[i + 1]])
        .collect()
}

fn probe(case: &ProbeCase) -> ProbeResult {
    use ifc_lite_geometry::projection_outline::{mesh_outline_2d, NoOutline, ProjectionAxis};
    let started = std::time::Instant::now();
    let mut result = ProbeResult {
        status: ProbeStatus::EmptyProjectedArea,
        rings: vec![],
        axis_range: None,
        conversion_error: 0.,
        elapsed: std::time::Duration::ZERO,
        groups: vec![],
        submitted_triangles: 0,
    };
    let run = || -> Result<_, ProbeStatus> { Ok((evaluated(case)?, scoped_triangles(case)?)) };
    let (positions, groups) = match run() {
        Ok(v) => v,
        Err(status) => {
            result.status = status;
            result.elapsed = started.elapsed();
            return result;
        }
    };
    for (object, indices) in groups {
        let mut points = vec![];
        for tri in indices.as_chunks::<3>().0.iter() {
            let triangle = std::array::from_fn(|i| {
                std::array::from_fn(|k| positions[tri[i] as usize * 3 + k])
            });
            for clipped in clip_triangle(triangle, case.clip) {
                for v in clipped.into_iter().flatten() {
                    let converted = v as f32;
                    result.conversion_error =
                        result.conversion_error.max((v - converted as f64).abs());
                    points.push(converted);
                }
            }
        }
        let indices: Vec<_> = (0..points.len() / 3).map(|i| i as u32).collect();
        result.submitted_triangles += indices.len() / 3;
        let start = result.rings.len();
        match mesh_outline_2d(&points, &indices, ProjectionAxis::Z, false) {
            Ok(outline) => {
                let range = [outline.axis_min as f64, outline.axis_max as f64];
                result.axis_range = Some(
                    result
                        .axis_range
                        .map_or(range, |old| [old[0].min(range[0]), old[1].max(range[1])]),
                );
                result.rings.extend(outline.contours.into_iter().map(|r| {
                    r.into_iter()
                        .map(|p| [p[0] as f64, p[1] as f64])
                        .collect::<Vec<_>>()
                }));
            }
            Err(NoOutline::Empty) => {}
            Err(NoOutline::OverBudget { .. }) => {
                // Refuse the whole probe, never return prior groups as a full success.
                result.status = ProbeStatus::OverBudget;
                result.rings.clear();
                result.groups.clear();
                result.axis_range = None;
                result.elapsed = started.elapsed();
                return result;
            }
        }
        result
            .groups
            .push((case.objects[object].clone(), start..result.rings.len()));
    }
    if !result.rings.is_empty() {
        result.status = ProbeStatus::Contours;
    }
    result.elapsed = started.elapsed();
    result
}

fn assert_footprint(case: &ProbeCase, result: &ProbeResult) {
    let expected = compare::spans(&case.expected);
    let actual = compare::spans(&result.rings);
    assert_eq!(result.status, ProbeStatus::Contours, "{}", case.id);
    assert!(
        compare::coverage(&expected, &actual, 1e-4) > 0.99999,
        "{} missing boundary: {result:?}",
        case.id
    );
    assert!(
        compare::coverage(&actual, &expected, 1e-4) > 0.99999,
        "{} unexpected boundary",
        case.id
    );
    assert!(
        (compare::filled_area(&case.expected) - compare::filled_area(&result.rings)).abs() < 1e-4,
        "{} fill area",
        case.id
    );
    assert_eq!(
        compare::topology(&case.expected),
        compare::topology(&result.rings)
    );
}

#[test]
fn reversed_winding_same_footprint() {
    let mut case = fixtures::l_shape();
    for tri in case.indices.as_chunks_mut::<3>().0 {
        tri.swap(0, 2);
    }
    assert_footprint(&case, &probe(&case));
}

#[test]
fn invalid_input_is_not_silently_skipped() {
    for variant in 0..8 {
        let mut case = fixtures::l_shape();
        match variant {
            0 => {
                case.positions.pop();
            }
            1 => {
                case.indices.pop();
            }
            2 => {
                case.positions[0] = f32::NAN;
            }
            3 => {
                case.indices[0] = 999;
            }
            4 => {
                case.placement.translation_metres[0] = f64::INFINITY;
            }
            5 => {
                case.external_origin[0] = f64::NAN;
            }
            6 => {
                case.placement.metres_per_unit = 0.;
            }
            _ => {
                case.positions.clear();
            }
        }
        assert_eq!(
            probe(&case).status,
            ProbeStatus::InvalidInput,
            "variant {variant}"
        );
    }
}

#[test]
fn empty_is_not_over_budget() {
    let mut case = fixtures::l_shape();
    case.indices.clear();
    assert_eq!(probe(&case).status, ProbeStatus::EmptyProjectedArea);
    case.positions = vec![0., 0., 0., 0., 0., 1., 0., 1., 0.];
    case.indices = vec![0, 1, 2];
    assert_eq!(probe(&case).status, ProbeStatus::EmptyProjectedArea);
}

#[test]
fn overlay_budget_is_reported() {
    let mut case = fixtures::l_shape();
    case.indices =
        [0, 1, 3].repeat(ifc_lite_geometry::projection_outline::MAX_OVERLAY_TRIANGLES + 1);
    assert_eq!(probe(&case).status, ProbeStatus::OverBudget);
}

#[test]
fn independent_shapes_and_hole_topology() {
    for case in [
        fixtures::box_case(),
        fixtures::cylinder(),
        fixtures::ring(),
        fixtures::gap(),
        fixtures::roof(),
    ] {
        assert_footprint(&case, &probe(&case));
    }
    let c = fixtures::ring();
    assert_eq!(compare::topology(&probe(&c).rings), (1, 1));
    assert_eq!(compare::filled_area(&c.expected), 12.);
}

#[test]
fn planar_retessellation_same_footprint() {
    let mut c = fixtures::rectangle("retessellated", 0., 4., 2.);
    c.positions.extend([2., 1., 0.]);
    c.indices = vec![0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4];
    assert_footprint(&c, &probe(&c));
}

#[test]
fn split_reordered_and_repeated_batches_preserve_occurrence_scope() {
    let mut c = fixtures::l_shape();
    c.batches = vec![
        ProbeBatch {
            triangles: 2..4,
            object: 0,
            attribution: 0,
        },
        ProbeBatch {
            triangles: 0..2,
            object: 0,
            attribution: 0,
        },
        ProbeBatch {
            triangles: 0..2,
            object: 0,
            attribution: 0,
        },
    ];
    let result = probe(&c);
    assert_footprint(&c, &result);
    assert_eq!(result.groups.len(), 1);
    c.objects
        .push(Identity::SnapshotLocal("second-occurrence".into()));
    c.batches.push(ProbeBatch {
        triangles: 0..4,
        object: 1,
        attribution: 0,
    });
    let result = probe(&c);
    assert_eq!(result.groups.len(), 2);
    assert_ne!(result.groups[0].0, result.groups[1].0);
    for (_, range) in &result.groups {
        assert_eq!(compare::topology(&result.rings[range.clone()]), (1, 0));
    }
    c.batches[1].attribution = 1;
    assert_eq!(probe(&c).status, ProbeStatus::Unsupported);
}

#[test]
fn units_placement_and_f64_rebasing() {
    let mut c = fixtures::l_shape();
    for p in &mut c.positions {
        *p *= 1000.;
    }
    c.placement.metres_per_unit = 0.001;
    c.placement.linear = [[0., -1., 0.], [1., 0., 0.], [0., 0., 1.]];
    c.external_origin = [1e9, 2e9, 3e9];
    c.placement.translation_metres = [1e9 + 10., 2e9 + 20., 3e9];
    c.expected = vec![vec![
        [10., 20.],
        [10., 24.],
        [9., 24.],
        [9., 21.],
        [7., 21.],
        [7., 20.],
    ]];
    let result = probe(&c);
    assert_footprint(&c, &result);
    assert!(result.conversion_error < 1e-6);
}

#[test]
fn slender_faces_record_filter_loss_without_relaxing_tolerance() {
    let keep = fixtures::slender(0.002);
    assert_footprint(&keep, &probe(&keep));
    let lost = fixtures::slender(0.0005);
    assert_eq!(probe(&lost).status, ProbeStatus::EmptyProjectedArea);
    assert!(compare::filled_area(&lost.expected) > 0.);
}

#[test]
fn sloped_body_crosses_depth_limit() {
    let mut c = fixtures::l_shape();
    c.positions = vec![0., 0., 0., 4., 0., 4., 0., 2., 0.];
    c.indices = vec![0, 1, 2];
    c.clip = Some([0., 2.]);
    c.expected = vec![vec![[0., 0.], [2., 0.], [2., 1.], [0., 2.]]];
    assert_footprint(&c, &probe(&c));
}

#[test]
fn tall_box_loses_projected_area_without_caps() {
    let mut c = fixtures::box_case();
    c.clip = Some([0., 2.]);
    assert_eq!(probe(&c).status, ProbeStatus::EmptyProjectedArea);
    assert_eq!(compare::filled_area(&c.expected), 8.);
}

#[test]
fn coplanar_limit_contact() {
    let mut c = fixtures::rectangle("coplanar", 0., 4., 2.);
    c.clip = Some([0., 2.]);
    assert_footprint(&c, &probe(&c));
}

#[test]
fn xy_axis_and_ring_closure() {
    let case = fixtures::l_shape();
    let result = probe(&case);
    let expected = compare::spans(&case.expected);
    let actual = compare::spans(&result.rings);
    assert!(
        compare::coverage(&expected, &actual, 1e-4) > 0.99999,
        "asymmetric XY footprint including closing edge must be covered"
    );
    assert_eq!(result.status, ProbeStatus::Contours);
}
