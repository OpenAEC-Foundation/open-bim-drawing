#[path = "point_reload_support/capture.rs"]
mod capture;

use bim_drawing::{
    compare::*,
    output::{ProjectionRole, WorkStatus},
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::{env, fs};

fn pair(v: &Value) -> [f64; 2] {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()]
}

fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) <= 1e-6
}

fn has_owner(line: &ComparisonLine, owner: &str) -> bool {
    !line.contributors.is_empty()
        && line
            .contributors
            .iter()
            .all(|c| capture::object(&c.object.identity) == Some(owner))
}

fn find_old(view: &ComparisonView, spec: &Value) -> Option<PointQuery> {
    let owner = spec["object"].as_str()?;
    let point = pair(&spec["point"]);
    let other = pair(&spec["other"]);
    let mut hits = view.lines.iter().enumerate().filter_map(|(i, l)| {
        if !has_owner(l, owner)
            || (spec["role"].as_str() == Some("cut")) != (l.role == ProjectionRole::Cut)
        {
            return None;
        }
        let [a, b] = l.ends_metres;
        let snap = if spec["snap"].as_str() == Some("midpoint") {
            let first = pair(&spec["first"]);
            let ends_match =
                (near(a, first) && near(b, other)) || (near(b, first) && near(a, other));
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            if !ends_match || !near(mid, point) {
                return None;
            }
            PointSnap::Midpoint
        } else if near(a, point) && near(b, other) {
            PointSnap::Endpoint(LineEnd::Start)
        } else if near(b, point) && near(a, other) {
            PointSnap::Endpoint(LineEnd::End)
        } else {
            return None;
        };
        Some(PointQuery {
            previous_result_id: view.result_id.clone(),
            previous_line: ComparisonLineIndex(i),
            point_metres: point,
            snap,
        })
    });
    let candidate = hits.next()?;
    hits.next().is_none().then_some(candidate)
}

fn lines(v: &ComparisonView) -> Vec<Value> {
    v.lines
        .iter()
        .map(|l| json!({"ends":l.ends_metres,"cut":l.role==ProjectionRole::Cut}))
        .collect()
}

fn object_evidence<'a>(c: &'a capture::Capture, owner: &str) -> Option<&'a ObjectFeatureEvidence> {
    c.features
        .objects
        .iter()
        .find(|f| capture::object(&f.object.identity) == Some(owner))
}

fn visible_coverage(v: &ComparisonView, owner: &str) -> Value {
    json!(v
        .lines
        .iter()
        .filter(|l| has_owner(l, owner))
        .map(|l| l.ends_metres)
        .collect::<Vec<_>>())
}

