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
            tests: 134_217_728,
        }
    }
}
impl VisibilityLimits {
    fn for_frame(frame: &crate::input::ViewFrame) -> Self {
        let mut limits = Self::default();
        // Full-height desktop views can include every storey. Keep the
        // existing per-query, grid, reference and sample limits in force.
        if cfg!(target_pointer_width = "64") && frame.is_vertical() {
            limits.triangles = 2_097_152;
        }
        limits
    }
}

pub(super) fn visible(
    r: &ProjectionRequest<'_>,
    edges: Vec<RawSegment>,
) -> Result<visibility::VisibilityOutput, ProjectionFailure> {
    visible_with_limits(r, edges, VisibilityLimits::for_frame(&r.input.view.frame))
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

    let index = TriangleGrid::build(r, &edges, limits)?;
    let mut cursor = index.cursor();
    let mut output = Fragments::default();
    #[cfg(not(target_arch = "wasm32"))]
    parallel::project(r, &edges, &index, &mut cursor, &mut output)?;
    #[cfg(target_arch = "wasm32")]
    trace(r, &edges, &mut cursor, &mut output)?;
    Ok(visibility::VisibilityOutput {
        stage: StageOutput {
            segments: output.segments,
            diagnostics: vec![],
        },
        evaluation: VisibilityEvaluation::TriangleGrid(cursor.record),
    })
}

#[cfg(not(target_arch = "wasm32"))]
mod parallel;

#[derive(Default)]
struct Fragments {
    segments: Vec<RawSegment>,
    references: usize,
}

fn trace(
    r: &ProjectionRequest<'_>,
    edges: &[RawSegment],
    grid: &mut grid::Cursor<'_>,
    out: &mut Fragments,
) -> Result<(), ProjectionFailure> {
    let pixel = grid.record.sample_pixel_metres;
    let limits = grid.limits;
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
        let seen = |grid: &mut grid::Cursor<'_>, t: f64| -> Result<bool, ProjectionFailure> {
            let p = edges::at(edge.ends, t);
            Ok(!grid.is_hidden(r, p)?)
        };
        let mut was = seen(grid, 0.)?;
        let mut start = 0.;
        let mut prev = 0.;
        let mut emit = |a: f64, b: f64| -> Result<(), ProjectionFailure> {
            let ends = [edges::at(edge.ends, a), edges::at(edge.ends, b)];
            if length(ends) > r.input.options.tolerances.min_segment_metres {
                out.segments.try_reserve(1).map_err(|_| {
                    failure(r, "projection.resource_limit", "Fragment allocation failed")
                })?;
                out.references = out
                    .references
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
                out.segments.push(RawSegment { ends, contributors });
            }
            Ok(())
        };
        for k in 1..=n {
            let t = k as f64 / n as f64;
            let now = seen(grid, t)?;
            if now != was {
                let (mut lo, mut hi) = (prev, t);
                for _ in 0..8 {
                    if (hi - lo) * length(edge.ends) <= pixel / 256. {
                        break;
                    }
                    let mid = (lo + hi) * 0.5;
                    if seen(grid, mid)? == was {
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
    Ok(())
}
