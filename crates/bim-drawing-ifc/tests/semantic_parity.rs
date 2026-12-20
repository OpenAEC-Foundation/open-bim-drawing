#[allow(dead_code)]
mod semantic_support;
#[allow(dead_code)]
mod support;
use bim_drawing::{input::*, output::*};
use bim_drawing_ifc::{semantics::*, *};
use semantic_support::*;
const IFC: &str = include_str!("fixtures/semantics/room-solid.ifc");

fn project(
    m: &PreparedIfc,
    profile: ProjectionProfile,
    selection: GeometrySelection,
) -> (ProjectionReport, usize) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let plan = m
        .prepare_plan(&PlanPreparation {
            cut_elevation_metres: 1.2,
            depth_metres: 1.5,
            boundary_margin_metres: 1e-4,
            selection,
        })
        .unwrap();
    let r = plan
        .project_with_profile(
            profile,
            PersistentIdRef {
                scheme: "test",
                value: &NEXT
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                    .to_string(),
            },
            None,
            &support::options(),
        )
        .unwrap();
    (r, plan.selection_report().selected_objects)
}

fn wall(view: &ProjectedView) {
    let mut ranges = vec![];
    for s in &view.segments {
        assert!(!s.contributors.is_empty());
        for i in &s.contributors {
            let a = &view.attributions[i.0];
            assert!(
                matches!(&view.objects[a.origin.object.0].identity,Identity::Persistent(p) if p.value=="0000000000000000000014")
            );
        }
        let mut pts = s.ends_metres.map(|p| {
            [
                p[0] + view.generation.scene_frame.origin_metres[0],
                p[1] + view.generation.scene_frame.origin_metres[1],
            ]
        });
        if s.role == ProjectionRole::Cut && pts.iter().all(|p| (p[1] - 0.1).abs() < 1e-4) {
            pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
            ranges.push((pts[0][0], pts[1][0]));
        }
    }
    ranges.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut x: f64 = -2.;
    for (lo, hi) in ranges {
        assert!((lo - x).abs() < 1e-4);
        x = x.max(hi);
    }
    assert!((x - 2.).abs() < 1e-4);
}

#[test]
fn space_does_not_occlude() {
    let bare = format!(
        "{}ENDSEC;\nEND-ISO-10303-21;",
        IFC.split("#20=").next().unwrap()
    );
    for text in [bare.as_str(), IFC] {
        let m = support::load(text.as_bytes());
        assert_eq!(m.objects().len(), 1);
        for profile in [
            ProjectionProfile::Current,
            ProjectionProfile::SharedV2,
            ProjectionProfile::OcsLegacyV1,
        ] {
            for selection in [GeometrySelection::All, GeometrySelection::DepthRange] {
                if profile == ProjectionProfile::OcsLegacyV1
                    && selection == GeometrySelection::DepthRange
                {
                    continue;
                }
                let (before, count) = project(&m, profile, selection);
                let idx = index(text);
                assert!(idx.matches(&m));
                assert_eq!(
                    idx.spaces(StoreyScope::All).unwrap().len(),
                    usize::from(text == IFC)
                );
                let (after, n) = project(&m, profile, selection);
                assert_eq!((count, n), (1, 1));
                wall(&before.view);
                wall(&after.view);
                assert_ne!(
                    before.view.generation.result_id,
                    after.view.generation.result_id
                );
                assert_eq!(before.view.completion, after.view.completion);
                assert_eq!(
                    format!("{:?}", before.diagnostics),
                    format!("{:?}", after.diagnostics)
                );
                support::equivalent(&before, &after).unwrap();
            }
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn queries_do_not_change_sketch() {
    let m = support::load(IFC.as_bytes());
    let p = m.preview_index().unwrap();
    let capture = || {
        let mut all = vec![];
        for h in [1.2, 1.21] {
            for d in [1.5, 4.52] {
                let mut strokes = p
                    .sketch(h, d)
                    .unwrap()
                    .into_iter()
                    .map(|s| (s.cut, s.ends.map(|x| x.map(f64::to_bits))))
                    .collect::<Vec<_>>();
                strokes.sort();
                assert!(!strokes.is_empty());
                all.push(strokes);
            }
        }
        (
            p.bounds(),
            p.origin_z(),
            p.side_edges().collect::<Vec<_>>(),
            all,
        )
    };
    let before = capture();
    let idx = index(IFC);
    for _ in 0..10 {
        assert_eq!(
            idx.spaces(StoreyScope::One(idx.storeys()[0].identity.key.clone()))
                .unwrap()
                .len(),
            1
        )
    }
    assert_eq!(before, capture());
    assert_eq!(
        p.sketch(1.2, 0.),
        Err(bim_drawing::preview::Unavailable::InvalidInput)
    );
    wall(
        &project(&m, ProjectionProfile::Current, GeometrySelection::All)
            .0
            .view,
    );
}
#[test]
fn source_queries_across_schemas() {
    for schema in ["IFC2X3", "IFC4", "IFC4X3_ADD2"] {
        let mut text = ROOMS.replace("'IFC4'", &format!("'{schema}'"));
        if schema == "IFC2X3" {
            text = text
                .replace(",12500000.,$)", ",12500000.)")
                .replace(",15.,$)", ",15.)")
                .replace("Qto_SpaceBaseQuantities", "BaseQuantities");
        }
        let idx = read_semantics(
            text.as_bytes(),
            &source(),
            &SemanticRequest::default().with_property("Pset_WallCommon", "IsExternal"),
        )
        .unwrap();
        let walls = idx.elements(StoreyScope::All).unwrap();
        let flags = walls
            .iter()
            .map(|w| {
                idx.property(&w.identity.key, "Pset_WallCommon", "IsExternal")
                    .unwrap()
                    .value()
                    .and_then(PropertyValue::boolean)
            })
            .collect::<Vec<_>>();
        assert_eq!(flags, [Some(false), Some(true), None]);
        drop(text);
        let rooms = idx.spaces(StoreyScope::All).unwrap();
        assert_eq!(rooms.len(), 3);
        let v = idx
            .room_values(&rooms[0].identity.key, &RoomMapping::default())
            .unwrap();
        assert_eq!(v.net.value().unwrap().square_metres, Some(12.5));
    }
}
#[test]
fn combined_projection() {
    let with_boundary=IFC.replace("ENDSEC;\nEND-ISO-10303-21;", "#26=IFCRELSPACEBOUNDARY('0000000000000000000026',$,$,$,#24,#14,$,.PHYSICAL.,.INTERNAL.);\nENDSEC;\nEND-ISO-10303-21;");
    let m = support::load(with_boundary.as_bytes());
    let before = project(&m, ProjectionProfile::Current, GeometrySelection::All).0;
    let i = read_semantics(
        with_boundary.as_bytes(),
        &source(),
        &SemanticRequest::default().with_relationships(),
    )
    .unwrap();
    assert_eq!(i.relationship_counts().unwrap().boundaries, 1);
    let wall_key = &i.elements(StoreyScope::All).unwrap()[0].identity.key;
    assert_eq!(
        i.boundaries_for_element(wall_key).unwrap()[0]
            .space
            .step_id(),
        24
    );
    assert!(i.openings(wall_key).unwrap().is_empty());
    let after = project(&m, ProjectionProfile::Current, GeometrySelection::All).0;
    support::equivalent(&before, &after).unwrap();
    wall(&after.view);
}
