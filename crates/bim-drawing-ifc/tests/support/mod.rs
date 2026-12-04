use bim_drawing::{input::*, output::*};
use bim_drawing_ifc::*;
pub fn options() -> ProjectionOptions {
    ProjectionOptions {
        identity_policy: IdentityPolicy::AllowSnapshotLocalObjects,
        tolerances: GeometryTolerances {
            edge_snap_metres: 1e-4,
            min_segment_metres: 1e-4,
            crease_angle_radians: 20f64.to_radians(),
        },
        visibility: DepthRasterOptions {
            long_side_pixels: 2048,
            min_pixel_metres: 1e-4,
            absolute_bias_metres: 0.02,
            pixel_bias: 4.,
        },
    }
}
pub fn load(bytes: &[u8]) -> PreparedIfc {
    let id = || PersistentId {
        scheme: "test".into(),
        value: "source".into(),
    };
    load_ifc(
        bytes,
        &IfcLoadOptions {
            source: IfcSourceDescriptor {
                identity: id(),
                coordinate_system: id(),
            },
            profile: IfcPreparationProfile::OcsCompatibleV1,
        },
    )
    .unwrap()
    .model
}
pub fn run(
    model: &PreparedIfc,
    cut: f64,
    depth: f64,
    selection: GeometrySelection,
) -> (ProjectionReport, usize) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let result = format!(
        "result-{}",
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let plan = model
        .prepare_plan(&PlanPreparation {
            cut_elevation_metres: cut,
            depth_metres: depth,
            boundary_margin_metres: 1e-4,
            selection,
        })
        .unwrap();
    (
        plan.project(
            PersistentIdRef {
                scheme: "test",
                value: &result,
            },
            None,
            &options(),
        )
        .unwrap(),
        plan.selection_report().selected_triangles,
    )
}
fn key(v: &ProjectedView, s: &DrawingSegment) -> String {
    let mut keys: Vec<_> = s
        .contributors
        .iter()
        .map(|i| {
            let a = &v.attributions[i.0];
            let o = &v.objects[a.origin.object.0];
            let source = &v.sources[o.source.0];
            format!(
                "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}",
                source,
                o.identity,
                a.kind,
                a.origin.part,
                a.origin.material.map(|i| &v.materials[i.0]),
                a.presentation
            )
        })
        .collect();
    keys.sort();
    format!("{:?}:{keys:?}", s.role)
}
fn covered(a: &ProjectedView, b: &ProjectedView) -> Result<(), String> {
    let eps = 1e-4;
    for s in &a.segments {
        let [p, q] = s.ends_metres;
        let len = (q[0] - p[0]).hypot(q[1] - p[1]);
        if len == 0. {
            return Err("Zero segment".into());
        }
        let d = [(q[0] - p[0]) / len, (q[1] - p[1]) / len];
        let wanted = key(a, s);
        let mut intervals: Vec<_> = b
            .segments
            .iter()
            .filter(|t| key(b, t) == wanted)
            .filter_map(|t| {
                if t.ends_metres
                    .iter()
                    .any(|r| ((r[0] - p[0]) * d[1] - (r[1] - p[1]) * d[0]).abs() > eps)
                {
                    return None;
                }
                let t = t
                    .ends_metres
                    .map(|r| (r[0] - p[0]) * d[0] + (r[1] - p[1]) * d[1]);
                Some((t[0].min(t[1]), t[0].max(t[1])))
            })
            .collect();
        intervals.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut end = 0.;
        for (lo, hi) in intervals {
            if lo > end + eps {
                break;
            }
            if hi > end {
                end = hi;
            }
        }
        if end < len - eps {
            return Err(format!("Missing interval {wanted} {p:?}->{q:?}"));
        }
    }
    Ok(())
}
pub fn equivalent(a: &ProjectionReport, b: &ProjectionReport) -> Result<(), String> {
    covered(&a.view, &b.view)?;
    covered(&b.view, &a.view)?;
    if format!("{:?}", a.view.visibility) != format!("{:?}", b.view.visibility) {
        return Err("Raster policy/extents changed".into());
    }
    match (&a.view.bounds, &b.view.bounds) {
        (None, None) => {}
        (Some(a), Some(b)) => {
            for k in 0..2 {
                if (a.min_metres[k] - b.min_metres[k]).abs() > 1e-4
                    || (a.max_metres[k] - b.max_metres[k]).abs() > 1e-4
                {
                    return Err("Bounds changed".into());
                }
            }
        }
        _ => return Err("Bounds presence changed".into()),
    }
    Ok(())
}
