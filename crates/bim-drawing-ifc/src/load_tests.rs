use crate::*;

#[test]
fn source_revision_can_be_checked_before_geometry_is_loaded() {
    assert_eq!(
        ifc_source_revision(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn comparison_quality_localizes_only_complete_failure_coverage() {
    use ifc_lite_geometry::{GeometryDiagnostics, WorstHost};
    let host = |id| WorstHost {
        product_id: id,
        ifc_type: "IFCWALL".into(),
        openings: 1,
        csg_failures: 1,
        first_failure_label: Some("kernel".into()),
        bbox: None,
        triangle_count: None,
    };
    let mut stats = ifc_lite_processing::ProcessingStats {
        total_csg_failures: 2,
        products_with_failures: 2,
        geometry_diagnostics: Some(GeometryDiagnostics {
            total_csg_failures: 2,
            products_with_failures: 2,
            worst_hosts: vec![host(40), host(41)],
            ..Default::default()
        }),
        ..Default::default()
    };
    let quality = load::geometry_quality(&stats);
    assert!(!quality.unlocalized);
    assert_eq!(
        quality.affected_step_ids.into_iter().collect::<Vec<_>>(),
        vec![40, 41]
    );
    stats
        .geometry_diagnostics
        .as_mut()
        .unwrap()
        .worst_hosts
        .pop();
    assert!(load::geometry_quality(&stats).unlocalized);
    stats
        .geometry_diagnostics
        .as_mut()
        .unwrap()
        .worst_hosts
        .push(host(40));
    assert!(
        load::geometry_quality(&stats).unlocalized,
        "duplicate details do not cover the second object"
    );
    stats.geometry_diagnostics.as_mut().unwrap().worst_hosts = vec![host(40), host(41)];
    stats.degenerate_triangles_dropped = 1;
    assert!(load::geometry_quality(&stats).unlocalized);
    assert!(
        !load::geometry_quality(&ifc_lite_processing::ProcessingStats {
            geometry_diagnostics: Some(GeometryDiagnostics {
                hosts_with_openings: 1,
                silent_no_ops: 1,
                ..Default::default()
            }),
            ..Default::default()
        })
        .unlocalized,
        "informational diagnostics alone are not a reuse failure"
    );
}
#[test]
fn failure_details_and_nonfatal_geometry_loss_survive() {
    let stats = ifc_lite_processing::ProcessingStats {
        total_csg_failures: 2,
        products_with_failures: 3,
        refused_input_elements: 4,
        refused_prepass_records: 5,
        degenerate_triangles_dropped: 6,
        ..Default::default()
    };
    let e = load::validate_backend(Some(8), &stats).unwrap_err();
    assert!(
        e.message.contains("8")
            && e.message.contains("total_csg_failures: 2")
            && e.message.contains("degenerate_triangles_dropped: 6")
    );
    let e = load::validate_backend(None, &stats).unwrap_err();
    assert!(
        e.message.contains("products_with_failures: 3")
            && e.message.contains("refused_input_elements: 4")
    );
    let warnings = load::backend_diagnostics(&ifc_lite_processing::ProcessingStats {
        degenerate_triangles_dropped: 6,
        ..Default::default()
    });
    assert!(warnings
        .iter()
        .any(|d| d.code == "ifc.geometry_loss" && d.message.contains("6")));
}
#[test]
fn invalid_index_is_rejected_before_selection() {
    assert_eq!(
        load::validate_buffers(&[0., 0., 0.], &[0, 1, 0])
            .unwrap_err()
            .code,
        "ifc.invalid_geometry"
    );
    assert_eq!(
        load::validate_buffers(&[0., 0.], &[]).unwrap_err().code,
        "ifc.invalid_geometry"
    );
}
#[test]
fn nonfinite_geometry_is_rejected() {
    assert_eq!(
        load::validate_buffers(&[f32::NAN, 0., 0.], &[0, 0, 0])
            .unwrap_err()
            .code,
        "ifc.invalid_geometry"
    );
}
#[test]
fn refused_units_are_not_defaulted() {
    assert_eq!(
        load::validate_backend(Some(8), &Default::default())
            .unwrap_err()
            .code,
        "ifc.invalid_units"
    );
}
#[test]
fn reported_geometry_failures_are_errors() {
    for stats in [
        ifc_lite_processing::ProcessingStats {
            total_csg_failures: 1,
            ..Default::default()
        },
        ifc_lite_processing::ProcessingStats {
            products_with_failures: 1,
            ..Default::default()
        },
        ifc_lite_processing::ProcessingStats {
            refused_input_elements: 1,
            ..Default::default()
        },
    ] {
        assert_eq!(
            load::validate_backend(None, &stats).unwrap_err().code,
            "ifc.geometry_failed"
        );
    }
    assert!(load::validate_backend(
        None,
        &ifc_lite_processing::ProcessingStats {
            refused_prepass_records: 1,
            ..Default::default()
        }
    )
    .is_ok());
}
#[test]
fn opening_cutters_survive_output_exclusions() {
    use bim_drawing::output::PersistentId;
    let id = || PersistentId {
        scheme: "test".into(),
        value: "opening".into(),
    };
    let options = IfcLoadOptions {
        source: IfcSourceDescriptor {
            identity: id(),
            coordinate_system: id(),
        },
        profile: IfcPreparationProfile::OcsCompatibleV1,
    };
    let p = load_ifc(
        include_bytes!("../tests/fixtures/wall-with-opening.ifc"),
        &options,
    )
    .unwrap()
    .model;
    assert_eq!(p.objects.len(), 2);
    let mut cut_count = 0;
    for m in &p.meshes {
        if p.objects[m.object].step_id != 41 {
            continue;
        }
        for t in m.indices.as_chunks::<3>().0 {
            let c = std::array::from_fn::<_, 3, _>(|j| {
                std::array::from_fn::<_, 3, _>(|k| {
                    m.positions[t[j] as usize * 3 + k] as f64 + p.anchor[k]
                })
            });
            let mut points = vec![];
            for k in 0..3 {
                let (a, b) = (c[k], c[(k + 1) % 3]);
                if (a[2] <= 1.2) != (b[2] <= 1.2) {
                    let f = (1.2 - a[2]) / (b[2] - a[2]);
                    points.push([a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])]);
                }
            }
            if points.len() == 2 {
                cut_count += 1;
                let mid = [
                    (points[0][0] + points[1][0]) / 2.,
                    (points[0][1] + points[1][1]) / 2.,
                ];
                assert!(
                    !(mid[1].abs() < 0.49
                        && ((mid[0] - 5.9).abs() < 1e-4 || (mid[0] - 6.1).abs() < 1e-4)),
                    "Wall face fills opening: {mid:?}"
                );
            }
        }
    }
    assert!(cut_count >= 4);
}

#[test]
fn csg_warning_policy_only_relaxes_reported_csg_failures() {
    let csg = ifc_lite_processing::ProcessingStats {
        total_csg_failures: 1,
        products_with_failures: 1,
        ..Default::default()
    };
    assert_eq!(
        load::validate_backend_with_csg_policy(None, &csg, IfcCsgFailurePolicy::Reject)
            .unwrap_err()
            .code,
        "ifc.geometry_failed"
    );
    assert!(load::validate_backend_with_csg_policy(None, &csg, IfcCsgFailurePolicy::Warn).is_ok());
    assert_eq!(
        load::validate_backend_with_csg_policy(Some(8), &csg, IfcCsgFailurePolicy::Warn)
            .unwrap_err()
            .code,
        "ifc.invalid_units"
    );
    let refused = ifc_lite_processing::ProcessingStats {
        refused_input_elements: 1,
        ..Default::default()
    };
    assert_eq!(
        load::validate_backend_with_csg_policy(None, &refused, IfcCsgFailurePolicy::Warn)
            .unwrap_err()
            .code,
        "ifc.geometry_failed"
    );
}

#[test]
fn actual_geometry_loss_is_distinguished_from_opening_statistics() {
    for details in [
        ifc_lite_geometry::GeometryDiagnostics {
            total_unsupported_items: 1,
            ..Default::default()
        },
        ifc_lite_geometry::GeometryDiagnostics {
            total_budget_refusals: 1,
            ..Default::default()
        },
        ifc_lite_geometry::GeometryDiagnostics {
            oversized_ref_drops: 1,
            ..Default::default()
        },
    ] {
        let stats = ifc_lite_processing::ProcessingStats {
            geometry_diagnostics: Some(details),
            ..Default::default()
        };
        assert!(load::backend_diagnostics(&stats)
            .iter()
            .any(|d| d.code == "ifc.geometry_loss"));
    }
    let normal = ifc_lite_processing::ProcessingStats {
        geometry_diagnostics: Some(ifc_lite_geometry::GeometryDiagnostics {
            hosts_with_openings: 1,
            ..Default::default()
        }),
        ..Default::default()
    };
    assert!(load::backend_diagnostics(&normal)
        .iter()
        .all(|d| d.code == "ifc.geometry_diagnostics"));
}

#[test]
fn cancelled_load_does_not_start_a_pass_or_poison_a_fresh_load() {
    let source = bim_drawing::output::PersistentId {
        scheme: "test".into(),
        value: "cancellation".into(),
    };
    let options = IfcLoadOptions {
        source: IfcSourceDescriptor {
            identity: source.clone(),
            coordinate_system: source,
        },
        profile: IfcPreparationProfile::OcsCompatibleV1,
    };
    let bytes = include_bytes!("../tests/fixtures/wall-with-opening.ifc");
    let load = |token: &IfcLoadCancellation| {
        load_ifc_for_continuity_cancellable(bytes, &options, IfcLoadPolicy::default(), token)
    };
    let cancelled = IfcLoadCancellation::default();
    let worker = cancelled.clone();
    cancelled.cancel();
    let before = BACKEND_PASSES.with(|n| n.get());
    assert_eq!(load(&worker).err().unwrap().code, "ifc.cancelled");
    assert_eq!(BACKEND_PASSES.with(|n| n.get()), before);
    let next = load(&IfcLoadCancellation::default()).unwrap();
    assert_eq!(next.model.objects().len(), 2);
    assert_eq!(next.model.source_revision(), ifc_source_revision(bytes));
}
