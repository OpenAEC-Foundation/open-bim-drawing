use super::*;
pub(super) struct CurrentEdgeOutput {
    pub stage: StageOutput,
    pub incomplete_objects: std::collections::BTreeSet<usize>,
}
pub(super) fn feature_edges(
    r: &ProjectionRequest<'_>,
    tables: &mut source::SourceTables,
) -> Result<CurrentEdgeOutput, ProjectionFailure> {
    let (stage, incomplete_objects) = edges::feature_edges_policy(r, tables, true, true)?;
    Ok(CurrentEdgeOutput {
        stage,
        incomplete_objects,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::FixtureScene;
    #[test]
    fn both_grazing_faces_do_not_invent_an_internal_silhouette() {
        let mut s = FixtureScene::empty();
        s.add(
            vec![0., 0., -1., 1., 0., -1., 0., 0., -2., 1., 0., -2.],
            vec![0, 1, 2, 1, 3, 2],
            0,
        );
        s.batches[0].flags = Participation {
            cut: false,
            project: true,
            occlude: false,
        };
        let mut tables = source::build_tables(&s);
        let out = feature_edges(&s.request("both-grazing"), &mut tables).unwrap();
        assert!(out.incomplete_objects.is_empty());
        assert!(!out.stage.segments.iter().any(
            |e| tables.attributions[e.contributors[0].0].kind == DerivationKind::SilhouetteEdge
        ));
    }
    #[test]
    fn review_degenerate_incident_face_suppresses_only_affected_silhouette() {
        let mut s = cylinder();
        let middle = (s.meshes[0].0.len() / 3) as u32;
        s.meshes[0].0.extend([1., 1., -2.]);
        s.meshes[0].1.extend([0, 24, middle]);
        s.batches[0].range.end += 1;
        let mut tables = source::build_tables(&s);
        let out = feature_edges(&s.request("invalid-incident"), &mut tables).unwrap();
        assert!(out.incomplete_objects.contains(&0));
        let sides: Vec<_> = out
            .stage
            .segments
            .iter()
            .filter(|e| (e.ends[0][0] - e.ends[1][0]).abs() > 1.99)
            .collect();
        assert_eq!(
            sides.len(),
            1,
            "invalid third face did not suppress its silhouette"
        );
        assert!((sides[0].ends[0][1] + 1.).abs() < 1e-10);
    }
    fn cylinder() -> FixtureScene {
        let mut s = FixtureScene::empty();
        s.view.depth_metres = 5.;
        let mut points = vec![];
        let mut indices = vec![];
        for x in [0., 2.] {
            for i in 0..24 {
                let a = i as f64 * std::f64::consts::TAU / 24.;
                points.extend([x, a.cos(), -2. + a.sin()]);
            }
        }
        for i in 0u32..24 {
            let j = (i + 1) % 24;
            indices.extend([i, j, i + 24, j, j + 24, i + 24]);
        }
        s.add(points, indices, 0);
        s.batches[0].flags = Participation {
            cut: false,
            project: true,
            occlude: false,
        };
        s
    }
    #[test]
    fn cylinder_selects_two_original_side_silhouettes_below_crease_angle() {
        let s = cylinder();
        let mut tables = source::build_tables(&s);
        let out = feature_edges(&s.request("cylinder"), &mut tables).unwrap();
        let sides: Vec<_> = out
            .stage
            .segments
            .iter()
            .filter(|e| (e.ends[0][0] - e.ends[1][0]).abs() > 1.99)
            .collect();
        assert_eq!(sides.len(), 2, "missing cylinder sides");
        for side in sides {
            assert!((side.ends[0][1].abs() - 1.).abs() < 1e-10);
            assert!(side.ends.iter().all(|p| (p[2] - 2.).abs() < 1e-10));
        }
        assert!(out.incomplete_objects.is_empty());
    }
    #[test]
    fn planar_diagonal_is_not_a_silhouette() {
        let s = FixtureScene::quad();
        let mut tables = source::build_tables(&s);
        let out = feature_edges(&s.request("plane"), &mut tables).unwrap();
        assert_eq!(out.stage.segments.len(), 4);
        assert!(out.incomplete_objects.is_empty());
    }
    #[test]
    fn inconsistent_winding_marks_affected_object_incomplete() {
        let mut s = FixtureScene::quad();
        s.meshes[0].1 = vec![0, 1, 2, 3, 2, 0];
        let mut tables = source::build_tables(&s);
        let out = feature_edges(&s.request("winding"), &mut tables).unwrap();
        assert_eq!(
            out.incomplete_objects.into_iter().collect::<Vec<_>>(),
            vec![0]
        );
    }

    fn signature(s: &FixtureScene) -> Vec<([[i64; 3]; 2], DerivationKind)> {
        let mut tables = source::build_tables(s);
        let out = feature_edges(&s.request("signature"), &mut tables).unwrap();
        assert!(out.incomplete_objects.is_empty());
        let mut result: Vec<_> = out
            .stage
            .segments
            .iter()
            .map(|e| {
                let mut ends = e.ends.map(|p| p.map(|v| (v * 1e8).round() as i64));
                ends.sort();
                (ends, tables.attributions[e.contributors[0].0].kind)
            })
            .collect();
        result.sort_by_key(|r| r.0);
        result
    }
    #[test]
    fn whole_shell_reversal_and_triangle_order_keep_classification() {
        let mut s = cylinder();
        let expected = signature(&s);
        for triangle in s.meshes[0].1.as_chunks_mut::<3>().0 {
            triangle.swap(0, 2);
        }
        assert_eq!(signature(&s), expected);
        let reordered: Vec<_> = s.meshes[0]
            .1
            .as_chunks::<3>()
            .0
            .iter()
            .rev()
            .flatten()
            .copied()
            .collect();
        s.meshes[0].1 = reordered;
        assert_eq!(signature(&s), expected);
    }
    #[test]
    fn repeated_delivery_retains_all_material_contributors_without_new_incidence() {
        let mut s = cylinder();
        let expected = signature(&s).len();
        s.materials.push((0, "other".into()));
        s.batches[0].material = Some(0);
        s.add(vec![], vec![], 0);
        s.batches[1].mesh = 0;
        s.batches[1].range = s.batches[0].range.clone();
        s.batches[1].flags = s.batches[0].flags.clone();
        s.batches[1].material = Some(1);
        let mut tables = source::build_tables(&s);
        let out = feature_edges(&s.request("delivery"), &mut tables).unwrap();
        assert!(out.incomplete_objects.is_empty());
        assert_eq!(out.stage.segments.len(), expected);
        assert!(out.stage.segments.iter().all(|e| e.contributors.len() == 2));
    }
    #[test]
    fn coincident_sources_are_independent_and_adjacency_groups_split_faces() {
        let mut s = FixtureScene::quad();
        s.ids.push("A".into());
        s.sources.push(("T".into(), "1".into()));
        s.object_sources.push(1);
        s.add(vec![], vec![], 1);
        s.batches[1].mesh = 0;
        s.batches[1].range = 0..2;
        s.batches[1].flags = s.batches[0].flags.clone();
        let mut tables = source::build_tables(&s);
        let out = feature_edges(&s.request("sources"), &mut tables).unwrap();
        assert_eq!(out.stage.segments.len(), 8);
        assert!(out.incomplete_objects.is_empty());
        s.batches[1].object = 0;
        s.batches[0].range = 0..1;
        s.batches[1].range = 1..2;
        s.adjacency_groups = vec![Some(AdjacencyGroup(0)), Some(AdjacencyGroup(1))];
        let mut tables = source::build_tables(&s);
        assert_eq!(
            feature_edges(&s.request("groups"), &mut tables)
                .unwrap()
                .stage
                .segments
                .len(),
            6
        );
    }
    #[test]
    fn grazing_pair_is_selected_but_crease_kind_keeps_precedence() {
        let mut s = FixtureScene::empty();
        s.add(
            vec![0., 0., -1., 1., 0., -1., 0., 1., -1., 0., 0., -2.],
            vec![0, 1, 2, 1, 0, 3],
            0,
        );
        s.batches[0].flags = Participation {
            cut: false,
            project: true,
            occlude: false,
        };
        s.options.tolerances.crease_angle_radians = std::f64::consts::PI;
        let mut tables = source::build_tables(&s);
        let out = feature_edges(&s.request("grazing"), &mut tables).unwrap();
        assert!(out.stage.segments.iter().any(
            |e| tables.attributions[e.contributors[0].0].kind == DerivationKind::SilhouetteEdge
        ));
        s.options.tolerances.crease_angle_radians = 20f64.to_radians();
        let mut tables = source::build_tables(&s);
        let out = feature_edges(&s.request("crease"), &mut tables).unwrap();
        assert!(!out.stage.segments.iter().any(
            |e| tables.attributions[e.contributors[0].0].kind == DerivationKind::SilhouetteEdge
        ));
        assert!(out
            .stage
            .segments
            .iter()
            .any(|e| tables.attributions[e.contributors[0].0].kind == DerivationKind::CreaseEdge));
    }
    #[test]
    fn three_faces_snap_collision_and_degenerate_geometry_are_incomplete() {
        for variant in 0..3 {
            let mut s = FixtureScene::quad();
            match variant {
                0 => {
                    s.meshes[0].1.extend([0, 2, 1]);
                    s.batches[0].range = 0..3;
                }
                1 => {
                    let mut p = s.meshes[0].0.clone();
                    p[0] += 1e-6;
                    s.add(p, vec![0, 2, 3], 0);
                    s.batches[0].range = 0..1;
                    s.batches[1].flags = s.batches[0].flags.clone();
                }
                _ => {
                    s.meshes[0].1 = vec![0, 0, 1];
                    s.batches[0].range = 0..1;
                }
            }
            let mut tables = source::build_tables(&s);
            let out = feature_edges(&s.request("ambiguous"), &mut tables).unwrap();
            assert_eq!(
                out.incomplete_objects.into_iter().collect::<Vec<_>>(),
                vec![0],
                "variant {variant}"
            );
            assert!(out
                .stage
                .diagnostics
                .iter()
                .any(|d| d.code == "derivation.silhouette_incomplete"));
        }
    }
}
