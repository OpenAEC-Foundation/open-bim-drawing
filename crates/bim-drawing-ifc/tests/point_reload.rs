#[path = "../examples/point_reload_support/capture.rs"]
mod capture;

use bim_drawing::compare::*;

const WALLS: &str = include_str!("fixtures/two-walls.ifc");
const B: &str = "0000000000000000000007";
const DAMAGED: &str = "0000000000000000000010";

fn with_thin_triangle(walls: &str) -> String {
    // Two triangles in one face set. The long thin first triangle triggers the
    // importer backstop. The second keeps the occurrence and its bounds visible.
    walls.replace(
        "#42=IFCRELCONTAINEDINSPATIALSTRUCTURE",
        "#90=IFCCARTESIANPOINTLIST3D(((20.,0.,0.5),(40.,0.,0.5),(20.,0.00002,0.5),(20.,1.,0.5),(21.,1.,0.5),(20.,2.,0.5)));\n\
         #91=IFCTRIANGULATEDFACESET(#90,$,.F.,((1,2,3),(4,5,6)),$);\n\
         #92=IFCSHAPEREPRESENTATION(#7,'Body','Tessellation',(#91));\n\
         #93=IFCPRODUCTDEFINITIONSHAPE($,$,(#92));\n\
         #94=IFCBUILDINGELEMENTPROXY('0000000000000000000010',$,'Thin triangle',$,$,#30,#93,$,.NOTDEFINED.);\n\
         #42=IFCRELCONTAINEDINSPATIALSTRUCTURE",
    )
    .replace("(#40,#41),#12", "(#40,#41,#94),#12")
}

fn trial() -> (String, String) {
    let before = WALLS.replace("#22,#4,#2,3.)", "#22,#4,#2,0.8)");
    let after = before
        .replace("(6.,0.,0.)", "(6.3,0.,0.)")
        .replace("(#40,#41),#12", "(#40,#41,#97),#12")
        .replace(
            "#42=IFCRELCONTAINEDINSPATIALSTRUCTURE",
            "#90=IFCCARTESIANPOINT((6.2,0.,0.9));\n\
             #91=IFCAXIS2PLACEMENT3D(#90,#2,#3);\n\
             #92=IFCLOCALPLACEMENT(#5,#91);\n\
             #93=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,0.12,1.);\n\
             #94=IFCEXTRUDEDAREASOLID(#93,#4,#2,0.2);\n\
             #95=IFCSHAPEREPRESENTATION(#7,'Body','SweptSolid',(#94));\n\
             #96=IFCPRODUCTDEFINITIONSHAPE($,$,(#95));\n\
             #97=IFCFURNITURE('0000000000000000000015',$,'Occluder',$,$,#92,#96,$,$);\n\
             #42=IFCRELCONTAINEDINSPATIALSTRUCTURE",
        );
    (before, after)
}

fn owned_wall_side(l: &ComparisonLine, x: f64) -> bool {
    l.ends_metres.iter().all(|p| (p[0] - x).abs() < 1e-6)
        && l.contributors
            .iter()
            .all(|c| capture::object(&c.object.identity) == Some(B))
}

#[test]
fn actual_ifc_visibility_splits_a_wall_stroke_while_its_corner_moves() {
    let (a, b) = trial();
    let old = capture::capture(a.as_bytes(), "wall-old", 1.2, 1.5).unwrap();
    let new = capture::capture(b.as_bytes(), "wall-new", 1.2, 1.5).unwrap();
    let (i, line) = old
        .view
        .lines
        .iter()
        .enumerate()
        .find(|(_, l)| {
            owned_wall_side(l, 5.9)
                && l.ends_metres.iter().any(|p| (p[1] + 2.).abs() < 1e-6)
                && l.ends_metres.iter().any(|p| (p[1] - 2.).abs() < 1e-6)
        })
        .unwrap();
    let fragments: Vec<_> = new
        .view
        .lines
        .iter()
        .filter(|l| owned_wall_side(l, 6.2))
        .collect();
    assert!(
        fragments.len() >= 2,
        "{fragments:?}; warnings: {:?}",
        new.warnings
    );
    assert!(fragments
        .iter()
        .all(|l| l.ends_metres[0][1].signum() == l.ends_metres[1][1].signum()));
    let mut context = AssociationComparison::new(
        &old.view,
        &new.view,
        Some(&old.features),
        Some(&new.features),
        &capture::policy(),
    )
    .unwrap();
    let at_start = line.ends_metres[0][1] < 0.;
    let q = PointQuery {
        previous_result_id: old.view.result_id.clone(),
        previous_line: ComparisonLineIndex(i),
        point_metres: line.ends_metres[usize::from(!at_start)],
        snap: PointSnap::Endpoint(if at_start {
            LineEnd::Start
        } else {
            LineEnd::End
        }),
    };
    let PointOutcome::Resolved {
        point_metres,
        current_line,
        motion: PointMotion::Translated,
    } = context.resolve_point(&q).unwrap()
    else {
        panic!("corner: {:?}", context.resolve_point(&q).unwrap())
    };
    assert!((point_metres[0] - 6.2).abs() < 1e-6);
    assert!((point_metres[1] + 2.).abs() < 1e-6);
    assert!(owned_wall_side(&new.view.lines[current_line.0], 6.2));
    let hidden = PointQuery {
        point_metres: [q.point_metres[0], 0.],
        snap: PointSnap::Midpoint,
        ..q
    };
    assert_eq!(
        context.resolve_point(&hidden).unwrap(),
        PointOutcome::Unresolved(PointRefusal::NoVisibleSupport)
    );
    let covers_corner = b.replace("((6.2,0.,0.9))", "((6.2,-2.,0.9))");
    assert_ne!(covers_corner, b);
    let covered = capture::capture(covers_corner.as_bytes(), "wall-covered", 1.2, 1.5).unwrap();
    let mut context = AssociationComparison::new(
        &old.view,
        &covered.view,
        Some(&old.features),
        Some(&covered.features),
        &capture::policy(),
    )
    .unwrap();
    assert_eq!(
        context
            .resolve_point(&PointQuery {
                previous_result_id: old.view.result_id.clone(),
                previous_line: ComparisonLineIndex(i),
                point_metres: line.ends_metres[usize::from(!at_start)],
                snap: PointSnap::Endpoint(if at_start {
                    LineEnd::Start
                } else {
                    LineEnd::End
                }),
            })
            .unwrap(),
        PointOutcome::Unresolved(PointRefusal::NoVisibleSupport)
    );
}

