//! Ordered parallel tracing for large native plans. The last occluder is a
//! traversal hint, but changing it can change counters and numerical failures.
//! Never publish an independently traced suffix until its entry state agrees.
use super::*;
use grid::Cursor;
use rayon::prelude::*;

const CHUNK: usize = 512;
pub(super) const WINDOW: usize = 48 * CHUNK;
const STEP: usize = 8;

#[derive(Default, Clone, Copy)]
struct Checkpoint {
    last: Option<usize>,
    queries: usize,
    tests: usize,
    checks: usize,
    references: usize,
    lines: usize,
}
impl Checkpoint {
    fn at(c: &Cursor<'_>, out: &Fragments) -> Self {
        Self {
            last: c.last_occluder,
            queries: c.record.point_queries,
            tests: c.record.triangle_tests,
            checks: c.work_checks,
            references: out.references,
            lines: out.segments.len(),
        }
    }
}
struct Block {
    end: Checkpoint,
    steps: Vec<Checkpoint>,
    output: Fragments,
}

// A failed speculative trace (including a depleted local share) is retried
// in order with the real hint and remaining request budget.
fn speculate(
    r: &ProjectionRequest<'_>,
    edges: &[RawSegment],
    index: &TriangleGrid,
    limits: VisibilityLimits,
) -> Block {
    let mut local = index.cursor();
    local.limits = limits;
    let mut output = Fragments::default();
    let mut steps: Vec<Checkpoint> = Vec::with_capacity(CHUNK / STEP);
    for slice in edges.chunks(STEP) {
        if trace(r, slice, &mut local, &mut output).is_err() {
            // Only the unfinished step is unusable. Keep every earlier
            // checkpoint, including when a worker reaches its local share.
            let done = steps.last().copied().unwrap_or_default();
            output.segments.truncate(done.lines);
            output.references = done.references;
            break;
        }
        steps.push(Checkpoint::at(&local, &output));
    }
    Block {
        end: Checkpoint::at(&local, &output),
        steps,
        output,
    }
}

pub(super) fn project(
    r: &ProjectionRequest<'_>,
    edges: &[RawSegment],
    index: &TriangleGrid,
    cursor: &mut Cursor<'_>,
    out: &mut Fragments,
) -> Result<(), ProjectionFailure> {
    for window in edges.chunks(WINDOW) {
        let count = window.len().div_ceil(CHUNK);
        let mut share = cursor.limits;
        // Reserve half for serial corrections. No worker can spend another
        // worker's share, even when a single edge crosses many dense tiles.
        share.queries = (share.queries - cursor.record.point_queries) / (2 * count);
        share.tests = (share.tests - cursor.work_checks) / (2 * count);
        share.references = (share.references - out.references) / (2 * count);
        if count < 2
            || share.queries < CHUNK * 8
            || share.tests < CHUNK * 32
            || share.references < CHUNK
        {
            trace(r, window, cursor, out)?;
            continue;
        }
        let blocks: Vec<_> = window
            .par_chunks(CHUNK)
            .map(|part| speculate(r, part, index, share))
            .collect();
        // Debit actual work before replay. Only committed samples enter the
        // public record. The cost of discarded probes remains charged.
        for b in &blocks {
            cursor.limits.queries -= b.end.queries;
            cursor.limits.tests -= b.end.checks;
            cursor.limits.references -= b.end.references;
        }
        for (part, b) in window.chunks(CHUNK).zip(blocks) {
            let Some(&end) = b.steps.last() else {
                trace(r, part, cursor, out)?;
                continue;
            };
            let mut prefix = Checkpoint::default();
            for (slice, &step) in part.chunks(STEP).zip(&b.steps) {
                if cursor.last_occluder == prefix.last {
                    break;
                }
                trace(r, slice, cursor, out)?;
                prefix = step;
            }
            let queries = end.queries - prefix.queries;
            let checks = end.checks - prefix.checks;
            cursor.limits.queries += queries;
            cursor.limits.tests += checks;
            cursor.limits.references += end.references;
            cursor.record.point_queries += queries;
            cursor.record.triangle_tests += end.tests - prefix.tests;
            cursor.work_checks += checks;
            out.references += end.references - prefix.references;
            out.segments
                .try_reserve(end.lines - prefix.lines)
                .map_err(|_| {
                    failure(r, "projection.resource_limit", "Fragment allocation failed")
                })?;
            out.segments
                .extend(b.output.segments.into_iter().skip(prefix.lines));
            if prefix.queries < end.queries {
                cursor.last_occluder = end.last;
            }
            let completed = (b.steps.len() * STEP).min(part.len());
            trace(r, &part[completed..], cursor, out)?;
        }
    }
    Ok(())
}
