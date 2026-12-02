use super::*;
pub(crate) struct ConsolidationOutput {
    pub segments: Vec<DrawingSegment>,
    pub diagnostics: Vec<Diagnostic>,
}
pub(crate) fn consolidate(
    r: &ProjectionRequest<'_>,
    cut: Vec<RawSegment>,
    projected: Vec<RawSegment>,
    tables: &source::SourceTables,
) -> Result<ConsolidationOutput, ProjectionFailure> {
    struct Group {
        direction: [f64; 2],
        normal: [f64; 2],
        anchor: [f64; 2],
        spans: Vec<(f64, f64, AttributionIndex)>,
    }
    let mut segments = vec![];
    let mut diagnostics = vec![];
    for (role, raw) in [
        (ProjectionRole::Cut, cut),
        (ProjectionRole::Projected, projected),
    ] {
        let mut groups = std::collections::BTreeMap::<[i64; 3], Vec<Group>>::new();
        for s in raw {
            let [a, b] = s.ends;
            let len = length(s.ends);
            if !len.is_finite() {
                return Err(failure(
                    r,
                    "projection.resource_limit",
                    "Segment extent exceeds finite arithmetic",
                ));
            }
            if len <= r.input.options.tolerances.min_segment_metres {
                continue;
            }
            let mut d = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
            if d[0] < 0. || (d[0] == 0. && d[1] < 0.) {
                d = d.map(|v| -v);
            }
            let n = [-d[1], d[0]];
            let offset = n[0] * a[0] + n[1] * a[1];
            if !offset.is_finite() {
                return Err(failure(
                    r,
                    "projection.resource_limit",
                    "Line offset exceeds finite arithmetic",
                ));
            }
            let key = [
                (d[0] * 1e10).round() as i64,
                (d[1] * 1e10).round() as i64,
                (offset / r.input.options.tolerances.edge_snap_metres).round() as i64,
            ];
            // A rounded bin locates candidates; it does not prove coincidence.
            let candidates = groups.entry(key).or_default();
            let matched = candidates.iter().position(|g| {
                [a, b].iter().all(|p| {
                    let distance =
                        (p[0] - g.anchor[0]) * g.normal[0] + (p[1] - g.anchor[1]) * g.normal[1];
                    distance.abs() <= r.input.options.tolerances.edge_snap_metres
                })
            });
            let index = matched.unwrap_or_else(|| {
                candidates.push(Group {
                    direction: d,
                    normal: n,
                    anchor: [a[0], a[1]],
                    spans: vec![],
                });
                candidates.len() - 1
            });
            let g = &mut candidates[index];
            let u = g.direction[0] * (a[0] - g.anchor[0]) + g.direction[1] * (a[1] - g.anchor[1]);
            let v = g.direction[0] * (b[0] - g.anchor[0]) + g.direction[1] * (b[1] - g.anchor[1]);
            if !u.is_finite() || !v.is_finite() {
                return Err(failure(
                    r,
                    "projection.resource_limit",
                    "Line parameters exceed finite arithmetic",
                ));
            }
            for c in s.contributors {
                g.spans.push((u.min(v), u.max(v), c));
            }
        }
        for g in groups.into_values().flatten() {
            for (u, v, contributors) in atomize(g.spans) {
                let p = |t: f64| {
                    [
                        g.anchor[0] + g.direction[0] * t,
                        g.anchor[1] + g.direction[1] * t,
                    ]
                };
                let presentation = &tables.attributions[contributors[0].0].presentation;
                if contributors
                    .iter()
                    .any(|a| tables.attributions[a.0].presentation != *presentation)
                {
                    diagnostics.push(Diagnostic {
                        code: "presentation.conflict".into(),
                        message: "Coincident contributions have different presentations".into(),
                        severity: Severity::Warning,
                        stage: DiagnosticStage::Consolidation,
                        target: DiagnosticTarget::Segment(SegmentIndex(segments.len())),
                    });
                }
                segments.push(DrawingSegment {
                    ends_metres: [p(u), p(v)],
                    role,
                    contributors,
                });
            }
        }
    }
    Ok(ConsolidationOutput {
        segments,
        diagnostics,
    })
}
fn atomize(spans: Vec<(f64, f64, AttributionIndex)>) -> Vec<(f64, f64, Vec<AttributionIndex>)> {
    let mut events = vec![];
    for (a, b, c) in spans {
        events.push((a, c, 1i64));
        events.push((b, c, -1));
    }
    events.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut active = std::collections::BTreeMap::<usize, i64>::new();
    let mut out: Vec<(f64, f64, Vec<AttributionIndex>)> = vec![];
    let mut i = 0;
    while i < events.len() {
        let x = events[i].0;
        while i < events.len() && events[i].0 == x {
            let (_, c, delta) = events[i];
            let count = active.entry(c.0).or_default();
            *count += delta;
            if *count == 0 {
                active.remove(&c.0);
            }
            i += 1;
        }
        if i == events.len() || active.is_empty() {
            continue;
        }
        let end = events[i].0;
        let contributors: Vec<_> = active.keys().map(|k| AttributionIndex(*k)).collect();
        if let Some(last) = out.last_mut() {
            if last.1 == x && last.2 == contributors {
                last.1 = end;
                continue;
            }
        }
        out.push((x, end, contributors));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_attribution_atom_is_not_erased() {
        // Test the interval operation directly, before any geometric length filtering.
        let spans = vec![
            (0., 1., AttributionIndex(0)),
            (0.5, 2., AttributionIndex(1)),
            (0.50005, 2.5, AttributionIndex(2)),
        ];
        let atoms = atomize(spans);
        assert!(atoms.iter().any(|(a, b, c)| *a == 0.5
            && *b == 0.50005
            && *c == vec![AttributionIndex(0), AttributionIndex(1)]));
    }
}
