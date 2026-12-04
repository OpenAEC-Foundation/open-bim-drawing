use super::*;
pub(super) fn build_catalogue(
    r: &ProjectionRequest<'_>,
    scope: GroupScope,
    mode: OutlineInputMode,
    limits: &ProbeLimits,
) -> Result<SurfaceCatalogue, ProbeFailure> {
    bim_drawing::validate_request(r).map_err(|_| ProbeFailure::InvalidInput)?;
    let scene = r.input.scene;
    let object = scene
        .object(scope.object)
        .ok_or(ProbeFailure::InvalidInput)?;
    if object.source != scope.source || scope.batches.is_empty() {
        return Err(ProbeFailure::InvalidInput);
    }
    let source = scene
        .source(scope.source)
        .ok_or(ProbeFailure::InvalidInput)?;
    let first = scene
        .batch(scope.batches[0])
        .ok_or(ProbeFailure::InvalidInput)?;
    let f = scene.frame();
    let mut c = SurfaceCatalogue {
        triangles: vec![],
        helper: vec![],
        frame: SceneFrame {
            coordinate_system: f.coordinate_system.into(),
            origin_metres: f.origin_metres,
        },
        source: SourceSnapshot {
            identity: source.identity.into(),
            revision: source.revision.into(),
        },
        object: object.identity.into(),
        scope: scope.clone(),
        depth: r.input.view.depth_metres,
        conversion: 0.,
        mode,
    };
    let mut seen = BTreeMap::<Vec<u64>, usize>::new();
    for batch in &scope.batches {
        let b = scene.batch(*batch).ok_or(ProbeFailure::InvalidInput)?;
        if b.object != scope.object {
            return Err(ProbeFailure::InvalidInput);
        }
        if !b.participation.project
            || b.part != first.part
            || b.material != first.material
            || (
                b.presentation.tone,
                b.presentation.cut_style,
                b.presentation.projected_style,
            ) != (
                first.presentation.tone,
                first.presentation.cut_style,
                first.presentation.projected_style,
            )
            || (b.participation.cut, b.participation.occlude)
                != (first.participation.cut, first.participation.occlude)
        {
            return Err(ProbeFailure::Unsupported);
        }
        let mesh = scene.mesh(b.mesh).ok_or(ProbeFailure::InvalidInput)?;
        for ordinal in b.triangles.clone() {
            let mut key = vec![b.mesh.0 as u64, ordinal as u64];
            key.extend(
                std::iter::once(b.placement.metres_per_unit)
                    .chain(b.placement.linear.into_iter().flatten())
                    .chain(b.placement.translation_metres)
                    .map(|v| if v == 0. { 0 } else { v.to_bits() }),
            );
            if let Some(&i) = seen.get(&key) {
                if !c.triangles[i].origin.declarations.contains(batch) {
                    c.triangles[i].origin.declarations.push(*batch);
                }
                continue;
            }
            if c.triangles.len() >= limits.triangles {
                return Err(ProbeFailure::ResourceLimit);
            }
            let points = std::array::from_fn(|i| {
                let index = mesh.indices[3 * ordinal + i] as usize;
                let raw: P3 = std::array::from_fn(|k| match mesh.positions {
                    PositionBuffer::F32(p) => p[3 * index + k] as f64,
                    PositionBuffer::F64(p) => p[3 * index + k],
                });
                let scene_point: P3 = std::array::from_fn(|k| {
                    b.placement.translation_metres[k] - r.input.view.frame.origin_metres[k]
                        + (0..3)
                            .map(|j| {
                                b.placement.linear[k][j] * raw[j] * b.placement.metres_per_unit
                            })
                            .sum::<f64>()
                });
                [scene_point[0], scene_point[1], -scene_point[2]]
            });
            let parent = c.triangles.len();
            seen.insert(key, parent);
            c.triangles.push(SurfaceTriangle {
                points,
                origin: TriangleRef {
                    mesh: b.mesh,
                    ordinal,
                    placement: b.placement.clone(),
                    declarations: vec![*batch],
                },
            });
            for h in clipped(points, parent, mode, c.depth) {
                for v in h.points.iter().flatten() {
                    let f = *v as f32;
                    if !f.is_finite() {
                        return Err(ProbeFailure::NumericallyUnresolved);
                    }
                    c.conversion = c.conversion.max((f as f64 - *v).abs());
                }
                c.helper.push(h);
            }
        }
    }
    Ok(c)
}

fn clipped(
    points: [P3; 3],
    parent: usize,
    mode: OutlineInputMode,
    depth: f64,
) -> Vec<HelperTriangle> {
    let mut polygon: Vec<_> = (0..3)
        .map(|i| {
            (
                points[i],
                std::array::from_fn::<_, 3, _>(|k| if i == k { 1. } else { 0. }),
            )
        })
        .collect();
    if mode == OutlineInputMode::ClippedShell {
        for (limit, above) in [(0., true), (depth, false)] {
            let mut next = vec![];
            for i in 0..polygon.len() {
                let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
                let inside = |p: P3| if above { p[2] >= limit } else { p[2] <= limit };
                if inside(a.0) {
                    next.push(a);
                }
                if inside(a.0) != inside(b.0) {
                    let t = (limit - a.0[2]) / (b.0[2] - a.0[2]);
                    next.push((
                        std::array::from_fn(|k| a.0[k] + t * (b.0[k] - a.0[k])),
                        std::array::from_fn(|k| a.1[k] + t * (b.1[k] - a.1[k])),
                    ));
                }
            }
            polygon = next;
        }
    }
    (1..polygon.len().saturating_sub(1))
        .map(|i| HelperTriangle {
            points: [polygon[0].0, polygon[i].0, polygon[i + 1].0],
            weights: [polygon[0].1, polygon[i].1, polygon[i + 1].1],
            parent,
        })
        .collect()
}
