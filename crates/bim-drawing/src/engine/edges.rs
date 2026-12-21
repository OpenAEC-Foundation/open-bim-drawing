// Suite/OCS scene-level welded adjacency, adapted to borrowed batches and f64.
// Modified 2026-12-01 for occurrence handling and direct attribution.
// Modified 2026-12-07 with opt-in object/declared-partition adjacency for V3.
// LGPL-3.0-or-later; see docs/provenance/first-floor-plan-slice.md.
use super::*;
pub(super) mod compact;
use std::collections::{BTreeMap, BTreeSet};
pub(crate) fn at([a, b]: [[f64; 3]; 2], t: f64) -> [f64; 3] {
    std::array::from_fn(|k| a[k] + t * (b[k] - a[k]))
}
pub(crate) fn clip([a, b]: [[f64; 3]; 2], depth: f64) -> Option<[[f64; 3]; 2]> {
    let (mut lo, mut hi) = (0f64, 1f64);
    let dz = b[2] - a[2];
    if dz != 0. {
        let (u, v) = (-a[2] / dz, (depth - a[2]) / dz);
        lo = lo.max(u.min(v));
        hi = hi.min(u.max(v));
    } else if a[2] < 0. || a[2] > depth {
        return None;
    }
    (lo < hi).then(|| [at([a, b], lo), at([a, b], hi)])
}
struct Face {
    c: [[f64; 3]; 3],
    batches: Vec<usize>,
    scope: AdjacencyScope,
}
type AdjacencyScope = Option<(usize, Option<usize>)>;
struct Edge {
    ends: [[f64; 3]; 2],
    normal: [f64; 3],
    faces: usize,
    sharp: bool,
    silhouette: bool,
    collision: bool,
    first_direction: bool,
    ambiguous_winding: bool,
    batches: Vec<usize>,
}
pub(crate) fn feature_edges(
    r: &ProjectionRequest<'_>,
    tables: &mut source::SourceTables,
) -> Result<StageOutput, ProjectionFailure> {
    feature_edges_with_scope(r, tables, false)
}
pub(crate) fn feature_edges_with_scope(
    r: &ProjectionRequest<'_>,
    tables: &mut source::SourceTables,
    per_object: bool,
) -> Result<StageOutput, ProjectionFailure> {
    feature_edges_policy(r, tables, per_object, false).map(|p| p.0)
}
pub(super) fn feature_edges_policy(
    r: &ProjectionRequest<'_>,
    tables: &mut source::SourceTables,
    per_object: bool,
    current: bool,
) -> Result<(StageOutput, BTreeSet<usize>), ProjectionFailure> {
    let mut findings = Findings::default();
    let mut invalid_edges = BTreeSet::new();
    let mut occurrences = BTreeMap::new();
    for i in 0..r.input.scene.batch_count() {
        let b = r.input.scene.batch(BatchHandle(i)).unwrap();
        if !b.participation.project {
            continue;
        }
        let placement: Vec<_> = std::iter::once(b.placement.metres_per_unit)
            .chain(b.placement.linear.into_iter().flatten())
            .chain(b.placement.translation_metres)
            .map(|v| if v == 0. { 0 } else { v.to_bits() })
            .collect();
        let mesh = r.input.scene.mesh(b.mesh).unwrap();
        let scope = per_object.then(|| {
            (
                b.object.0,
                r.input.scene.adjacency_group(BatchHandle(i)).map(|g| g.0),
            )
        });
        for t in b.triangles.clone() {
            let f = occurrences
                .entry((scope, b.object.0, b.mesh.0, t, placement.clone()))
                .or_insert_with(|| Face {
                    c: cut::triangle(r, &b, &mesh, t),
                    batches: vec![],
                    scope,
                });
            f.batches.push(i);
        }
    }
    let key = vertex_key(r);
    let mut map: BTreeMap<(AdjacencyScope, [i64; 3], [i64; 3]), Edge> = BTreeMap::new();
    let mut diagnostics = vec![];
    for Face { c, batches, scope } in occurrences.into_values() {
        let Some((n, len)) = face_normal(r, c)? else {
            continue;
        };
        if len <= 1e-12 {
            if current {
                for k in 0..3 {
                    let (a, b) = (key(c[k]), key(c[(k + 1) % 3]));
                    let (a, b) = if a <= b { (a, b) } else { (b, a) };
                    invalid_edges.insert((scope, a, b));
                }
            }
            if current {
                if let Some((object, _)) = scope {
                    findings.incomplete.insert(object);
                }
            }
            diagnostics.push(Diagnostic {
                code: "derivation.degenerate_triangle".into(),
                message: "Degenerate triangle excluded".into(),
                severity: Severity::Warning,
                stage: DiagnosticStage::Derivation,
                target: DiagnosticTarget::InputBatch(batches[0]),
            });
            continue;
        }
        let n = n.map(|x| x / len);
        for k in 0..3 {
            let (a, b) = (c[k], c[(k + 1) % 3]);
            let (ka, kb) = (key(a), key(b));
            let id = if ka <= kb { (ka, kb) } else { (kb, ka) };
            let e = map
                .entry((scope, id.0, id.1))
                .or_insert_with(|| Edge::new([a, b], n, ka == kb, ka <= kb));
            e.add(
                [a, b],
                n,
                ka <= kb,
                current,
                r.input.options.tolerances.crease_angle_radians.cos(),
            );
            e.batches.extend(&batches);
        }
    }
    let mut segments = vec![];
    for ((scope, ka, kb), e) in map {
        if let Some((ends, kind)) = findings.classify(
            r,
            tables,
            scope,
            &e,
            invalid_edges.contains(&(scope, ka, kb)),
            current,
        ) {
            segments.push(attributed(r, tables, ends, kind, e.batches));
        }
    }
    finish(tables, segments, diagnostics, findings)
}

