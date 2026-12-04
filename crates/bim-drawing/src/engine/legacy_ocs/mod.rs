//! Frozen legacy OCS semantics, including f32 arithmetic and line subdivision.
//! This profile exists for persisted v1 XREF identity, not for new drawings.
mod kernel;
use super::{finish, source};
use crate::{input::*, output::*, validate::failure};
use std::collections::BTreeMap;

struct Mesh<'a> {
    source: usize,
    positions: &'a [f32],
    indices: &'a [u32],
}
impl Mesh<'_> {
    fn triangles(&self) -> impl Iterator<Item = [[f32; 3]; 3]> + '_ {
        self.indices.as_chunks::<3>().0.iter().map(|indices| {
            std::array::from_fn(|k| {
                let i = indices[k] as usize * 3;
                [
                    self.positions[i],
                    self.positions[i + 1],
                    self.positions[i + 2],
                ]
            })
        })
    }
}

pub(crate) fn project(r: &ProjectionRequest<'_>) -> ProjectionResult {
    let s = r.input.scene;
    let v = r.input.view;
    let o = r.input.options;
    let unsupported = || {
        failure(r, "legacy.unsupported_request", "OCS v1 requires original f32 geometry, identity placements, full participation and fixed 20-degree/2048-pixel settings")
    };
    if v.frame.origin_metres[..2] != [0., 0.]
        || o.tolerances.edge_snap_metres != 1e-4
        || o.tolerances.min_segment_metres != 1e-4
        || o.tolerances.crease_angle_radians != 20f64.to_radians()
        || o.visibility.long_side_pixels != 2048
        || o.visibility.min_pixel_metres != 1e-4
        || o.visibility.absolute_bias_metres != 0.02
        || o.visibility.pixel_bias != 4.
    {
        return Err(unsupported());
    }
    let high = v.frame.origin_metres[2] as f32;
    let low = (v.frame.origin_metres[2] - v.depth_metres) as f32;
    if !high.is_finite() || !low.is_finite() || low >= high || !(high - low).is_finite() {
        return Err(unsupported());
    }
    let mut meshes = Vec::with_capacity(s.batch_count());
    let mut tables = source::build_tables(s);
    let mut cut_sources = Vec::new();
    let mut edge_sources = Vec::new();
    let mut ranges = Vec::with_capacity(s.batch_count());
    for i in 0..s.batch_count() {
        let b = s.batch(BatchHandle(i)).unwrap();
        let m = s.mesh(b.mesh).unwrap();
        let PositionBuffer::F32(positions) = m.positions else {
            return Err(unsupported());
        };
        if b.placement.metres_per_unit != 1.
            || b.placement.linear != [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]
            || b.placement.translation_metres != [0.; 3]
            || !(b.participation.cut && b.participation.project && b.participation.occlude)
            || b.part.is_some()
            || b.material.is_some()
            || b.seam_group.is_some()
            || b.presentation.tone != Tone::Normal
            || b.presentation.cut_style.is_some()
            || b.presentation.projected_style.is_some()
        {
            return Err(unsupported());
        }
        if !b.triangles.is_empty() {
            ranges.push((b.mesh.0, b.object.0, b.triangles.start, b.triangles.end));
        }
        // Labels do not participate in geometry hashing. Batch labels retain the
        // exact mesh order while allowing multiple batches belonging to one object.
        meshes.push(Mesh {
            source: i,
            positions,
            indices: &m.indices[3 * b.triangles.start..3 * b.triangles.end],
        });
        cut_sources.push(tables.attribution(&b, DerivationKind::CutIntersection));
        edge_sources.push(tables.attribution(&b, DerivationKind::LegacyFeatureEdge));
    }
    ranges.sort_unstable();
    if ranges
        .windows(2)
        .any(|w| w[0].0 == w[1].0 && w[0].1 == w[1].1 && w[0].3 > w[1].2)
    {
        return Err(failure(
            r,
            "legacy.overlapping_batches",
            "OCS v1 cannot count a repeated triangle of the same mesh occurrence twice",
        ));
    }
    let mut visibility = VisibilityEvaluation::NotNeeded;
    let [cut, projected] = kernel::plan_at(&meshes, low, high, &mut visibility);
    // Original OCS CAD endpoint deduplication: cut first, no collinear merging.
    // Preserve insertion order too: snapshot-local XREF handles use line ordinals.
    let mut seen = BTreeMap::new();
    let mut segments: Vec<DrawingSegment> = Vec::new();
    for (lines, role, sources) in [
        (cut, ProjectionRole::Cut, cut_sources),
        (projected, ProjectionRole::Projected, edge_sources),
    ] {
        for line in lines {
            let ends = line.points.map(|p| p.map(f64::from));
            let mut key = ends.map(|p| p.map(|x| (x * 1e6).round() as i64));
            key.sort();
            if key[0] == key[1] {
                continue;
            }
            let index = *seen.entry(key).or_insert_with(|| {
                segments.push(DrawingSegment {
                    ends_metres: ends,
                    role,
                    contributors: vec![],
                });
                segments.len() - 1
            });
            for source in line.sources {
                // Cut precedence affects the drawn role, not the derivation:
                // a coincident projected source did not cross the cut plane.
                let attribution = sources[source];
                if !segments[index].contributors.contains(&attribution) {
                    segments[index].contributors.push(attribution);
                }
            }
        }
    }
    finish(
        r,
        tables,
        segments,
        vec![],
        visibility,
        "ocs-legacy-plan",
        "1",
    )
}
