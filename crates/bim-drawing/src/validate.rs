use crate::{input::*, output::*};
use std::collections::HashSet;

pub(crate) fn failure(r: &ProjectionRequest<'_>, code: &str, message: &str) -> ProjectionFailure {
    ProjectionFailure {
        result_id: r.context.result_id.into(),
        diagnostics: vec![Diagnostic {
            code: code.into(),
            message: message.into(),
            severity: Severity::Error,
            stage: DiagnosticStage::Input,
            target: DiagnosticTarget::Global,
        }],
    }
}
fn id(p: PersistentIdRef<'_>) -> bool {
    !p.scheme.is_empty() && !p.value.is_empty()
}
fn identity(p: IdentityRef<'_>) -> bool {
    match p {
        IdentityRef::Persistent(p) => id(p),
        IdentityRef::SnapshotLocal(s) => !s.is_empty(),
    }
}
fn positive(x: f64) -> bool {
    x.is_finite() && x > 0.
}
pub(crate) fn validate(r: &ProjectionRequest<'_>) -> Result<(), ProjectionFailure> {
    validate_profile(r, ProjectionProfile::SharedV2)
}
pub(crate) fn validate_profile(
    r: &ProjectionRequest<'_>,
    profile: ProjectionProfile,
) -> Result<(), ProjectionFailure> {
    let s = r.input.scene;
    let v = r.input.view;
    let o = r.input.options;
    let err = |code, msg| Err(failure(r, code, msg));
    let plan = v.frame.right == [1., 0., 0.]
        && v.frame.up == [0., 1., 0.]
        && v.frame.forward == [0., 0., -1.];
    let vertical = profile == ProjectionProfile::Current && v.frame.is_vertical();
    if r.evidence != EvidenceMode::None || v.crop.is_some() || !(plan || vertical) {
        return err(
            "input.unsupported_request",
            "Unsupported frame, crop or retained evidence for this projection profile",
        );
    }
    if !id(r.context.result_id)
        || r.context.view_id.is_some_and(|p| !id(p))
        || !id(r.context.preparation.identity)
        || r.context.preparation.revision.is_empty()
        || r.context
            .style_catalog
            .as_ref()
            .is_some_and(|p| !id(p.identity) || p.revision.is_empty())
        || s.revision().is_empty()
        || !id(s.frame().coordinate_system)
    {
        return err("input.invalid_reference", "Empty identity or revision");
    }
    if !v
        .frame
        .origin_metres
        .iter()
        .chain(s.frame().origin_metres.iter())
        .all(|x| x.is_finite())
        || !positive(v.depth_metres)
        || !positive(o.tolerances.edge_snap_metres)
        || !positive(o.tolerances.min_segment_metres)
        || !positive(o.tolerances.crease_angle_radians)
        || o.tolerances.crease_angle_radians >= std::f64::consts::PI
        || o.visibility.long_side_pixels == 0
        || !positive(o.visibility.min_pixel_metres)
        || [o.visibility.absolute_bias_metres, o.visibility.pixel_bias]
            .iter()
            .any(|x| !x.is_finite() || *x < 0.)
    {
        return err(
            "input.invalid_buffer",
            "Invalid frame, view or numeric options",
        );
    }
    let mut keys = HashSet::new();
    for i in 0..s.source_count() {
        let Some(p) = s.source(SourceHandle(i)) else {
            return err("input.invalid_reference", "Source table hole");
        };
        if !id(p.identity) || p.revision.is_empty() || !keys.insert(p.identity) {
            return err(
                "input.invalid_reference",
                "Invalid or duplicate source identity",
            );
        }
    }
    let mut objects = HashSet::new();
    for i in 0..s.object_count() {
        let Some(p) = s.object(ObjectHandle(i)) else {
            return err("input.invalid_reference", "Object table hole");
        };
        if p.source.0 >= s.source_count()
            || !identity(p.identity)
            || !objects.insert((p.source, p.identity))
        {
            return err(
                "input.invalid_reference",
                "Invalid or duplicate object identity",
            );
        }
    }
    let mut materials = HashSet::new();
    for i in 0..s.material_count() {
        let Some(p) = s.material(MaterialHandle(i)) else {
            return err("input.invalid_reference", "Material table hole");
        };
        if p.source.0 >= s.source_count()
            || !identity(p.identity)
            || !materials.insert((p.source, p.identity))
        {
            return err(
                "input.invalid_reference",
                "Invalid or duplicate material identity",
            );
        }
    }
    for i in 0..s.mesh_count() {
        let Some(m) = s.mesh(MeshHandle(i)) else {
            return err("input.invalid_reference", "Mesh table hole");
        };
        let (len, finite) = match m.positions {
            PositionBuffer::F32(p) => (p.len(), p.iter().all(|x| x.is_finite())),
            PositionBuffer::F64(p) => (p.len(), p.iter().all(|x| x.is_finite())),
        };
        if len % 3 != 0
            || m.indices.len() % 3 != 0
            || m.indices.iter().any(|j| *j as usize >= len / 3)
        {
            return err(
                "input.invalid_buffer",
                "Invalid triangle buffer layout or index",
            );
        }
        if !finite {
            return err("input.nonfinite_geometry", "Nonfinite vertex");
        }
    }
    for i in 0..s.batch_count() {
        let Some(b) = s.batch(BatchHandle(i)) else {
            return err("input.invalid_reference", "Batch table hole");
        };
        if b.object.0 >= s.object_count()
            || b.mesh.0 >= s.mesh_count()
            || b.material.is_some_and(|m| m.0 >= s.material_count())
        {
            return err("input.invalid_reference", "Invalid batch reference");
        }
        if b.seam_group.is_some() {
            return err(
                "input.unsupported_request",
                "Seam groups are not implemented",
            );
        }
        if profile != ProjectionProfile::Current && s.adjacency_group(BatchHandle(i)).is_some() {
            return err(
                "input.unsupported_request",
                "Adjacency partitions require Current",
            );
        }
        let m = s.mesh(b.mesh).unwrap();
        if b.triangles.start > b.triangles.end
            || b.triangles.end > m.indices.len() / 3
            || b.part.is_some_and(|p| !identity(p))
        {
            return err("input.invalid_buffer", "Invalid triangle range or part");
        }
        let p = &b.placement;
        let a = p.linear;
        let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
        if !positive(p.metres_per_unit)
            || !p
                .linear
                .iter()
                .flatten()
                .chain(&p.translation_metres)
                .all(|x| x.is_finite())
            || !det.is_finite()
            || det == 0.
        {
            return err(
                "input.invalid_placement",
                "Placement must be finite and nonsingular",
            );
        }
        if (b.presentation.cut_style.is_some() || b.presentation.projected_style.is_some())
            && r.context.style_catalog.is_none()
        {
            return err(
                "input.invalid_reference",
                "Style keys require catalog context",
            );
        }
        if b.presentation.cut_style.is_some_and(str::is_empty)
            || b.presentation.projected_style.is_some_and(str::is_empty)
        {
            return err("input.invalid_reference", "Empty style key");
        }
        let active = b.participation.cut || b.participation.project || b.participation.occlude;
        if active
            && matches!(
                s.object(b.object).unwrap().identity,
                IdentityRef::SnapshotLocal(_)
            )
            && o.identity_policy == IdentityPolicy::RequirePersistentObjects
        {
            return err(
                "input.local_identity_forbidden",
                "Participating object requires persistent identity",
            );
        }
        // For an identity placement these bounds prove all the checks below:
        // even a view-relative diagonal is < 3e8 m, or < 3e16 snap units.
        // Layout, indices and finiteness were already checked for every mesh.
        // Only scan a whole buffer for whole-mesh batches (avoid quadratic
        // validation for many small ranges of a single shared mesh).
        if profile == ProjectionProfile::Current
            && b.triangles == (0..m.indices.len() / 3)
            && p.metres_per_unit == 1.
            && a == [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]
            && p.translation_metres == [0.; 3]
            && o.tolerances.edge_snap_metres >= 1e-8
            && v.frame.origin_metres.iter().all(|v| v.abs() < 1e8)
            && matches!(m.positions, PositionBuffer::F32(q) if q.iter().all(|v| v.abs() < 1e8))
        {
            continue;
        }
        for t in b.triangles.clone() {
            let mut relative = [[0.; 3]; 3];
            for (k, j) in m.indices[3 * t..3 * t + 3].iter().enumerate() {
                let q = placed(&m, p, *j as usize);
                let view_point = v.frame.coordinates(q);
                if q.iter().chain(&view_point).any(|x| !x.is_finite())
                    || !view_point[0].hypot(view_point[1]).is_finite()
                {
                    return err(
                        "input.nonfinite_geometry",
                        "Unrepresentable transformed vertex or extent",
                    );
                }
                // Keys are computed in view space, including line-normal offsets.
                if view_point
                    .iter()
                    .any(|x| (x / o.tolerances.edge_snap_metres).abs() >= i64::MAX as f64)
                    || view_point[0].hypot(view_point[1]) / o.tolerances.edge_snap_metres
                        >= i64::MAX as f64
                {
                    return err("input.invalid_buffer", "Coordinates exceed edge-key range");
                }
                relative[k] = view_point;
            }
            for k in 0..3 {
                let d =
                    std::array::from_fn::<_, 3, _>(|j| relative[k][j] - relative[(k + 1) % 3][j]);
                if d.iter().any(|x| !x.is_finite()) || !d[0].hypot(d[1]).is_finite() {
                    return err(
                        "input.nonfinite_geometry",
                        "Triangle extent exceeds finite arithmetic",
                    );
                }
            }
        }
    }
    Ok(())
}
pub(crate) fn placed(m: &MeshRef<'_>, p: &Placement, i: usize) -> [f64; 3] {
    let v=std::array::from_fn::<_,3,_>(|k| match m.positions {PositionBuffer::F32(a)=>a[3*i+k] as f64,PositionBuffer::F64(a)=>a[3*i+k]}*p.metres_per_unit);
    std::array::from_fn(|k| {
        p.translation_metres[k] + (0..3).map(|j| p.linear[k][j] * v[j]).sum::<f64>()
    })
}
