//! Same-point visibility; frozen raster routes remain separate.
mod grid;
#[cfg(test)]
mod tests;
use super::*;
use grid::TriangleGrid;

#[derive(Clone, Copy)]
struct VisibilityLimits {
    cells: usize,
    line_steps: usize,
    triangles: usize,
    references: usize,
    queries: usize,
    tests: usize,
}
impl Default for VisibilityLimits {
    fn default() -> Self {
        Self {
            cells: 16_777_216,
            line_steps: 16_777_216,
            triangles: 1_048_576,
            references: 16_777_216,
            queries: 16_777_216,
            tests: 67_108_864,
        }
    }
}
pub(super) fn visible(
    r: &ProjectionRequest<'_>,
    edges: Vec<RawSegment>,
) -> Result<visibility::VisibilityOutput, ProjectionFailure> {
    visible_with_limits(r, edges, VisibilityLimits::default())
}
fn visible_with_limits(
    r: &ProjectionRequest<'_>,
    edges: Vec<RawSegment>,
    limits: VisibilityLimits,
) -> Result<visibility::VisibilityOutput, ProjectionFailure> {
    if edges.is_empty() {
        return Ok(visibility::VisibilityOutput {
            stage: StageOutput {
                segments: vec![],
                diagnostics: vec![],
            },
            evaluation: VisibilityEvaluation::NotNeeded,
        });
    }
    let mut grid = TriangleGrid::build(r, &edges, limits)?;
    let pixel = grid.record().sample_pixel_metres;
    let bias = grid.record().depth_bias_metres;
    let mut segments = Vec::new();
    let mut contributor_references = 0usize;
    for edge in edges {
        let n = (length(edge.ends) / pixel * 1.5).ceil().max(1.);
        if !n.is_finite() || n > limits.line_steps as f64 {
            return Err(failure(
                r,
                "projection.resource_limit",
                "Candidate sample steps exceed limit",
            ));
        }
        let n = n as usize;
        let seen = |grid: &mut TriangleGrid, t: f64| -> Result<bool, ProjectionFailure> {
            let p = edges::at(edge.ends, t);
            Ok(grid
                .nearest_depth(r, [p[0], p[1]])?
                .is_none_or(|z| p[2] <= z + bias))
        };
        let mut was = seen(&mut grid, 0.)?;
        let mut start = 0.;
        let mut prev = 0.;
        let mut emit = |a: f64, b: f64| -> Result<(), ProjectionFailure> {
            let ends = [edges::at(edge.ends, a), edges::at(edge.ends, b)];
            if length(ends) > r.input.options.tolerances.min_segment_metres {
                segments.try_reserve(1).map_err(|_| {
                    failure(r, "projection.resource_limit", "Fragment allocation failed")
                })?;
                contributor_references = contributor_references
                    .checked_add(edge.contributors.len())
                    .filter(|n| *n <= limits.references)
                    .ok_or_else(|| {
                        failure(
                            r,
                            "projection.resource_limit",
                            "Fragment contributor references exceed limit",
                        )
                    })?;
                let mut contributors = Vec::new();
                contributors
                    .try_reserve_exact(edge.contributors.len())
                    .map_err(|_| {
                        failure(
                            r,
                            "projection.resource_limit",
                            "Contributor allocation failed",
                        )
                    })?;
                contributors.extend_from_slice(&edge.contributors);
                segments.push(RawSegment { ends, contributors });
            }
            Ok(())
        };
        for k in 1..=n {
            let t = k as f64 / n as f64;
            let now = seen(&mut grid, t)?;
            if now != was {
                let (mut lo, mut hi) = (prev, t);
                for _ in 0..8 {
                    if (hi - lo) * length(edge.ends) <= pixel / 256. {
                        break;
                    }
                    let mid = (lo + hi) * 0.5;
                    if seen(&mut grid, mid)? == was {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                if was {
                    emit(start, lo)?;
                } else {
                    start = hi;
                }
                was = now;
            }
            prev = t;
        }
        if was {
            emit(start, 1.)?;
        }
    }
    Ok(visibility::VisibilityOutput {
        stage: StageOutput {
            segments,
            diagnostics: vec![],
        },
        evaluation: VisibilityEvaluation::TriangleGrid(grid.record()),
    })
}
