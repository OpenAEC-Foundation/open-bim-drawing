//! Captured OCS V3 packet versus freshly prepared IFC/current output.
//! This fixture reader supports only this known qualified packet, not OCS storage generally.
use bim_drawing::{compare::*, input::*, output::*};
use bim_drawing_ifc::*;
use serde_json::Value;
#[path = "../../bim-drawing/tests/support/comparison.rs"]
mod defaults;
fn id(v: &Value) -> PersistentId {
    PersistentId {
        scheme: v["scheme"].as_str().unwrap().into(),
        value: v["value"].as_str().unwrap().into(),
    }
}
fn identity(v: &Value) -> Identity {
    Identity::Persistent(id(&v["persistent"]))
}
fn key(v: &Value) -> ObjectKey {
    ObjectKey {
        source: id(&v["source"]),
        identity: identity(&v["identity"]),
    }
}
fn rev(v: &Value) -> RevisionedId {
    RevisionedId {
        identity: id(&v["identity"]),
        revision: v["revision"].as_str().unwrap().into(),
    }
}
fn stamp(v: &Value) -> PolicyStamp {
    PolicyStamp {
        identity: id(&v["identity"]),
        revision: v["revision"].as_str().unwrap().into(),
        configuration: v["configuration"].as_str().unwrap().into(),
    }
}
fn numbers<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| v[i].as_f64().unwrap())
}
fn ends(v: &Value) -> [[f64; 2]; 2] {
    std::array::from_fn(|i| numbers(&v[i]))
}
fn presentation(v: &Value) -> Presentation {
    assert_eq!(v["tone"], "normal");
    Presentation {
        tone: Tone::Normal,
        style: v["style"].as_str().map(str::to_owned),
    }
}
fn saved() -> (ComparisonView, FeatureEvidenceSet) {
    let packet: Value =
        serde_json::from_slice(include_bytes!("fixtures/current-continuity/saved-v3.json"))
            .unwrap();
    assert_eq!(packet["schema"], 3);
    let v = &packet["view"];
    let c = &v["context"];
    let mut out = defaults::view();
    out.result_id = id(&v["result_id"]);
    out.snapshot_contract_version = v["snapshot_contract_version"].as_u64().unwrap() as u32;
    out.context.coordinate_system = id(&c["coordinate_system"]);
    out.context.view.frame.origin_metres = numbers(&c["view"]["origin"]);
    out.context.view.depth_metres = c["view"]["depth"].as_f64().unwrap();
    out.context.preparation = stamp(&c["preparation"]);
    out.context.selection = stamp(&c["selection"]);
    out.context.materialization = stamp(&c["materialization"]);
    out.context.recipe = stamp(&c["recipe"]);
    out.context.generation = GeneratorStamp {
        implementation: rev(&c["generation"]["implementation"]),
        semantics: rev(&c["generation"]["semantics"]),
        output_contract_version: c["generation"]["output_contract_version"].as_u64().unwrap()
            as u32,
    };
    out.context.scene_revision = c["scene_revision"].as_str().unwrap().into();
    out.context.preparation_revision = c["preparation_revision"].as_str().unwrap().into();
    out.context.projection_configuration = c["projection_configuration"].as_str().unwrap().into();
    out.sources = v["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| SourceSnapshot {
            identity: id(&s["identity"]),
            revision: s["revision"].as_str().unwrap().into(),
        })
        .collect();
    out.objects = v["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| {
            assert!(o["eligibility"].is_null());
            assert_eq!(o["projection"], "complete");
            ComparisonObject {
                key: key(&o["key"]),
                eligibility: LineEligibility::Eligible,
                cut: WorkStatus::Complete,
                projection: WorkStatus::Complete,
                occlusion: WorkStatus::Complete,
            }
        })
        .collect();
    out.lines = v["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| ComparisonLine {
            ends_metres: ends(&l["ends"]),
            role: if l["role"] == "cut" {
                ProjectionRole::Cut
            } else {
                ProjectionRole::Projected
            },
            presentation: presentation(&l["presentation"]),
            eligibility: LineEligibility::Eligible,
            contributors: l["contributors"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| {
                    assert!(a["part"].is_null() && a["material"].is_null());
                    ComparisonContributor {
                        object: key(&a["object"]),
                        part: None,
                        material: None,
                        presentation: presentation(&a["presentation"]),
                        kind: match a["kind"].as_str().unwrap() {
                            "cut" => DerivationKind::CutIntersection,
                            "crease" => DerivationKind::CreaseEdge,
                            "boundary" => DerivationKind::BoundaryEdge,
                            _ => panic!("fixture kind"),
                        },
                    }
                })
                .collect(),
        })
        .collect();
    let f = &packet["features"];
    let evidence = FeatureEvidenceSet {
        contract_version: 1,
        result_id: id(&f["result"]),
        producer: rev(&f["producer"]),
        objects: f["objects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| ObjectFeatureEvidence {
                object: key(&o["object"]),
                bounds_metres: std::array::from_fn(|i| numbers(&o["bounds"][i])),
                source_orientation: std::array::from_fn(|i| numbers(&o["orientation"][i])),
                normalized_shape_digest: std::array::from_fn(|i| {
                    o["digest"][i].as_u64().unwrap() as u8
                }),
                class: GeometryFeatureClass::CompleteAxisAlignedBox { outward: true },
            })
            .collect(),
    };
    validate_snapshot(&out).unwrap();
    validate_feature_evidence(&out, &evidence).unwrap();
    (out, evidence)
}
fn current(bytes: &[u8], old: &ComparisonView) -> (ComparisonView, FeatureEvidenceSet) {
    generated(bytes, old, ProjectionProfile::Current)
}
fn generated(
    bytes: &[u8],
    old: &ComparisonView,
    profile: ProjectionProfile,
) -> (ComparisonView, FeatureEvidenceSet) {
    let model = load_ifc_with_policy(
        bytes,
        &IfcLoadOptions {
            source: IfcSourceDescriptor {
                identity: old.sources[0].identity.clone(),
                coordinate_system: old.context.coordinate_system.clone(),
            },
            profile: IfcPreparationProfile::OcsCompatibleV1,
        },
        IfcLoadPolicy {
            csg_failures: IfcCsgFailurePolicy::Warn,
            object_identity: IfcIdentityPolicy::AllowSnapshotLocal,
        },
    )
    .unwrap()
    .model;
    let plan = model
        .prepare_plan(&PlanPreparation {
            cut_elevation_metres: 1.2,
            depth_metres: 1.5,
            boundary_margin_metres: 1e-4,
            selection: GeometrySelection::DepthRange,
        })
        .unwrap();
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
    let report = plan
        .project_with_profile(
            profile,
            PersistentIdRef {
                scheme: "test",
                value: "current",
            },
            None,
            &options,
        )
        .unwrap();
    let v = report.view;
    assert_eq!(
        v.completion,
        Completion::Complete,
        "{:?}",
        report.diagnostics
    );
    // Apply the same metres/layer materialization as the captured OCS packet.
    let mut out = old.clone();
    out.result_id = defaults::id("test", "current");
    out.snapshot_contract_version = if profile == ProjectionProfile::SharedV2 {
        1
    } else {
        2
    };
    out.context.generation = v.generation.generator.clone();
    out.context.scene_revision = v.generation.scene_revision.clone();
    out.context.preparation_revision = v.generation.preparation.revision.clone();
    out.context.recipe.configuration = out.context.recipe.configuration.replace(
        "downward-plan /3",
        &format!(
            "downward-plan /{}",
            v.generation.generator.semantics.revision
        ),
    );
    out.sources = v.sources.clone();
    out.lines = v
        .segments
        .iter()
        .map(|s| ComparisonLine {
            ends_metres: s.ends_metres.map(|p| {
                [
                    p[0] + v.generation.scene_frame.origin_metres[0],
                    p[1] + v.generation.scene_frame.origin_metres[1],
                ]
            }),
            role: s.role,
            presentation: Presentation {
                tone: Tone::Normal,
                style: Some(
                    if s.role == ProjectionRole::Cut {
                        "IFC-CUT"
                    } else {
                        "IFC-PROJ"
                    }
                    .into(),
                ),
            },
            eligibility: LineEligibility::Eligible,
            contributors: s
                .contributors
                .iter()
                .map(|i| {
                    let a = &v.attributions[i.0];
                    let o = &v.objects[a.origin.object.0];
                    ComparisonContributor {
                        object: ObjectKey {
                            source: v.sources[o.source.0].identity.clone(),
                            identity: o.identity.clone(),
                        },
                        part: a.origin.part.clone(),
                        material: None,
                        kind: a.kind,
                        presentation: a.presentation.clone(),
                    }
                })
                .collect(),
        })
        .collect();
    // The existing OCS materializer merges exactly coincident cut/projected
    // strokes, retains both contributor sets, and gives Cut presentation priority.
    // These fixture strokes coincide exactly; no proximity-based merge is used.
    let mut merged: Vec<ComparisonLine> = vec![];
    for line in out.lines.drain(..) {
        let same = |e: &ComparisonLine| {
            e.ends_metres == line.ends_metres
                || e.ends_metres == [line.ends_metres[1], line.ends_metres[0]]
        };
        if let Some(previous) = merged.iter_mut().find(|e| same(e)) {
            for contributor in line.contributors {
                if !previous.contributors.contains(&contributor) {
                    previous.contributors.push(contributor);
                }
            }
            if line.role == ProjectionRole::Cut {
                previous.role = line.role;
                previous.presentation = line.presentation;
            }
        } else {
            merged.push(line);
        }
    }
    out.lines = merged;
    let evidence = model.feature_evidence(out.result_id.clone(), out.sources[0].identity.clone());
    validate_snapshot(&out).unwrap();
    (out, evidence)
}
fn policy(old: &str) -> ComparisonPolicy {
    let mut p = ComparisonPolicy::unchanged_visible_v1();
    let sem = |s: &str| RevisionedId {
        identity: defaults::id("bim-drawing", "downward-plan"),
        revision: s.into(),
    };
    p.allowed_generation_pairs.push(GenerationPair {
        previous: sem(old),
        current: sem("4"),
    });
    p
}
#[test]
fn captured_v3_and_current_ifc_keep_proven_lines_and_source_features() {
    let (old, features) = saved();
    let source = include_bytes!("fixtures/current-continuity/source.ifc");
    use sha2::Digest;
    assert_eq!(
        sha2::Sha256::digest(source)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        "146553adbae57f732d3997bee81a963d409020693fc71c74e1544116cfac6152"
    );
    let (new, new_features) = current(source, &old);
    let compared = compare_feature_views(
        &old,
        &new,
        Some(&features),
        Some(&new_features),
        &policy("3"),
    )
    .unwrap();
    assert_eq!(compared.matches.len(), 8, "{:?}", compared);
    let text = std::str::from_utf8(source).unwrap();
    for (changed, kind) in [
        (
            text.replace("((6.,0.,0.))", "((7.,0.,0.))"),
            FeatureMatchKind::Translation,
        ),
        (
            text.replace("#21,0.2,4.)", "#21,0.2,4.5)"),
            FeatureMatchKind::BoxFaceDeformation,
        ),
    ] {
        assert_ne!(changed.as_bytes(), source);
        let (updated, evidence) = current(changed.as_bytes(), &old);
        let report = compare_feature_views(
            &old,
            &updated,
            Some(&features),
            Some(&evidence),
            &policy("3"),
        )
        .unwrap();
        assert_eq!(report.matches.len(), 8, "{:?}", report);
        assert!(report.matches.iter().any(|m| m.kind == kind));
        let report = compare_feature_views(
            &new,
            &updated,
            Some(&new_features),
            Some(&evidence),
            &policy("4"),
        )
        .unwrap();
        assert_eq!(report.matches.len(), 8);
    }
}

#[test]
fn actual_frozen_v2_geometry_can_bootstrap_to_current_with_explicit_pair() {
    let (context, _) = saved();
    let source = include_bytes!("fixtures/current-continuity/source.ifc");
    let (old, _) = generated(source, &context, ProjectionProfile::SharedV2);
    let (new, _) = current(source, &old);
    assert_eq!(old.context.generation.semantics.revision, "2");
    assert_eq!(
        compare_views(&old, &new, &policy("2"))
            .unwrap()
            .matches
            .len(),
        8
    );
}
