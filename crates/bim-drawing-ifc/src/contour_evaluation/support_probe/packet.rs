use super::*;
use serde_json::{json, Value};
fn persistent(p: &PersistentId) -> Value {
    json!({"scheme":p.scheme,"value":p.value})
}
fn identity(p: &Identity) -> Value {
    match p {
        Identity::Persistent(p) => json!({"kind":"persistent","id":persistent(p)}),
        Identity::SnapshotLocal(s) => json!({"kind":"local","value":s}),
    }
}
fn placement(p: &Placement) -> Value {
    json!({"metres_per_unit":p.metres_per_unit,"linear":p.linear,"translation":p.translation_metres})
}
pub(super) fn case_packet(case: &fixtures::Case, run: &str) -> Value {
    let c = catalogue::build_catalogue(
        &request(&case.scene, &case.view, &options()),
        case.scene.group(0),
        case.mode,
        &ProbeLimits::default(),
    )
    .unwrap();
    let (helper, rings) = catalogue::outline(&c);
    let edges: Vec<[P2; 2]> = rings
        .iter()
        .flat_map(|r| (0..r.len()).map(|i| [r[i], r[(i + 1) % r.len()]]))
        .collect();
    let recovery = if let Some(direct) = &case.direct {
        lift::recover_edges(&c, direct, &ProbeLimits::default())
    } else {
        lift::recover_support(&c, &rings, &ProbeLimits::default())
    };
    let actual_edges = case.direct.as_ref().unwrap_or(&edges);
    let mut depth_error: Option<f64> = None;
    for span in &recovery.spans {
        for t in [0., 0.5, 1.] {
            let p: P3 =
                std::array::from_fn(|k| span.ends[0][k] + t * (span.ends[1][k] - span.ends[0][k]));
            if let Some(expected) = case.expected_depth([p[0], p[1]]) {
                depth_error = Some(depth_error.unwrap_or(0.).max((expected - p[2]).abs()));
            }
        }
    }
    let certificate = recovery.supports.iter().all(|s| {
        [(&s.weights, &s.near), (&s.far_weights, &s.far)]
            .iter()
            .all(|(ws, points)| {
                ws.iter().zip(*points).all(|(w, p)| {
                    w.iter().all(|v| *v >= 0. && v.is_finite())
                        && (w.iter().sum::<f64>() - 1.).abs() < 1e-10
                        && (0..3).all(|k| {
                            ((0..3)
                                .map(|i| w[i] * c.triangles[s.triangle].points[i][k])
                                .sum::<f64>()
                                - p[k])
                                .abs()
                                < 1e-9
                        })
                })
            })
    });
    let measured = !recovery.supports.is_empty() && recovery.failure.is_none();
    let certificate_measurement = measured.then_some(certificate);
    let uv_error = measured.then(|| {
        recovery
            .supports
            .iter()
            .map(|s| s.residual)
            .fold(0., f64::max)
    });
    let nominal_rings = match case.id.as_str() {
        "ring-hole" => Some(super::super::fixtures::ring().expected),
        "real-1mm-gap" => Some(super::super::fixtures::gap().expected),
        _ => None,
    };
    let unresolved: Vec<_> = recovery
        .unresolved
        .iter()
        .map(|u| json!({"edge":u.edge,"interval":u.interval,"reason":u.reason}))
        .collect();
    let failure = recovery.failure.map(|e| format!("{e:?}"));
    let supports:Vec<_>=recovery.supports.iter().map(|s|json!({"edge":s.edge,"triangle":s.triangle,"interval":s.interval,"near":s.near,"far":s.far,"weights":s.weights,"far_weights":s.far_weights,"uv_residual":s.residual,"depth_error":s.depth_error,"edge_on":s.edge_on})).collect();
    let spans: Vec<_> = recovery
        .spans
        .iter()
        .map(|s| json!({"edge":s.edge,"interval":s.interval,"ends":s.ends,"supports":s.supports}))
        .collect();
    let candidates =
        if helper == "Contours" && case.direct.is_none() && failure.is_none() && certificate {
            spans.clone()
        } else {
            vec![]
        };
    let scene = &case.scene;
    let source_fidelity=super::super::ifc_cases::cases().iter().find(|old|old.id==case.id).map(|old| {
        let wanted=super::super::compare::spans(&old.expected);let actual=super::super::compare::spans(&rings);
        json!({"expected_boundary_coverage":super::super::compare::coverage(&wanted,&actual,1e-4),"expected_area":super::super::compare::filled_area(&old.expected),"prepared_footprint_area":super::super::compare::filled_area(&rings)})
    });
    json!({"schema":"contour-support-probe-v1","run_id":run,"id":case.id,"ifclite":"30.0.0","mode":format!("{:?}",c.mode),"input_kind":if case.direct.is_some() {"DirectLiftingControl"} else {"IFCliteContours"},
        "scene":{"revision":scene.revision,"frame_id":persistent(&scene.frame_id),"origin":scene.origin,
            "sources":scene.sources.iter().map(|s|json!({"id":persistent(&s.identity),"revision":s.revision})).collect::<Vec<_>>(),
            "objects":scene.objects.iter().map(|o|json!({"source":o.source.0,"identity":identity(&o.identity)})).collect::<Vec<_>>(),
            "meshes":scene.positions.iter().zip(&scene.indices).map(|(p,i)|json!({"positions":p,"indices":i})).collect::<Vec<_>>(),
            "batches":scene.batches.iter().map(|b|json!({"mesh":b.mesh,"object":b.object,"triangles":[b.triangles.start,b.triangles.end],"placement":placement(&b.placement),"part":b.part.as_ref().map(identity),"project":b.project,"occlude":b.occlude,"style":b.style})).collect::<Vec<_>>()},
        "view":{"origin":case.view.frame.origin_metres,"depth":case.view.depth_metres},"helper_status":helper,"rings":rings,"edges":actual_edges,
        "scope":{"source":persistent(&c.source.identity),"revision":c.source.revision,"object":identity(&c.object),"source_handle":c.scope.source.0,"object_handle":c.scope.object.0,"batches":c.scope.batches.iter().map(|b|b.0).collect::<Vec<_>>(),"frame":persistent(&c.frame.coordinate_system),"origin":c.frame.origin_metres},
        "triangles":c.triangles.iter().map(|t|json!({"points":t.points,"mesh":t.origin.mesh.0,"ordinal":t.origin.ordinal,"placement":placement(&t.origin.placement),"declarations":t.origin.declarations.iter().map(|b|b.0).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "recovery":{"failure":failure,"unresolved":unresolved,"spans":spans,"supports":supports,"certificate_valid":certificate_measurement,"oracle_depth_error":depth_error,"uv_error":uv_error,"pair_checks":recovery.pairs,"depth_pair_checks":recovery.crossings,"source_triangles":c.triangles.len(),"helper_triangles":c.helper.len(),"conversion_error":c.conversion},
        "candidates":candidates,"expected":{"hidden_x":case.hidden,"subpixel":case.subpixel,
            "helper_status":if case.direct.is_some() || case.id=="box-clipped-no-caps" {"Empty"} else {"Contours"},
            "recovery":if case.id=="near-edge-on-control" {"Unresolved"} else if case.id=="box-clipped-no-caps" {"NoContour"} else {"Complete"},"failure":null,
            "unresolved_reasons":if case.id=="near-edge-on-control" {vec!["ill-conditioned projected surface"]} else {vec![]},
            "nominal_rings":nominal_rings},"source_fidelity":source_fidelity})
}
#[test]
fn packet_preserves_nonzero_view_origin_and_applies_placement_once() {
    let c = fixtures::rebased_case();
    let p = case_packet(&c, "test-run");
    assert_eq!(p["schema"], "contour-support-probe-v1");
    assert_eq!(
        p["scene"]["batches"][0]["placement"]["metres_per_unit"],
        0.001
    );
    assert_eq!(p["view"]["origin"][2], 3e9 + 4.);
    assert!(p["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s["ends"][0][2] == 1.));
}
#[test]
fn faithful_mapping_does_not_claim_ifc_accuracy() {
    let case = fixtures::cases()
        .into_iter()
        .find(|c| c.id == "ifc-placed-walls-40")
        .unwrap();
    let p = case_packet(&case, "independent-accuracy");
    assert_eq!(p["recovery"]["certificate_valid"], true);
    assert_eq!(p["recovery"]["oracle_depth_error"], 0.);
    assert!((p["source_fidelity"]["expected_area"].as_f64().unwrap() - 0.8).abs() < 1e-8);
    assert!(
        (p["source_fidelity"]["prepared_footprint_area"]
            .as_f64()
            .unwrap()
            - 1.)
            .abs()
            < 1e-8
    );
    assert!(
        p["source_fidelity"]["expected_boundary_coverage"]
            .as_f64()
            .unwrap()
            < 0.1
    );
}

#[test]
fn uncomputed_support_is_not_a_zero_error_certificate() {
    for case in fixtures::cases().iter().filter(|c| {
        matches!(
            c.id.as_str(),
            "near-edge-on-control" | "box-clipped-no-caps"
        )
    }) {
        let p = case_packet(case, "uncomputed");
        assert!(p["recovery"]["certificate_valid"].is_null());
        assert!(p["recovery"]["uv_error"].is_null());
    }
}