fn inventory(args: &[std::ffi::OsString]) -> Result<(), Box<dyn std::error::Error>> {
    if args.len() != 4 {
        return Err("usage: --inventory <original.ifc> <cut> <depth> <inventory.json>".into());
    }
    let cut = args[1].to_str().ok_or("cut")?.parse()?;
    let depth = args[2].to_str().ok_or("depth")?.parse()?;
    let c = capture::capture(&fs::read(&args[0])?, "inventory", cut, depth)?;
    let objects: HashMap<_, _> = c.view.objects.iter().map(|o| (&o.key, o)).collect();
    let evidence: HashMap<_, _> = c.features.objects.iter().map(|o| (&o.object, o)).collect();
    let strokes: Vec<_> = c.view.lines.iter().filter_map(|line| {
        let [source] = line.contributors.as_slice() else { return None };
        let owner = capture::object(&source.object.identity)?;
        let object = objects.get(&source.object)?;
        let coverage = match line.role {
            ProjectionRole::Cut => object.cut,
            ProjectionRole::Projected => object.projection,
        };
        let qualified = line.eligibility == LineEligibility::Eligible
            && object.eligibility == LineEligibility::Eligible
            && coverage == WorkStatus::Complete
            && object.projection != WorkStatus::Incomplete
            && object.occlusion != WorkStatus::Incomplete;
        let feature = evidence.get(&source.object);
        Some(json!({
            "object": owner,
            "ends": line.ends_metres,
            "role": if line.role == ProjectionRole::Cut { "cut" } else { "projected" },
            "qualified": qualified,
            "proof": feature.is_some(),
            "box": feature.is_some_and(|f| matches!(f.class, GeometryFeatureClass::CompleteAxisAlignedBox { .. })),
        }))
    }).collect();
    let result = json!({
        "cut": cut, "depth": depth,
        "lines": c.view.lines.len(),
        "completion": format!("{:?}", c.view.completion),
        "preparation": format!("{:?}", c.view.preparation),
        "strokes": strokes,
    });
    fs::write(&args[3], serde_json::to_vec(&result)?)?;
    println!(
        "Inventoried {} projected lines and {} singly attributed strokes",
        c.view.lines.len(),
        strokes.len()
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--inventory") {
        return inventory(&args[1..]);
    }
    if args.len() != 3 {
        return Err(
            "usage: samplehouse_point_reload <original.ifc> <manifest.json> <output-directory>"
                .into(),
        );
    }
    let original = fs::read(&args[0])?;
    let manifest = Path::new(&args[1]);
    let input = manifest.parent().unwrap();
    let output = Path::new(&args[2]);
    let spec: Value = serde_json::from_slice(&fs::read(manifest)?)?;
    let expected_dims = spec["dimensions"].as_array().ok_or("dimensions")?;
    let cut = spec["cut"].as_f64().unwrap_or(1.2);
    let depth = spec["depth"].as_f64().unwrap_or(1.5);
    // This checks the fixture's nominal displacement against the final IFC
    // coordinates. It does not change the resolver's support tolerance.
    let verification_tolerance = spec["verification_tolerance_metres"]
        .as_f64()
        .unwrap_or(1e-6);
    if !verification_tolerance.is_finite() || verification_tolerance <= 0. {
        return Err("Invalid displacement verification tolerance".into());
    }
    let matches_expected = |expected: [f64; 2], actual: [f64; 2]| {
        (expected[0] - actual[0]).hypot(expected[1] - actual[1]) <= verification_tolerance
    };
    let project = spec["project"].as_str().unwrap_or("SampleHouse");
    let storey = spec["storey"].as_str().unwrap_or("begane grond");
    if expected_dims.is_empty()
        || expected_dims
            .iter()
            .any(|d| d["points"].as_array().is_none_or(|p| p.len() != 2))
    {
        return Err("Expected nonempty two-point dimension definitions".into());
    }
    let a = capture::capture(&original, "original", cut, depth)?;
    let policy = capture::policy();
    let mut results = vec![];
    let mut wrong_total = 0;
    let cases = spec["cases"].as_array().ok_or("cases")?;
    let has_followup: HashSet<_> = cases
        .iter()
        .filter_map(|c| c["previous"].as_str())
        .collect();
    let mut accepted: HashMap<_, (capture::Capture, Vec<Option<PointQuery>>)> = HashMap::new();
    for case in cases {
        let name = case["id"].as_str().ok_or("case id")?;
        let label = case["label"].as_str().ok_or("case label")?;
        let candidate = fs::read(input.join(case["file"].as_str().ok_or("case file")?))?;
        // The source identity, frame and projection options are fixed for the
        // whole manifest. Identical bytes can retain the accepted line handles.
        if candidate == original && !case["previous"].is_string() && !has_followup.contains(name) {
            let measures = expected_dims
                .iter()
                .map(|dim| {
                    let points = dim["points"].as_array().unwrap().iter().map(|point| {
                        if !point["object"].is_null() && find_old(&a.view, point).is_none() {
                            return Err("Baseline measurement does not bind to the accepted projection");
                        }
                        let p = pair(&point["point"]);
                        Ok(json!({"before":p,"after":p,"expected":p,"object":point["object"],
                            "status":"retained","reason":"Bestaande projectie hergebruikt","old_match":true}))
                    }).collect::<Result<Vec<_>, _>>()?;
                    Ok(json!({"id":dim["id"],"label":dim["label"],"points":points}))
                })
                .collect::<Result<Vec<Value>, &str>>()?;
            let retained = 2 * measures.len();
            println!("{name}: reused the accepted projection and retained {retained} points");
            results.push(json!({"id":name,"label":label,"after":lines(&a.view),
                "completion":format!("{:?}",a.view.completion),"preparation":format!("{:?}",a.view.preparation),
                "warnings":a.warnings,"measures":measures,"counts":{"retained":retained},"old_matches":retained,
                "analyses":0,"reused_accepted":true}));
            continue;
        }
        let b = match capture::capture(&candidate, name, cut, depth) {
            Ok(b) if name != "invalid" => b,
            Ok(_) => return Err("Invalid IFC unexpectedly projected".into()),
            Err(e) if name == "invalid" => {
                results.push(
                    json!({"id":name,"label":label,"error":e,"after":lines(&a.view),"measures":[]}),
                );
                continue;
            }
            Err(e) => return Err(format!("{name}: {e}").into()),
        };
        let mut compare = AssociationComparison::new(
            &a.view,
            &b.view,
            Some(&a.features),
            Some(&b.features),
            &policy,
        )?;
        let whole = compare_feature_views(
            &a.view,
            &b.view,
            Some(&a.features),
            Some(&b.features),
            &policy,
        )?;
        let whole: HashMap<_, _> = whole.matches.iter().map(|m| (m.previous.0, m)).collect();
        let displacement = case["delta"].as_f64().unwrap_or(0.);
        let affected = case["object"].as_str();
        let replaced = case["replaced"].as_str();
        let mut counts = BTreeMap::<&str, usize>::new();
        let mut old_count = 0;
        let mut measures = vec![];
        let previous_name = case["previous"].as_str();
        let previous_step = previous_name
            .map(|from| {
                accepted
                    .get(from)
                    .ok_or("missing accepted intermediate revision")
            })
            .transpose()?;
        let mut sequence = previous_step
            .map(|(previous, _)| {
                AssociationComparison::new(
                    &previous.view,
                    &b.view,
                    Some(&previous.features),
                    Some(&b.features),
                    &policy,
                )
            })
            .transpose()?;
        let needs_next = has_followup.contains(name);
        let mut next_queries = Vec::new();
        let mut sequence_results = Vec::new();
        for dim in expected_dims {
            let mut rows = vec![];
            for point in dim["points"].as_array().ok_or("points")? {
                let p = pair(&point["point"]);
                let Some(owner) = point["object"].as_str() else {
                    *counts.entry("retained").or_default() += 1;
                    old_count += 1;
                    rows.push(json!({"before":p,"after":p,"expected":p,"status":"retained","reason":"Vast tekenpunt","old_match":true}));
                    continue;
                };
                let hidden = case["hidden"]["object"].as_str() == Some(owner) && {
                    let lo = pair(&case["hidden"]["bounds"][0]);
                    let hi = pair(&case["hidden"]["bounds"][1]);
                    (0..2).all(|i| p[i] >= lo[i] && p[i] <= hi[i])
                };
                let delta = case["moves"].get(owner).map(pair).unwrap_or_else(|| {
                    if affected == Some(owner) {
                        [displacement, 0.]
                    } else {
                        [0., 0.]
                    }
                });
                let expected = (!hidden
                    && replaced != Some(owner)
                    && point["expect_open_after_regeneration"].as_bool() != Some(true))
                .then_some([p[0] + delta[0], p[1] + delta[1]]);
                let old_query = find_old(&a.view, point);
                let old_match = old_query
                    .as_ref()
                    .is_some_and(|q| whole.contains_key(&q.previous_line.0));
                if old_match {
                    old_count += 1;
                }
                let (actual, status, reason) = match old_query
                    .as_ref()
                    .map(|q| compare.resolve_point(q))
                    .transpose()?
                {
                    Some(PointOutcome::Resolved {
                        point_metres,
                        current_line,
                        ..
                    }) => {
                        let right = expected.is_some_and(|e| matches_expected(e, point_metres))
                            && b.view.lines[current_line.0]
                                .contributors
                                .iter()
                                .any(|source| {
                                    capture::object(&source.object.identity) == Some(owner)
                                });
                        let status = if !right {
                            "wrong"
                        } else if near(p, point_metres) {
                            "retained"
                        } else {
                            "moved"
                        };
                        (
                            Some(point_metres),
                            status,
                            format!(
                                "Broncontrole geslaagd op {} {}",
                                match b.view.lines[current_line.0].role {
                                    ProjectionRole::Cut => "snijlijn",
                                    ProjectionRole::Projected => "projectielijn",
                                },
                                current_line.0 + 1
                            ),
                        )
                    }
                    Some(PointOutcome::Unresolved(reason)) => {
                        let status = if expected.is_none() {
                            "safe_unresolved"
                        } else {
                            "unresolved"
                        };
                        let label = if reason == PointRefusal::ChangedObject
                            && owner == affected.unwrap_or("")
                        {
                            format!(
                                "{reason:?} · plaatsingswijziging bekend, vormbewijs niet gelijk"
                            )
                        } else {
                            format!("{reason:?}")
                        };
                        (None, status, label)
                    }
                    None => (
                        None,
                        "unresolved",
                        "Oude projectielijn onvoldoende uniek gevonden".into(),
                    ),
                };
                if affected == Some(owner) && needs_next {
                    let next = if status == "moved" {
                        let query = old_query.as_ref().unwrap();
                        let PointOutcome::Resolved {
                            point_metres,
                            current_line,
                            ..
                        } = compare.resolve_point(query)?
                        else {
                            return Err("Inconsistent repeated point query".into());
                        };
                        let current = &b.view.lines[current_line.0];
                        let [start, end] = current.ends_metres;
                        let snap = if near(point_metres, end) && query.snap != PointSnap::Midpoint {
                            PointSnap::Endpoint(LineEnd::End)
                        } else if near(point_metres, start) && query.snap != PointSnap::Midpoint {
                            PointSnap::Endpoint(LineEnd::Start)
                        } else if current.role == ProjectionRole::Cut
                            && query.snap != PointSnap::Midpoint
                        {
                            PointSnap::OnLine
                        } else {
                            query.snap
                        };
                        Some(PointQuery {
                            previous_result_id: b.view.result_id.clone(),
                            previous_line: current_line,
                            point_metres,
                            snap,
                        })
                    } else {
                        None
                    };
                    next_queries.push(next);
                }
                if affected == Some(owner) {
                    if let (Some(sequence), Some((_, queries))) = (sequence.as_mut(), previous_step)
                    {
                        let previous = queries
                            .get(sequence_results.len())
                            .ok_or("missing sequential anchor")?;
                        let outcome = previous
                            .as_ref()
                            .map(|q| sequence.resolve_point(q))
                            .transpose()?;
                        let final_point = match &outcome {
                            Some(PointOutcome::Resolved {
                                point_metres,
                                current_line,
                                ..
                            }) => {
                                if !expected.is_some_and(|e| matches_expected(e, *point_metres))
                                    || !b.view.lines[current_line.0].contributors.iter().any(
                                        |source| {
                                            capture::object(&source.object.identity) == Some(owner)
                                        },
                                    )
                                {
                                    wrong_total += 1;
                                }
                                Some(*point_metres)
                            }
                            _ => None,
                        };
                        sequence_results.push(json!({"from":previous.as_ref().map(|q|q.point_metres),
                            "to":final_point,"expected":expected,"outcome":format!("{outcome:?}")}));
                    }
                }
                *counts.entry(status).or_default() += 1;
                rows.push(
                    json!({"before":p,"after":actual,"expected":expected,"object":owner,
                    "status":status,"reason":reason,"old_match":old_match}),
                );
            }
            measures.push(json!({"id":dim["id"],"label":dim["label"],"points":rows}));
        }
        let wrong = counts.get("wrong").copied().unwrap_or_default();
        wrong_total += wrong;
        let motion_evidence = affected.map(|owner| {
            let previous = object_evidence(&a, owner);
            let current = object_evidence(&b, owner);
            let certificates = previous.zip(current);
            json!({
                "previous": previous.is_some(),
                "current": current.is_some(),
                "equal_digest": certificates.map(|(a,b)| a.normalized_shape_digest == b.normalized_shape_digest),
                "equal_orientation": certificates.map(|(a,b)| a.source_orientation == b.source_orientation),
                "bounds_before": previous.map(|o| o.bounds_metres),
                "bounds_after": current.map(|o| o.bounds_metres),
            })
        });
        let (old_intervals, new_intervals) = if case["hidden"].is_object() {
            let owner = case["hidden"]["object"].as_str().unwrap();
            (
                visible_coverage(&a.view, owner),
                visible_coverage(&b.view, owner),
            )
        } else {
            (Value::Null, Value::Null)
        };
        println!(
            "{name}: {counts:?}; {} object analyses; evidence {motion_evidence:?}",
            compare.analyzed_occurrences()
        );
        results.push(json!({"id":name,"label":label,"after":lines(&b.view),"completion":format!("{:?}",b.view.completion),
            "preparation":format!("{:?}",b.view.preparation),"warnings":b.warnings,"measures":measures,"counts":counts,"old_matches":old_count,
            "analyses":compare.analyzed_occurrences(),"motion_evidence":motion_evidence,
            "old_target_intervals":old_intervals,"new_target_intervals":new_intervals,
            "sequence":sequence_results,"sequence_from":previous_name,"target":affected.or(replaced).or_else(|| case["hidden"]["object"].as_str())}));
        if needs_next {
            accepted.insert(name, (b, next_queries));
        }
    }
    fs::create_dir_all(output)?;
    fs::write(
        output.join("results.json"),
        serde_json::to_vec(&json!({
            "before":lines(&a.view),"warnings":a.warnings,"preparation":format!("{:?}",a.view.preparation),"cut":cut,"depth":depth,"cases":results,"wrong":wrong_total,
            "project":project,"storey":storey,"dimension_count":expected_dims.len(),
            "point_policy":"source-point-continuity/1","verification_tolerance_metres":verification_tolerance,
        }))?,
    )?;
    if wrong_total != 0 {
        return Err(format!("{wrong_total} invalid point associations").into());
    }
    Ok(())
}
