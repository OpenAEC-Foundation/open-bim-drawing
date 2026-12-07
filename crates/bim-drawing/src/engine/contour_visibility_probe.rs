//! Private test packet seam, not a public provider or ProjectedView.
mod silhouette_probe;
use super::*;
use serde_json::{json, Value};
fn list(v: &Value, max: usize) -> Result<&Vec<Value>, String> {
    let a = v.as_array().ok_or("expected array")?;
    if a.len() > max {
        Err("packet resource limit".into())
    } else {
        Ok(a)
    }
}
fn number(v: &Value) -> Result<f64, String> {
    v.as_f64()
        .filter(|n| n.is_finite())
        .ok_or("nonfinite or missing number".into())
}
fn index(v: &Value) -> Result<usize, String> {
    v.as_u64()
        .and_then(|i| usize::try_from(i).ok())
        .ok_or("invalid index".into())
}
fn text(v: &Value) -> Result<String, String> {
    v.as_str()
        .filter(|s| !s.is_empty() && s.len() <= 1024)
        .map(str::to_owned)
        .ok_or("invalid text".into())
}
fn array<const N: usize>(v: &Value) -> Result<[f64; N], String> {
    let a = list(v, N)?;
    if a.len() != N {
        return Err("array length".into());
    }
    let mut out = [0.; N];
    for i in 0..N {
        out[i] = number(&a[i])?;
    }
    Ok(out)
}
fn pid(v: &Value) -> Result<PersistentId, String> {
    Ok(PersistentId {
        scheme: text(&v["scheme"])?,
        value: text(&v["value"])?,
    })
}
fn identity(v: &Value) -> Result<Identity, String> {
    match v["kind"].as_str() {
        Some("persistent") => Ok(Identity::Persistent(pid(&v["id"])?)),
        Some("local") => Ok(Identity::SnapshotLocal(text(&v["value"])?)),
        _ => Err("identity kind".into()),
    }
}
fn placement(v: &Value) -> Result<Placement, String> {
    let rows = list(&v["linear"], 3)?;
    if rows.len() != 3 {
        return Err("placement rows".into());
    }
    Ok(Placement {
        metres_per_unit: number(&v["metres_per_unit"])?,
        linear: [array(&rows[0])?, array(&rows[1])?, array(&rows[2])?],
        translation_metres: array(&v["translation"])?,
    })
}
struct Batch {
    mesh: usize,
    object: usize,
    range: std::ops::Range<usize>,
    placement: Placement,
    part: Option<Identity>,
    project: bool,
    occlude: bool,
}
struct PacketScene {
    frame: SceneFrame,
    sources: Vec<SourceSnapshot>,
    objects: Vec<SourceObject>,
    positions: Vec<Vec<f64>>,
    indices: Vec<Vec<u32>>,
    batches: Vec<Batch>,
    revision: String,
}
fn borrowed(p: &PersistentId) -> PersistentIdRef<'_> {
    PersistentIdRef {
        scheme: &p.scheme,
        value: &p.value,
    }
}
impl ProjectionScene for PacketScene {
    fn revision(&self) -> &str {
        &self.revision
    }
    fn frame(&self) -> SceneFrameRef<'_> {
        SceneFrameRef {
            coordinate_system: borrowed(&self.frame.coordinate_system),
            origin_metres: self.frame.origin_metres,
        }
    }
    fn source_count(&self) -> usize {
        self.sources.len()
    }
    fn source(&self, i: SourceHandle) -> Option<SourceRef<'_>> {
        self.sources.get(i.0).map(|s| SourceRef {
            identity: borrowed(&s.identity),
            revision: &s.revision,
        })
    }
    fn object_count(&self) -> usize {
        self.objects.len()
    }
    fn object(&self, i: ObjectHandle) -> Option<ObjectRef<'_>> {
        self.objects.get(i.0).map(|o| ObjectRef {
            source: SourceHandle(o.source.0),
            identity: match &o.identity {
                Identity::Persistent(p) => IdentityRef::Persistent(borrowed(p)),
                Identity::SnapshotLocal(s) => IdentityRef::SnapshotLocal(s),
            },
        })
    }
    fn material_count(&self) -> usize {
        0
    }
    fn material(&self, _: MaterialHandle) -> Option<MaterialRef<'_>> {
        None
    }
    fn mesh_count(&self) -> usize {
        self.positions.len()
    }
    fn mesh(&self, i: MeshHandle) -> Option<MeshRef<'_>> {
        self.positions.get(i.0).map(|p| MeshRef {
            positions: PositionBuffer::F64(p),
            indices: &self.indices[i.0],
        })
    }
    fn batch_count(&self) -> usize {
        self.batches.len()
    }
    fn batch(&self, i: BatchHandle) -> Option<BatchRef<'_>> {
        self.batches.get(i.0).map(|b| BatchRef {
            mesh: MeshHandle(b.mesh),
            triangles: b.range.clone(),
            object: ObjectHandle(b.object),
            part: b.part.as_ref().map(|p| match p {
                Identity::Persistent(p) => IdentityRef::Persistent(borrowed(p)),
                Identity::SnapshotLocal(s) => IdentityRef::SnapshotLocal(s),
            }),
            material: None,
            placement: b.placement.clone(),
            participation: Participation {
                cut: true,
                project: b.project,
                occlude: b.occlude,
            },
            presentation: PresentationRef {
                tone: Tone::Normal,
                cut_style: None,
                projected_style: None,
            },
            seam_group: None,
        })
    }
}
fn scene(v: &Value) -> Result<PacketScene, String> {
    let sources = list(&v["sources"], 32)?
        .iter()
        .map(|s| {
            Ok(SourceSnapshot {
                identity: pid(&s["id"])?,
                revision: text(&s["revision"])?,
            })
        })
        .collect::<Result<_, String>>()?;
    let objects = list(&v["objects"], 64)?
        .iter()
        .map(|o| {
            Ok(SourceObject {
                source: SourceIndex(index(&o["source"])?),
                identity: identity(&o["identity"])?,
            })
        })
        .collect::<Result<_, String>>()?;
    let mut positions = vec![];
    let mut indices = vec![];
    for m in list(&v["meshes"], 128)? {
        positions.push(
            list(&m["positions"], 131072 * 3)?
                .iter()
                .map(number)
                .collect::<Result<Vec<_>, _>>()?,
        );
        indices.push(
            list(&m["indices"], 8192 * 3)?
                .iter()
                .map(|i| u32::try_from(index(i)?).map_err(|_| "index overflow".into()))
                .collect::<Result<Vec<_>, String>>()?,
        );
    }
    let mut batches = vec![];
    let mut delivered = 0usize;
    for b in list(&v["batches"], 256)? {
        if !b["style"].is_null() {
            return Err("unsupported style in probe packet".into());
        }
        let t = list(&b["triangles"], 2)?;
        if t.len() != 2 {
            return Err("range length".into());
        }
        let lo = index(&t[0])?;
        let hi = index(&t[1])?;
        delivered = delivered
            .checked_add(hi.checked_sub(lo).ok_or("reversed range")?)
            .ok_or("triangle count overflow")?;
        if delivered > 8192 {
            return Err("scene triangle budget".into());
        }
        batches.push(Batch {
            mesh: index(&b["mesh"])?,
            object: index(&b["object"])?,
            range: lo..hi,
            placement: placement(&b["placement"])?,
            part: if b["part"].is_null() {
                None
            } else {
                Some(identity(&b["part"])?)
            },
            project: b["project"].as_bool().ok_or("project flag")?,
            occlude: b["occlude"].as_bool().ok_or("occlude flag")?,
        });
    }
    Ok(PacketScene {
        frame: SceneFrame {
            coordinate_system: pid(&v["frame_id"])?,
            origin_metres: array(&v["origin"])?,
        },
        sources,
        objects,
        positions,
        indices,
        batches,
        revision: text(&v["revision"])?,
    })
}
fn endpoints(v: &Value) -> Result<[[f64; 3]; 2], String> {
    let p = list(v, 2)?;
    if p.len() != 2 {
        return Err("endpoints".into());
    }
    Ok([array(&p[0])?, array(&p[1])?])
}
fn lerp<const N: usize>(p: [[f64; N]; 2], t: f64) -> [f64; N] {
    std::array::from_fn(|k| p[0][k] + t * (p[1][k] - p[0][k]))
}
fn normalize(mut ranges: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    ranges.retain(|r| r[1] > r[0]);
    ranges.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<[f64; 2]> = vec![];
    for r in ranges {
        if let Some(last) = out.last_mut() {
            if r[0] <= last[1] {
                last[1] = last[1].max(r[1]);
                continue;
            }
        }
        out.push(r);
    }
    out
}
fn evaluate(bytes: &[u8]) -> Result<Value, String> {
    if bytes.len() > 8 * 1024 * 1024 {
        return Err("packet byte limit".into());
    }
    let p: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if p["schema"] != "contour-support-probe-v1" {
        return Err("packet version".into());
    }
    let run = text(&p["run_id"])?;
    let case = text(&p["id"])?;
    let s = scene(&p["scene"])?;
    let view = OrthographicView {
        frame: ViewFrame {
            origin_metres: array(&p["view"]["origin"])?,
            right: [1., 0., 0.],
            up: [0., 1., 0.],
            forward: [0., 0., -1.],
        },
        depth_metres: number(&p["view"]["depth"])?,
        crop: None,
    };
    let options = ProjectionOptions {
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
    };
    let id = PersistentIdRef {
        scheme: "support-probe",
        value: &case,
    };
    let r = ProjectionRequest {
        input: ProjectionInput {
            scene: &s,
            view: &view,
            options: &options,
        },
        context: ProjectionContextRef {
            result_id: id,
            view_id: None,
            preparation: RevisionedIdRef {
                identity: id,
                revision: &s.revision,
            },
            style_catalog: None,
        },
        evidence: EvidenceMode::None,
    };
    crate::validate_request(&r).map_err(|e| format!("{e:?}"))?;
    let object = index(&p["scope"]["object_handle"])?;
    let source = index(&p["scope"]["source_handle"])?;
    if object >= s.objects.len()
        || source >= s.sources.len()
        || s.objects[object].source.0 != source
        || p["scope"]["source"] != p["scene"]["sources"][source]["id"]
        || p["scope"]["revision"] != p["scene"]["sources"][source]["revision"]
        || p["scope"]["object"] != p["scene"]["objects"][object]["identity"]
        || p["scope"]["frame"] != p["scene"]["frame_id"]
        || p["scope"]["origin"] != p["scene"]["origin"]
    {
        return Err("source/frame scope mismatch".into());
    }
    let scoped = list(&p["scope"]["batches"], 256)?
        .iter()
        .map(index)
        .collect::<Result<Vec<_>, _>>()?;
    let triangles = list(&p["triangles"], 4096)?;
    for t in triangles {
        let mesh = index(&t["mesh"])?;
        let ordinal = index(&t["ordinal"])?;
        let points = list(&t["points"], 3)?;
        if points.len() != 3 {
            return Err("triangle points".into());
        }
        let declarations = list(&t["declarations"], 256)?;
        if declarations.is_empty() {
            return Err("missing declaration".into());
        }
        let applicable: Vec<_> = scoped
            .iter()
            .copied()
            .filter(|&bi| {
                s.batch(BatchHandle(bi)).is_some_and(|b| {
                    b.object.0 == object
                        && b.mesh.0 == mesh
                        && b.triangles.contains(&ordinal)
                        && b.participation.project
                        && t["placement"] == p["scene"]["batches"][bi]["placement"]
                })
            })
            .collect();
        let mut declared = declarations
            .iter()
            .map(index)
            .collect::<Result<Vec<_>, _>>()?;
        declared.sort_unstable();
        let mut applicable = applicable;
        applicable.sort_unstable();
        if declared != applicable {
            return Err("incomplete declaration set".into());
        }
        for b in declarations {
            let bi = index(b)?;
            if !scoped.contains(&bi) {
                return Err("foreign declaration".into());
            }
            let b = s.batch(BatchHandle(bi)).ok_or("declaration index")?;
            if b.object.0 != object
                || b.mesh.0 != mesh
                || !b.triangles.contains(&ordinal)
                || !b.participation.project
                || t["placement"] != p["scene"]["batches"][bi]["placement"]
            {
                return Err("triangle origin mismatch".into());
            }
            let actual = cut::triangle(&r, &b, &s.mesh(b.mesh).unwrap(), ordinal);
            for i in 0..3 {
                let q: P3 = array(&points[i])?;
                if (0..3).any(|k| (q[k] - actual[i][k]).abs() > 1e-5) {
                    return Err("triangle placement/depth mismatch".into());
                }
            }
        }
    }
    let supports = list(&p["recovery"]["supports"], 8192)?;
    let edges = list(&p["edges"], 512)?;
    for support in supports {
        let ti = index(&support["triangle"])?;
        let t = triangles.get(ti).ok_or("support triangle")?;
        let edge = index(&support["edge"])?;
        let e = edges.get(edge).ok_or("support edge")?;
        let uvends: [[f64; 2]; 2] = [array(&e[0])?, array(&e[1])?];
        let interval: [f64; 2] = array(&support["interval"])?;
        if interval[0] < 0. || interval[1] > 1. || interval[1] <= interval[0] {
            return Err("support interval".into());
        }
        for (wk, pk) in [("weights", "near"), ("far_weights", "far")] {
            let weights = endpoints(&support[wk])?;
            let points = endpoints(&support[pk])?;
            for i in 0..2 {
                let w = weights[i];
                if w.iter().any(|v| *v < 0.) || (w.iter().sum::<f64>() - 1.).abs() > 1e-10 {
                    return Err("barycentric certificate".into());
                }
                let source_tri: [P3; 3] = [
                    array(&t["points"][0])?,
                    array(&t["points"][1])?,
                    array(&t["points"][2])?,
                ];
                for k in 0..3 {
                    let value = (0..3).map(|j| w[j] * source_tri[j][k]).sum::<f64>();
                    if (value - points[i][k]).abs() > 1e-9 {
                        return Err("source membership".into());
                    }
                }
                let uv = lerp(uvends, interval[i]);
                if (uv[0] - points[i][0]).hypot(uv[1] - points[i][1]) > 1e-4
                    || points[i][2] < -1e-9
                    || points[i][2] > view.depth_metres + 1e-9
                {
                    return Err("support residual/depth band".into());
                }
            }
        }
    }
    let candidates = list(&p["candidates"], 4096)?;
    // Completeness is relative to every nominal edge, never the submitted subset.
    if p["recovery"]["failure"].is_null() {
        let spans = if p["input_kind"] == "AnalyticControl" {
            candidates
        } else {
            list(&p["recovery"]["spans"], 4096)?
        };
        let unknown = list(&p["recovery"]["unresolved"], 8192)?;
        for edge in 0..edges.len() {
            let mut ranges = vec![];
            for entry in spans.iter().chain(unknown) {
                if index(&entry["edge"])? == edge {
                    let range: [f64; 2] = array(&entry["interval"])?;
                    if range[0] < 0. || range[1] > 1. || range[1] <= range[0] {
                        return Err("coverage interval".into());
                    }
                    ranges.push(range);
                }
            }
            let coverage = normalize(ranges);
            if coverage.len() != 1 || coverage[0][0] > 1e-12 || coverage[0][1] < 1. - 1e-12 {
                return Err("incomplete nominal contour coverage".into());
            }
        }
    }
    if p["input_kind"] == "IFCliteContours"
        && p["helper_status"] == "Contours"
        && p["recovery"]["failure"].is_null()
        && p["recovery"]["certificate_valid"] == true
        && p["candidates"] != p["recovery"]["spans"]
    {
        return Err("lost certified candidate spans".into());
    }
    let mut segments = vec![];
    let mut originals = vec![];
    for (slot, c) in candidates.iter().enumerate() {
        let edge = index(&c["edge"])?;
        let interval: [f64; 2] = array(&c["interval"])?;
        if interval[0] < 0. || interval[1] > 1. || interval[1] <= interval[0] || edge >= edges.len()
        {
            return Err("candidate interval".into());
        }
        let ends = endpoints(&c["ends"])?;
        let refs = list(&c["supports"], 8192)?;
        if refs.is_empty() {
            return Err("missing source support".into());
        }
        for si in refs {
            let support = supports.get(index(si)?).ok_or("support slot")?;
            let sr: [f64; 2] = array(&support["interval"])?;
            if index(&support["edge"])? != edge
                || interval[0] < sr[0] - 1e-12
                || interval[1] > sr[1] + 1e-12
            {
                return Err("support range mismatch".into());
            }
            let sp = endpoints(&support["near"])?;
            for i in 0..2 {
                let q = lerp(sp, (interval[i] - sr[0]) / (sr[1] - sr[0]));
                if (0..3).any(|k| (q[k] - ends[i][k]).abs() > if k == 2 { 1e-5 } else { 1e-4 }) {
                    return Err("candidate support depth".into());
                }
            }
        }
        let numerical = 256. * f64::EPSILON * ((ends[0][2] + ends[1][2]) * 0.5).abs().max(1.);
        let mut tied = vec![];
        for (i, support) in supports.iter().enumerate() {
            let sr: [f64; 2] = array(&support["interval"])?;
            if index(&support["edge"])? == edge
                && sr[0] <= interval[0] + 1e-12
                && sr[1] >= interval[1] - 1e-12
            {
                let sp = endpoints(&support["near"])?;
                if (0..2).all(|k| {
                    (lerp(sp, (interval[k] - sr[0]) / (sr[1] - sr[0]))[2] - ends[k][2]).abs()
                        <= numerical
                }) {
                    tied.push(i);
                }
            }
        }
        let mut declared = refs.iter().map(index).collect::<Result<Vec<_>, _>>()?;
        declared.sort_unstable();
        if tied != declared {
            return Err("incomplete nearest support set".into());
        }
        for other in supports {
            if index(&other["edge"])? != edge {
                continue;
            }
            let range: [f64; 2] = array(&other["interval"])?;
            let lo = interval[0].max(range[0]);
            let hi = interval[1].min(range[1]);
            if hi <= lo {
                continue;
            }
            let points = endpoints(&other["near"])?;
            for t in [lo, hi] {
                let ours = lerp(ends, (t - interval[0]) / (interval[1] - interval[0]))[2];
                let theirs = lerp(points, (t - range[0]) / (range[1] - range[0]))[2];
                if ours > theirs + 1e-5 {
                    return Err("not nearest over complete interval".into());
                }
            }
        }
        for u in list(&p["recovery"]["unresolved"], 8192)? {
            let ur: [f64; 2] = array(&u["interval"])?;
            if index(&u["edge"])? == edge && interval[0].max(ur[0]) < interval[1].min(ur[1]) - 1e-12
            {
                return Err("candidate overlaps unresolved interval".into());
            }
        }
        if length(ends) <= 0. {
            return Err("zero candidate".into());
        }
        originals.push(ends);
        segments.push(RawSegment {
            ends,
            contributors: vec![AttributionIndex(slot)],
        });
    }
    let kind = text(&p["input_kind"])?;
    if !matches!(
        kind.as_str(),
        "IFCliteContours" | "AnalyticControl" | "DirectLiftingControl"
    ) {
        return Err("input kind".into());
    }
    if (kind == "DirectLiftingControl"
        || !p["recovery"]["failure"].is_null()
        || p["recovery"]["certificate_valid"] != true)
        && !segments.is_empty()
    {
        return Err("unqualified candidates".into());
    }
    if segments.is_empty() {
        return Ok(
            json!({"id":case,"run_id":run,"status":"NotAttempted","matches_expected":null,"visible":[],"tokens_preserved":true}),
        );
    }
    let output = visibility::visible(&r, segments).map_err(|e| format!("{e:?}"))?;
    let (pixel, bias) = match output.evaluation {
        VisibilityEvaluation::DepthRaster(record) => {
            (record.pixel_metres, record.depth_bias_metres)
        }
        _ => return Err("missing raster record".into()),
    };
    let maxstep = originals
        .iter()
        .map(|&s| {
            let n = (length(s) / pixel * 1.5).ceil().max(1.);
            length(s) / n
        })
        .fold(0., f64::max);
    let tolerance = 3. * pixel + maxstep;
    let hidden = if p["expected"]["hidden_x"].is_null() {
        None
    } else {
        Some(array::<2>(&p["expected"]["hidden_x"])?)
    };
    let mut error = 0.;
    let mut tokens = true;
    let mut visible = vec![];
    for v in &output.stage.segments {
        if v.contributors.len() != 1 || v.contributors[0].0 >= originals.len() {
            tokens = false;
        }
        visible.push(json!({"ends":v.ends,"slot":v.contributors.first().map(|i|i.0)}));
    }
    for (slot, &source) in originals.iter().enumerate() {
        let n = length(source);
        let direction = [
            (source[1][0] - source[0][0]) / n,
            (source[1][1] - source[0][1]) / n,
        ];
        for v in &output.stage.segments {
            if v.contributors == [AttributionIndex(slot)] {
                for point in v.ends {
                    let t = ((point[0] - source[0][0]) * direction[0]
                        + (point[1] - source[0][1]) * direction[1])
                        / n;
                    let q = lerp(source, t);
                    if t < -1e-12
                        || t > 1. + 1e-12
                        || (0..3).any(|k| (point[k] - q[k]).abs() > 1e-5)
                    {
                        tokens = false;
                    }
                }
            }
        }
    }
    let mut outside_bands = 0.;
    for (edge_index, edge) in edges.iter().enumerate() {
        let ends: [[f64; 2]; 2] = [array(&edge[0])?, array(&edge[1])?];
        let n = (ends[1][0] - ends[0][0]).hypot(ends[1][1] - ends[0][1]);
        if n == 0. {
            return Err("zero nominal edge".into());
        }
        let direction = [(ends[1][0] - ends[0][0]) / n, (ends[1][1] - ends[0][1]) / n];
        let along =
            |p: [f64; 3]| (p[0] - ends[0][0]) * direction[0] + (p[1] - ends[0][1]) * direction[1];
        let domain = normalize(
            candidates
                .iter()
                .filter(|c| c["edge"].as_u64() == Some(edge_index as u64))
                .map(|c| {
                    [
                        c["interval"][0].as_f64().unwrap() * n,
                        c["interval"][1].as_f64().unwrap() * n,
                    ]
                })
                .collect(),
        );
        let mut actual = vec![];
        for v in &output.stage.segments {
            if let Some(slot) = v
                .contributors
                .first()
                .map(|i| i.0)
                .filter(|&i| i < candidates.len())
            {
                if candidates[slot]["edge"].as_u64() == Some(edge_index as u64) {
                    actual.push([
                        along(v.ends[0]).min(along(v.ends[1])),
                        along(v.ends[0]).max(along(v.ends[1])),
                    ]);
                }
            }
        }
        let actual = normalize(actual);
        let mut expected = vec![];
        let mut boundaries = vec![0., n];
        let shadow = hidden
            .filter(|_| {
                ends[0][1].abs() < 1e-8
                    && ends[1][1].abs() < 1e-8
                    && (ends[1][0] - ends[0][0]).abs() > 1e-12
            })
            .map(|[a, b]| {
                let a = (a - ends[0][0]) / (ends[1][0] - ends[0][0]) * n;
                let b = (b - ends[0][0]) / (ends[1][0] - ends[0][0]) * n;
                [a.min(b), a.max(b)]
            });
        for range in &domain {
            boundaries.extend(range);
            if let Some([a, b]) = shadow {
                expected.extend([[range[0], range[1].min(a)], [range[0].max(b), range[1]]]);
            } else {
                expected.push(*range);
            }
        }
        if let Some([a, b]) = shadow {
            boundaries.extend([a.clamp(0., n), b.clamp(0., n)]);
        }
        let expected = normalize(expected);
        let mut cuts = vec![0., n];
        for range in actual.iter().chain(&expected) {
            cuts.extend(range);
        }
        for &boundary in &boundaries {
            cuts.extend([
                (boundary - tolerance).clamp(0., n),
                (boundary + tolerance).clamp(0., n),
            ]);
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for w in cuts.windows(2) {
            let mid = (w[0] + w[1]) * 0.5;
            let inside = |rs: &Vec<[f64; 2]>| rs.iter().any(|r| mid >= r[0] && mid <= r[1]);
            if inside(&actual) != inside(&expected) {
                let delta = w[1] - w[0];
                error += delta;
                if boundaries.iter().all(|b| (mid - b).abs() > tolerance) {
                    outside_bands += delta;
                }
            }
        }
    }
    let raster_limit = p["expected"]["subpixel"] == true;
    if raster_limit {
        let [a, b] = hidden.ok_or("subpixel shadow missing")?;
        let measured = b > a
            && b - a < pixel
            && s.batches.iter().enumerate().any(|(bi, batch)| {
                if batch.project || !batch.occlude {
                    return false;
                }
                let batch_ref = s.batch(BatchHandle(bi)).unwrap();
                let mesh = s.mesh(batch_ref.mesh).unwrap();
                let points: Vec<_> = batch_ref
                    .triangles
                    .clone()
                    .flat_map(|i| cut::triangle(&r, &batch_ref, &mesh, i))
                    .collect();
                let low = |k| points.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
                let high = |k| {
                    points
                        .iter()
                        .map(|p| p[k])
                        .fold(f64::NEG_INFINITY, f64::max)
                };
                (low(0) - a).abs() < 1e-12
                    && (high(0) - b).abs() < 1e-12
                    && low(1) < 0.
                    && high(1) > 0.
            });
        if !measured {
            return Err("unmeasured subpixel exception".into());
        }
    }
    let geometry_qualified = hidden.is_none_or(|[a, b]| b - a > 50. * pixel && 0.25 > 10. * bias);
    let matches = tokens && outside_bands <= 1e-9;
    Ok(
        json!({"id":case,"run_id":run,"status":if raster_limit || !geometry_qualified {"RasterLimit"} else {"Evaluated"},"matches_expected":matches,"visible":visible,"tokens_preserved":tokens,"pixel_metres":pixel,"depth_bias_metres":bias,"max_sampling_step_metres":maxstep,"boundary_tolerance_metres":tolerance,"symmetric_difference_metres":error,"outside_boundary_bands_metres":outside_bands}),
    )
}
type P3 = [f64; 3];
fn control() -> Value {
    serde_json::from_str(include_str!(
        "../../tests/fixtures/contour-support/crossing.json"
    ))
    .unwrap()
}
fn run(p: &Value) -> Result<Value, String> {
    evaluate(&serde_json::to_vec(p).unwrap())
}
#[test]
fn rejects_invalid_or_stale_packet() {
    let mut p = control();
    p["schema"] = json!("future");
    assert!(run(&p).is_err());
    p = control();
    p["scene"]["meshes"][0]["indices"][0] = json!(999);
    assert!(run(&p).is_err());
}
#[test]
fn missing_certified_candidates_cannot_be_accepted_as_empty() {
    let mut p = control();
    p["input_kind"] = json!("IFCliteContours");
    p["helper_status"] = json!("Contours");
    p["recovery"]["spans"] = p["candidates"].clone();
    p["candidates"] = json!([]);
    assert!(
        run(&p).is_err(),
        "a dropped recovered span is not qualified empty output"
    );
}

#[test]
fn partial_recovery_cannot_remove_its_own_expected_domain() {
    let mut p = control();
    p["input_kind"] = json!("IFCliteContours");
    p["helper_status"] = json!("Contours");
    p["candidates"].as_array_mut().unwrap().pop();
    p["recovery"]["spans"] = p["candidates"].clone();
    assert!(
        run(&p).is_err(),
        "one absent nominal interval is incomplete recovery"
    );
}

#[test]
fn exact_source_revision_is_required() {
    let mut p = control();
    p["scope"]["revision"] = json!("wrong-revision");
    assert!(run(&p).is_err());
}
#[test]
fn complete_delivery_declarations_are_required() {
    let mut p = control();
    let duplicate = p["scene"]["batches"][0].clone();
    p["scene"]["batches"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    p["scope"]["batches"] = json!([0, 2]);
    assert!(run(&p).is_err(), "duplicate declaration must be retained");
}
#[test]
fn complete_nearest_ties_are_required() {
    let mut p = control();
    let support = p["recovery"]["supports"][0].clone();
    p["recovery"]["supports"]
        .as_array_mut()
        .unwrap()
        .push(support);
    assert!(run(&p).is_err(), "all tied nearest slots must survive");
}
#[test]
fn subdivision_cannot_relax_visibility_acceptance() {
    let mut p = control();
    p["scene"]["batches"][1]["occlude"] = json!(false);
    let mut divided = vec![];
    for c in p["candidates"].as_array().unwrap() {
        let ends = endpoints(&c["ends"]).unwrap();
        let interval: [f64; 2] = array(&c["interval"]).unwrap();
        for i in 0..100 {
            let a = i as f64 / 100.;
            let b = (i + 1) as f64 / 100.;
            let mut c = c.clone();
            c["interval"] = json!([
                interval[0] + a * (interval[1] - interval[0]),
                interval[0] + b * (interval[1] - interval[0])
            ]);
            c["ends"] = json!([lerp(ends, a), lerp(ends, b)]);
            divided.push(c);
        }
    }
    p["candidates"] = json!(divided);
    assert_eq!(
        run(&p).unwrap()["matches_expected"],
        false,
        "an entirely missing 0.5m shadow must fail despite artificial subdivision"
    );
}
#[test]
fn ramp_depth_changes_real_visibility() {
    let p = control();
    let r = run(&p).unwrap();
    assert_eq!(r["matches_expected"], true);
    assert!(r["visible"].as_array().unwrap().len() >= 2);
    let mut wrong = p.clone();
    wrong["candidates"][0]["ends"][1][2] = json!(1.);
    assert!(
        run(&wrong).is_err(),
        "wrong depth must not pass source certificate"
    );
}
#[test]
fn self_occluder_is_not_ignored() {
    let mut p = control();
    p["scene"]["batches"][1]["object"] = json!(0);
    assert_eq!(run(&p).unwrap()["matches_expected"], true);
}
#[test]
fn original_scene_occluders_and_support_slots_survive() {
    let mut p = control();
    let r = run(&p).unwrap();
    assert_eq!(r["tokens_preserved"], true);
    p["scene"]["batches"][1]["occlude"] = json!(false);
    assert_eq!(run(&p).unwrap()["matches_expected"], false);
}
#[test]
fn subpixel_occluder_is_a_recorded_raster_limit() {
    let mut p = control();
    p["expected"]["subpixel"] = json!(true);
    assert!(
        run(&p).is_err(),
        "broad occluder cannot claim the subpixel exception"
    );
}
#[test]
fn packet_preserves_nonzero_view_origin_and_applies_placement_once() {
    let mut p = control();
    p["view"]["origin"] = json!([1e9, 2e9, 3e9 + 4.]);
    for b in p["scene"]["batches"].as_array_mut().unwrap() {
        b["placement"]["translation"] = json!([1e9, 2e9, 3e9]);
    }
    for t in p["triangles"].as_array_mut().unwrap() {
        t["placement"]["translation"] = json!([1e9, 2e9, 3e9]);
    }
    assert_eq!(run(&p).unwrap()["matches_expected"], true);
}
#[test]
#[ignore = "Explicit frozen two-crate qualification only"]
fn run_generated_packets() {
    let directory = std::path::PathBuf::from(
        std::env::var_os("BIM_DRAWING_CONTOUR_SUPPORT_RUN_DIR")
            .expect("explicit frozen run directory"),
    );
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    assert_eq!(
        directory.parent().unwrap().canonicalize().unwrap(),
        root.join("compat-runs").canonicalize().unwrap()
    );
    let bytes = std::fs::read(directory.join("manifest.json")).unwrap();
    assert!(bytes.len() <= 1024 * 1024);
    let manifest: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(manifest["schema"], "contour-support-manifest-v1");
    let entries = list(&manifest["files"], 24).unwrap();
    let mut rows = vec![];
    let mut names = std::collections::BTreeSet::new();
    for entry in entries {
        let name = entry["name"].as_str().unwrap();
        assert!(
            name.ends_with(".json")
                && name
                    .trim_end_matches(".json")
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        );
        assert!(names.insert(name));
        assert!(std::fs::metadata(directory.join(name)).unwrap().len() <= 8 * 1024 * 1024);
        let bytes = std::fs::read(directory.join(name)).unwrap();
        let packet: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(packet["run_id"], manifest["run_id"]);
        assert_eq!(packet["freeze_digest"], manifest["freeze_digest"]);
        assert_ne!(packet["input_kind"], "AnalyticControl");
        let mut row = evaluate(&bytes).unwrap_or_else(|e| panic!("{}: {e}", name));
        // Core deliberately has no hashing dependency. Retain the exact evaluated
        // UTF-8 bytes so the external SHA256 verifier binds results to its inputs.
        row["input_packet_utf8"] = json!(String::from_utf8(bytes).unwrap());
        rows.push(row);
    }
    let output = directory.join("consumer");
    std::fs::create_dir(&output).unwrap();
    let result = serde_json::to_vec_pretty(&json!({"schema":"contour-support-visibility-v1","run_id":manifest["run_id"],"freeze_digest":manifest["freeze_digest"],"cases":rows})).unwrap();
    assert!(result.len() <= 8 * 1024 * 1024, "bounded consumer result");
    std::fs::write(output.join("result.json"), result).unwrap();
}
