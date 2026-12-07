use super::*;
fn oracle(id: &str) -> Option<Vec<Line>> {
    Some(match id {
        "horizontal-cylinder-24" => rectangle(0., -1., 3., 2.),
        "ring-hole" => [rectangle(0., 0., 4., 4.), rectangle(1., 1., 2., 2.)].concat(),
        "real-1mm-gap" => [rectangle(0., 0., 1., 1.), rectangle(1.001, 0., 1., 1.)].concat(),
        "roof-interior-ridge" => {
            let mut p = rectangle(0., 0., 4., 2.);
            p.push([[0., 1.], [4., 1.]]);
            p
        }
        "box-whole-band" | "box-clipped-no-caps" => rectangle(0., 0., 4., 2.),
        "repeated-placements" => [rectangle(0., 0., 2., 1.), rectangle(3., 0., 2., 1.)].concat(),
        "ramp-clipped" => vec![
            [[0., 0.], [1., 0.]],
            [[0., 1.], [1., 1.]],
            [[0., 0.], [0., 1.]],
        ],
        "edge-on-control" | "near-edge-on-control" => vec![[[0., 0.], [2., 0.]]],
        "ramp"
        | "crossing"
        | "occluder"
        | "self-occluder"
        | "subpixel-occluder"
        | "stacked-surfaces"
        | "tied-surfaces"
        | "coplanar-contact"
        | "mm-rebased"
        | "equal-id-two-sources" => rectangle(0., 0., 2., 1.),
        _ => return None,
    })
}
fn slots_preserved(candidates: &[Candidate], visible: &[RawSegment]) -> bool {
    visible.iter().all(|s| {
        s.contributors.len() == 1
            && candidates
                .get(s.contributors[0].0)
                .is_some_and(|c| s.ends.iter().all(|&p| on_segment(p, c.ends)))
    })
}
fn source_visibility(
    r: &ProjectionRequest<'_>,
    id: &str,
    candidates: &[Candidate],
    visible: &[RawSegment],
) -> Value {
    if id != "equal-id-two-sources" {
        return Value::Null;
    }
    let mut records = vec![];
    for object in [0, 1] {
        let lines = visible
            .iter()
            .filter(|s| {
                s.contributors.len() == 1
                    && candidates
                        .get(s.contributors[0].0)
                        .is_some_and(|c| c.faces.iter().all(|f| f.object == object))
            })
            .map(|s| uv(s.ends))
            .collect::<Vec<_>>();
        let measure = coverage_measure(&rectangle(0., 0., 2., 1.), &lines, None, 1e-4);
        let source = r.input.scene.object(ObjectHandle(object)).unwrap().source.0;
        records.push(json!({"object":object,"source":source,"measure":measure}));
    }
    json!({"matches":records.iter().all(|r|r["measure"]["matches"]==true && r["object"]==r["source"]),"objects":records})
}
fn raster_parameters(
    evaluation: &VisibilityEvaluation,
    ends: &[[P3; 2]],
) -> (Option<f64>, Option<f64>, f64) {
    if let VisibilityEvaluation::DepthRaster(record) = evaluation {
        let pixel = record.pixel_metres;
        let step = ends
            .iter()
            .map(|&s| length(s) / (length(s) / pixel * 1.5).ceil().max(1.))
            .fold(0., f64::max);
        (
            Some(pixel),
            Some(record.depth_bias_metres),
            3. * pixel + step,
        )
    } else {
        (None, None, 0.)
    }
}
fn segment_json(lines: &[RawSegment]) -> Value {
    json!(lines
        .iter()
        .map(
            |s| json!({"ends":s.ends,"slots":s.contributors.iter().map(|i|i.0).collect::<Vec<_>>()})
        )
        .collect::<Vec<_>>())
}
fn depth_surplus(id: &str, visible: &[RawSegment]) -> Option<f64> {
    let expected = |x: f64| match id {
        "ramp" | "mm-rebased" | "ramp-clipped" | "edge-on-control" => Some(1. + x),
        "crossing" | "occluder" | "self-occluder" | "subpixel-occluder" => {
            Some((1. + x).min(3. - x))
        }
        "stacked-surfaces" => Some(1.),
        _ => None,
    };
    let mut max: Option<f64> = None;
    for s in visible {
        for t in [0., 0.5, 1.] {
            let p = lerp(s.ends, t);
            if let Some(d) = expected(p[0]) {
                max = Some(max.unwrap_or(0.).max((p[2] - d).max(0.)));
            }
        }
    }
    max
}
fn run_case(p: &Value, raw: &str) -> Value {
    use std::time::Instant;
    let id = p["id"].as_str().unwrap();
    with_request(p, |r| {
        let wanted = oracle(id);
        let mut table = crate::engine::source::build_tables(r.input.scene);
        let cut = crate::engine::cut::cut(r, &mut table).unwrap();
        let start = Instant::now();
        let baseline = crate::engine::edges::feature_edges(r, &mut table).unwrap();
        let baseline_candidates = baseline.segments.len();
        let baseline_raw: Vec<_> = baseline.segments.iter().map(|s| s.ends).collect();
        let baseline_visible = visibility::visible(r, baseline.segments).unwrap();
        let baseline_ms = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let helper = super::super::super::evaluate(raw.as_bytes()).unwrap();
        let helper_visibility_ms = start.elapsed().as_secs_f64() * 1000.;
        let mut row = json!({"id":id,"input_packet_utf8":raw,"direct_status":"Unsupported","direct_error":null,
            "oracle":wanted,"helper_input_kind":p["input_kind"],"helper_mode":p["mode"],"helper_status":helper["status"],
            "helper_visible":helper["visible"],"helper_rings":p["rings"],"helper_selected_scope":p["scope"],
            "helper_historical_generation_ms":p["indicative_elapsed_ms"],"helper_current_validation_visibility_ms":helper_visibility_ms,
            "baseline_candidates":baseline_candidates,"baseline_visible":segment_json(&baseline_visible.stage.segments),"baseline_ms":baseline_ms,
            "cut_lines":segment_json(&cut.segments),"cut_objects":cut.segments.iter().map(|s|s.contributors.iter().map(|i|table.attributions[i.0].origin.object.0).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "direct_candidates":null,"direct_visible":null,"support_certificate":null,"tokens_preserved":null,"source_visibility":null,"direct_measure":null,"baseline_measure":null,"helper_measure":null,
            "direct_raw_measure":null,"baseline_raw_measure":null,"helper_raw_measure":null,"helper_outline_measure":null});
        let hidden = if p["expected"]["hidden_x"].is_null() {
            None
        } else {
            Some(array(&p["expected"]["hidden_x"]).unwrap())
        };
        let geometry = |lines: &[RawSegment]| {
            cut.segments
                .iter()
                .chain(lines)
                .map(|s| uv(s.ends))
                .collect::<Vec<_>>()
        };
        if let Some(wanted) = &wanted {
            let (_, _, baseline_tolerance) =
                raster_parameters(&baseline_visible.evaluation, &baseline_raw);
            row["baseline_measure"] = coverage_measure(
                wanted,
                &geometry(&baseline_visible.stage.segments),
                hidden,
                baseline_tolerance,
            );
            row["baseline_raw_measure"] = coverage_measure(
                wanted,
                &baseline_raw.iter().map(|&s| uv(s)).collect::<Vec<_>>(),
                None,
                1e-4,
            );
            let helper_raw = p["candidates"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| uv(endpoints(&s["ends"]).unwrap()))
                .collect::<Vec<_>>();
            row["helper_raw_measure"] = coverage_measure(wanted, &helper_raw, None, 1e-4);
            let mut outline = vec![];
            for ring in p["rings"].as_array().unwrap() {
                let ring = ring.as_array().unwrap();
                for i in 0..ring.len() {
                    outline.push([
                        array(&ring[i]).unwrap(),
                        array(&ring[(i + 1) % ring.len()]).unwrap(),
                    ]);
                }
            }
            row["helper_outline_measure"] = coverage_measure(wanted, &outline, None, 1e-4);
            if helper["status"] != "NotAttempted" {
                let lines = helper["visible"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| uv(endpoints(&s["ends"]).unwrap()))
                    .collect::<Vec<_>>();
                row["helper_measure"] = coverage_measure(
                    wanted,
                    &lines,
                    hidden,
                    helper["boundary_tolerance_metres"].as_f64().unwrap(),
                );
            }
        }
        let start = Instant::now();
        let candidates = match derive(r, CANDIDATE_LIMIT) {
            Ok(c) => c,
            Err(e) => {
                row["direct_error"] = json!(e);
                return row;
            }
        };
        assert!(
            candidates.iter().all(|c| support_valid(r, c)),
            "source certificate {id}"
        );
        row["direct_generation_certificate_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
        let raw_candidates = candidates
            .iter()
            .enumerate()
            .map(|(i, c)| RawSegment {
                ends: c.ends,
                contributors: vec![AttributionIndex(i)],
            })
            .collect();
        let start = Instant::now();
        let visible = visibility::visible(r, raw_candidates).unwrap();
        row["direct_visibility_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
        let (pixel, bias, tolerance) = raster_parameters(
            &visible.evaluation,
            &candidates.iter().map(|c| c.ends).collect::<Vec<_>>(),
        );
        if let Some(wanted) = &wanted {
            row["direct_measure"] = coverage_measure(
                wanted,
                &geometry(&visible.stage.segments),
                hidden,
                tolerance,
            );
            row["direct_raw_measure"] = coverage_measure(
                wanted,
                &candidates.iter().map(|c| uv(c.ends)).collect::<Vec<_>>(),
                None,
                1e-4,
            );
        }
        row["direct_status"] = json!("Computed");
        row["support_certificate"] = if candidates.is_empty() {
            Value::Null
        } else {
            json!(true)
        };
        let source_measure = source_visibility(r, id, &candidates, &visible.stage.segments);
        row["tokens_preserved"] = json!(
            slots_preserved(&candidates, &visible.stage.segments)
                && source_measure["matches"] != false
        );
        row["source_visibility"] = source_measure;
        row["pixel_m"] = json!(pixel);
        row["depth_bias_m"] = json!(bias);
        row["direct_visible_depth_surplus_m"] = json!(depth_surplus(id, &visible.stage.segments));
        row["visibility_depth_status"] = json!(match depth_surplus(id, &visible.stage.segments) {
            None => "NotMeasured",
            Some(error) if error > bias.unwrap_or(0.) + 1e-5 => "KnownRasterLeak",
            Some(_) => "WithinRecordedBias",
        });
        row["direct_visible"] = segment_json(&visible.stage.segments);
        row["direct_candidates"]=json!(candidates.iter().map(|c| json!({"original":c.original,"ends":c.ends,"kinds":c.kinds,
            "faces":c.faces.iter().map(|f|json!({"object":f.object,"source":r.input.scene.object(ObjectHandle(f.object)).unwrap().source.0,"mesh":f.mesh,"triangle":f.ordinal,"placement":{"scale":f.placement.metres_per_unit,"linear":f.placement.linear,"translation":f.placement.translation_metres},"declarations":f.declarations,"points":f.points,"normal":f.normal})).collect::<Vec<_>>()
        })).collect::<Vec<_>>());
        row
    })
}
#[test]
fn cylinder_hole_roof_and_cut_follow_independent_line_expectations() {
    for id in [
        "horizontal-cylinder-24",
        "ring-hole",
        "roof-interior-ridge",
        "box-clipped-no-caps",
    ] {
        let raw = std::fs::read_to_string(packet_path(id)).unwrap();
        let p = serde_json::from_str(&raw).unwrap();
        let row = run_case(&p, &raw);
        assert_eq!(
            row["direct_status"], "Computed",
            "{id}: {}",
            row["direct_error"]
        );
        assert_eq!(
            row["direct_measure"]["matches"], true,
            "{id}: {}",
            row["direct_measure"]
        );
        assert_eq!(row["tokens_preserved"], true);
    }
}
#[test]
fn coincident_source_coverage_rejects_omitted_or_relabelled_source() {
    with_request(&fixture("equal-id-two-sources"), |r| {
        let cs = derive(r, CANDIDATE_LIMIT).unwrap();
        for relabel in [false, true] {
            let raw = cs
                .iter()
                .enumerate()
                .map(|(i, c)| RawSegment {
                    ends: c.ends,
                    contributors: vec![AttributionIndex(i)],
                })
                .collect();
            let mut visible = visibility::visible(r, raw).unwrap().stage.segments;
            if relabel {
                for s in &mut visible {
                    if s.contributors[0].0 >= 4 {
                        s.contributors[0].0 -= 4;
                    }
                }
            } else {
                visible.retain(|s| s.contributors[0].0 < 4);
            }
            assert!(slots_preserved(&cs, &visible));
            assert_eq!(
                source_visibility(r, "equal-id-two-sources", &cs, &visible)["matches"],
                false
            );
        }
    });
}
#[test]
fn independent_route_measurements_survive_direct_refusal() {
    let raw = std::fs::read_to_string(packet_path("tied-surfaces")).unwrap();
    let row = run_case(&serde_json::from_str(&raw).unwrap(), &raw);
    assert_eq!(row["direct_status"], "Unsupported");
    assert_eq!(row["baseline_measure"]["coverage"], 0.);
    assert_eq!(row["helper_measure"]["coverage"], 1.);
}
#[test]
fn raw_coverage_is_separate_from_visible_coverage() {
    let raw = std::fs::read_to_string(packet_path("horizontal-cylinder-24")).unwrap();
    let row = run_case(&serde_json::from_str(&raw).unwrap(), &raw);
    assert_eq!(row["direct_raw_measure"]["coverage"], 1.);
    assert_eq!(row["baseline_raw_measure"]["coverage"], 0.4);
    assert_eq!(row["helper_raw_measure"]["coverage"], 1.);
}
#[test]
fn correct_uv_coverage_does_not_hide_raster_depth_leaks() {
    let raw = std::fs::read_to_string(packet_path("crossing")).unwrap();
    let row = run_case(&serde_json::from_str(&raw).unwrap(), &raw);
    assert_eq!(row["direct_measure"]["matches"], true);
    assert!(row["direct_visible_depth_surplus_m"].as_f64().unwrap() > 1.9);
    assert_eq!(row["visibility_depth_status"], "KnownRasterLeak");
}
#[test]
#[ignore = "Explicit fresh frozen direct silhouette comparison"]
fn emit_comparison() {
    use std::{fs, path::PathBuf};
    let directory = PathBuf::from(
        std::env::var_os("BIM_DRAWING_SILHOUETTE_RUN_DIR").expect("fresh run directory"),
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
    let freeze: Value =
        serde_json::from_slice(&fs::read(directory.with_extension("freeze.json")).unwrap())
            .unwrap();
    fs::create_dir(&directory).unwrap();
    let mut rows = vec![];
    for id in freeze["case_ids"].as_array().unwrap() {
        let id = id.as_str().unwrap();
        assert!(id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        let path = packet_path(id);
        assert!(fs::metadata(&path).unwrap().len() < 8 * 1024 * 1024);
        let raw = fs::read_to_string(path).unwrap();
        let p: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(p["id"], id);
        let mut row = run_case(&p, &raw);
        row["run_id"] = freeze["run_id"].clone();
        if matches!(
            id,
            "horizontal-cylinder-24"
                | "ring-hole"
                | "crossing"
                | "occluder"
                | "roof-interior-ridge"
                | "box-clipped-no-caps"
                | "equal-id-two-sources"
        ) {
            fs::write(
                directory.join(format!("{id}.svg")),
                super::figures::svg(&row),
            )
            .unwrap();
        }
        rows.push(row);
    }
    let bytes = serde_json::to_vec_pretty(
        &json!({"schema":"direct-silhouette-result-v1","run_id":freeze["run_id"],"cases":rows}),
    )
    .unwrap();
    assert!(bytes.len() <= 8 * 1024 * 1024);
    fs::write(directory.join("result.json"), bytes).unwrap();
}
