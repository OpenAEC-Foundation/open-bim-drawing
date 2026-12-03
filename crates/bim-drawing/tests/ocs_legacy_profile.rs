//! Exact legacy subdivision/source parity, deliberately stronger than coverage.
mod support;
use bim_drawing::{input::*, output::*, project_with_profile};
use std::collections::{BTreeMap, BTreeSet};
use support::FixtureScene;
type Key = [[i64; 2]; 2];
type Lines = BTreeMap<Key, (u8, BTreeSet<String>)>;
#[test]
fn legacy_rejects_repeated_ranges_of_one_mesh_occurrence() {
    let mut scene = FixtureScene::case("flat_quad");
    scene.batches.push(support::Batch {
        mesh: 0,
        range: 0..1,
        object: 0,
        material: None,
        placement: support::placement(),
        flags: Participation {
            cut: true,
            project: true,
            occlude: true,
        },
        style: None,
        seam: None,
    });
    let failure = project_with_profile(scene.request("repeated"), ProjectionProfile::OcsLegacyV1)
        .unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "legacy.overlapping_batches");
}
#[test]
fn exact_cut_precedence_does_not_invent_cut_provenance_for_projected_sources() {
    let scene = FixtureScene::case("overlap");
    let report = project_with_profile(
        scene.request("overlap-provenance"),
        ProjectionProfile::OcsLegacyV1,
    )
    .unwrap();
    assert!(report
        .view
        .segments
        .iter()
        .filter(|s| s.role == ProjectionRole::Cut)
        .any(|s| s
            .contributors
            .iter()
            .any(|a| report.view.attributions[a.0].kind == DerivationKind::LegacyFeatureEdge)));
}
fn key(ends: [[f64; 2]; 2]) -> Key {
    let mut ends = ends.map(|p| p.map(|x| (x * 1_000_000.).round() as i64));
    ends.sort();
    ends
}
#[test]
fn legacy_profile_preserves_recorded_ocs_segment_boundaries_and_sources() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("baselines/ocs-f50150bf.json")).unwrap();
    for case in data["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let scene = FixtureScene::case(id);
        let report =
            project_with_profile(scene.request(id), ProjectionProfile::OcsLegacyV1).unwrap();
        let mut expected = Lines::new();
        for (role, name) in [(0, "cut"), (1, "projected")] {
            for line in case[name].as_array().unwrap() {
                let ends = std::array::from_fn(|i| {
                    std::array::from_fn(|k| {
                        line["ends_metres"][i][k].as_f64().unwrap() as f32 as f64
                    })
                });
                let k = key(ends);
                if k[0] == k[1] {
                    continue;
                }
                let value = expected.entry(k).or_insert_with(|| (role, BTreeSet::new()));
                value.1.extend(
                    line["sources"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| x.as_str().unwrap().to_owned()),
                );
            }
        }
        let mut actual = Lines::new();
        for segment in &report.view.segments {
            let sources = segment
                .contributors
                .iter()
                .map(|a| {
                    let o = &report.view.objects[report.view.attributions[a.0].origin.object.0];
                    let Identity::Persistent(id) = &o.identity else {
                        panic!("fixture identity")
                    };
                    format!(
                        "{}:{}",
                        report.view.sources[o.source.0].identity.value, id.value
                    )
                })
                .collect();
            assert!(
                actual
                    .insert(
                        key(segment.ends_metres),
                        (
                            if segment.role == ProjectionRole::Cut {
                                0
                            } else {
                                1
                            },
                            sources
                        )
                    )
                    .is_none(),
                "duplicate legacy segment: {id}"
            );
        }
        assert_eq!(actual, expected, "legacy subdivision differs for {id}");
        assert_eq!(
            report.view.generation.generator.semantics.identity.value,
            "ocs-legacy-plan"
        );
        assert_eq!(report.view.generation.generator.semantics.revision, "1");
    }
}
#[test]
fn legacy_profile_rejects_settings_it_cannot_reproduce() {
    let mut scene = FixtureScene::case("box_cut");
    scene.options.visibility.long_side_pixels = 64;
    assert!(
        project_with_profile(scene.request("unsupported"), ProjectionProfile::OcsLegacyV1).is_err()
    );
    scene.options.visibility.long_side_pixels = 2048;
    scene.batches[0].placement.translation_metres[0] = 1.;
    assert!(
        project_with_profile(scene.request("placement"), ProjectionProfile::OcsLegacyV1).is_err()
    );
}