#[test]
fn a_wall_translated_by_its_thickness_keeps_the_anchor_on_the_original_face() {
    let moved = WALLS.replace("(6.,0.,0.)", "(6.2,0.,0.)");
    let old = capture::capture(WALLS.as_bytes(), "one-thickness-old", 1.2, 1.5).unwrap();
    let new = capture::capture(moved.as_bytes(), "one-thickness-new", 1.2, 1.5).unwrap();
    let (index, line) = old
        .view
        .lines
        .iter()
        .enumerate()
        .find(|(_, line)| owned_wall_side(line, 6.1))
        .unwrap();
    assert!(new.view.lines.iter().any(|line| owned_wall_side(line, 6.1)));
    let query = PointQuery {
        previous_result_id: old.view.result_id.clone(),
        previous_line: ComparisonLineIndex(index),
        point_metres: line.ends_metres[0],
        snap: PointSnap::Endpoint(LineEnd::Start),
    };
    let mut comparison = AssociationComparison::new(
        &old.view,
        &new.view,
        Some(&old.features),
        Some(&new.features),
        &capture::policy(),
    )
    .unwrap();
    let result = comparison.resolve_point(&query).unwrap();
    let PointOutcome::Resolved {
        point_metres,
        current_line,
        motion: PointMotion::Translated,
    } = result
    else {
        panic!("wall anchor did not follow its source face: {result:?}");
    };
    assert!((point_metres[0] - 6.3).abs() < 1e-6);
    assert!(owned_wall_side(&new.view.lines[current_line.0], 6.3));
}

#[test]
fn localized_mesh_loss_keeps_independent_fixed_and_moving_measures() {
    let before = with_thin_triangle(WALLS);
    let after = before.replace("(6.,0.,0.)", "(6.3,0.,0.)");
    let imported = capture::load(before.as_bytes()).unwrap();
    assert!(imported
        .diagnostics
        .iter()
        .any(|d| d.code == "ifc.geometry_loss"));
    let quality = imported.model.geometry_quality();
    assert!(!quality.unlocalized);
    assert_eq!(
        quality
            .affected_step_ids
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![94]
    );
    let old = capture::capture(before.as_bytes(), "damage-old", 1.2, 1.5).unwrap();
    let new = capture::capture(after.as_bytes(), "damage-new", 1.2, 1.5).unwrap();
    let mut comparison = AssociationComparison::new(
        &old.view,
        &new.view,
        Some(&old.features),
        Some(&new.features),
        &capture::policy(),
    )
    .unwrap();
    for (owner, x, expected_x, expected_motion) in [
        ("0000000000000000000006", -0.1, -0.1, PointMotion::Unchanged),
        (B, 5.9, 6.2, PointMotion::Translated),
    ] {
        let (index, line) = old
            .view
            .lines
            .iter()
            .enumerate()
            .find(|(_, line)| {
                line.contributors
                    .iter()
                    .all(|c| capture::object(&c.object.identity) == Some(owner))
                    && line.ends_metres.iter().all(|p| (p[0] - x).abs() < 1e-6)
            })
            .unwrap();
        let query = PointQuery {
            previous_result_id: old.view.result_id.clone(),
            previous_line: ComparisonLineIndex(index),
            point_metres: line.ends_metres[0],
            snap: PointSnap::Endpoint(LineEnd::Start),
        };
        let outcome = comparison.resolve_point(&query).unwrap();
        let PointOutcome::Resolved {
            point_metres,
            motion,
            ..
        } = outcome
        else {
            panic!("independent support was refused: {outcome:?}");
        };
        assert_eq!(motion, expected_motion);
        assert!((point_metres[0] - expected_x).abs() < 1e-6);
    }

    let (index, line) = old
        .view
        .lines
        .iter()
        .enumerate()
        .find(|(_, line)| {
            line.contributors
                .iter()
                .any(|c| capture::object(&c.object.identity) == Some(DAMAGED))
        })
        .unwrap();
    let query = PointQuery {
        previous_result_id: old.view.result_id.clone(),
        previous_line: ComparisonLineIndex(index),
        point_metres: line.ends_metres[0],
        snap: PointSnap::Endpoint(LineEnd::Start),
    };
    assert_eq!(
        comparison.resolve_point(&query).unwrap(),
        PointOutcome::Unresolved(PointRefusal::IncompleteCoverage)
    );
}