type Triangle = [[f64; 3]; 3];
type Endpoints = [[f64; 3]; 2];
type VertexKey = [i64; 3];

fn vertex_key(r: &ProjectionRequest<'_>) -> impl Fn([f64; 3]) -> VertexKey {
    let snap = r.input.options.tolerances.edge_snap_metres;
    // Keep the grid anchored in the external frame while using local magnitudes.
    // A common integer grid offset is irrelevant to adjacency. Half-up ties
    // commute with that offset, unlike rounding relative to the moving camera.
    let scene_origin = r.input.scene.frame().origin_metres;
    let view_origin = r.input.view.frame.origin_metres;
    let frame = r.input.view.frame.clone();
    let vertical = frame.is_vertical();
    let phase = std::array::from_fn::<_, 3, _>(|k| {
        ((scene_origin[k] % snap) / snap + (view_origin[k] % snap) / snap).rem_euclid(1.)
    });
    move |p: [f64; 3]| {
        let delta = if vertical {
            // Recover scene deltas to keep weld keys independent of view rotation.
            [
                p[0] * frame.right[0] + p[2] * frame.forward[0],
                p[0] * frame.right[1] + p[2] * frame.forward[1],
                p[1],
            ]
        } else {
            [p[0], p[1], -p[2]]
        };
        std::array::from_fn(|k| (delta[k] / snap + phase[k] + 0.5).floor() as i64)
    }
}

fn face_normal(
    r: &ProjectionRequest<'_>,
    c: Triangle,
) -> Result<Option<([f64; 3], f64)>, ProjectionFailure> {
    let lo = c.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
    let hi = c.iter().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
    if hi < 0. || lo > r.input.view.depth_metres {
        return Ok(None);
    }
    let u = std::array::from_fn::<_, 3, _>(|k| c[1][k] - c[0][k]);
    let v = std::array::from_fn::<_, 3, _>(|k| c[2][k] - c[0][k]);
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = n.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !len.is_finite() {
        return Err(failure(
            r,
            "input.nonfinite_geometry",
            "Normal calculation overflow",
        ));
    }

    Ok(Some((n, len)))
}

impl Edge {
    fn new([a, b]: Endpoints, n: [f64; 3], collision: bool, first_direction: bool) -> Self {
        Edge {
            ends: [a, b],
            normal: n,
            faces: 0,
            sharp: false,
            silhouette: false,
            collision,
            first_direction,
            ambiguous_winding: false,
            batches: vec![],
        }
    }
    fn add(&mut self, [a, b]: Endpoints, n: [f64; 3], forward: bool, current: bool, crease: f64) {
        if self.faces > 0 && self.first_direction == forward {
            self.ambiguous_winding = true;
        }
        if current && self.faces > 0 {
            let other = if self.first_direction == forward {
                [a, b]
            } else {
                [b, a]
            };
            self.collision |=
                (0..2).any(|i| (0..3).any(|k| (self.ends[i][k] - other[i][k]).abs() > 1e-10));
            let facing = |v: f64| {
                if v > 1e-10 {
                    1
                } else if v < -1e-10 {
                    -1
                } else {
                    0
                }
            };
            self.silhouette |= facing(self.normal[2]) != facing(n[2]);
        }
        self.faces += 1;
        self.sharp |= (0..3).map(|k| self.normal[k] * n[k]).sum::<f64>() < crease;
    }
}

#[derive(Default)]
struct Findings {
    incomplete: BTreeSet<usize>,
    diagnostics: Vec<Diagnostic>,
}
impl Findings {
    fn classify(
        &mut self,
        r: &ProjectionRequest<'_>,
        tables: &source::SourceTables,
        scope: AdjacencyScope,
        e: &Edge,
        invalid: bool,
        current: bool,
    ) -> Option<(Endpoints, DerivationKind)> {
        if e.faces > 2 || e.ambiguous_winding {
            self.diagnostics.push(Diagnostic {
                code: "derivation.ambiguous_topology".into(),
                message: if e.faces > 2 {
                    "More than two incident faces; legacy face-count policy applied"
                } else {
                    "Shared edge has same-direction incident faces; legacy crease policy applied"
                }
                .into(),
                severity: Severity::Warning,
                stage: DiagnosticStage::Derivation,
                target: match scope {
                    Some((object, _)) => {
                        let object = &tables.objects[object];
                        DiagnosticTarget::Object(ObjectKey {
                            source: tables.sources[object.source.0].identity.clone(),
                            identity: object.identity.clone(),
                        })
                    }
                    None => DiagnosticTarget::Global,
                },
            });
        }
        let reliable = e.faces <= 2 && !e.ambiguous_winding && !e.collision && !invalid;
        if current && !reliable {
            if let Some((object, _)) = scope {
                self.incomplete.insert(object);
            }
        }
        let silhouette = current && reliable && e.faces == 2 && e.silhouette;
        if e.faces != 1 && !e.sharp && !silhouette {
            return None;
        }
        let ends = clip(e.ends, r.input.view.depth_metres)?;
        if length(ends) <= r.input.options.tolerances.min_segment_metres {
            return None;
        }
        let kind = if e.faces == 1 {
            DerivationKind::BoundaryEdge
        } else if e.sharp {
            DerivationKind::CreaseEdge
        } else {
            DerivationKind::SilhouetteEdge
        };

        Some((ends, kind))
    }
}

fn attributed(
    r: &ProjectionRequest<'_>,
    tables: &mut source::SourceTables,
    ends: Endpoints,
    kind: DerivationKind,
    batches: Vec<usize>,
) -> RawSegment {
    let mut contributors: Vec<_> = batches
        .into_iter()
        .map(|i| tables.attribution(&r.input.scene.batch(BatchHandle(i)).unwrap(), kind))
        .collect();
    contributors.sort_by_key(|i| i.0);
    contributors.dedup();
    RawSegment { ends, contributors }
}

fn finish(
    tables: &source::SourceTables,
    segments: Vec<RawSegment>,
    mut diagnostics: Vec<Diagnostic>,
    findings: Findings,
) -> Result<(StageOutput, BTreeSet<usize>), ProjectionFailure> {
    diagnostics.extend(findings.diagnostics);
    let incomplete = findings.incomplete;
    for &object in &incomplete {
        let o = &tables.objects[object];
        diagnostics.push(Diagnostic {
            code: "derivation.silhouette_incomplete".into(),
            message: "Ambiguous mesh topology prevents complete silhouette classification".into(),
            severity: Severity::Warning,
            stage: DiagnosticStage::Derivation,
            target: DiagnosticTarget::Object(ObjectKey {
                source: tables.sources[o.source.0].identity.clone(),
                identity: o.identity.clone(),
            }),
        });
    }
    Ok((
        StageOutput {
            segments,
            diagnostics,
        },
        incomplete,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shallow_depth_crossing_is_order_independent() {
        let a = [0., 0., -4e-10];
        let b = [1., 0., 4e-10];
        let expected = [[0.5, 0., 0.], b];
        assert_eq!(clip([a, b], 2.).unwrap(), expected);
        assert_eq!(clip([b, a], 2.).unwrap(), [expected[1], expected[0]]);
    }
}
