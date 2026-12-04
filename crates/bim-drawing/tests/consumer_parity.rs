//! Same-input regression checks against real consumer exports. No continuity matching.
mod support;
use bim_drawing::{output::*, project};
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::PathBuf, process::Command};
use support::FixtureScene;
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn reference(consumer: &str) -> Value {
    let path = root().join(format!(
        "crates/bim-drawing/tests/baselines/{consumer}.json"
    ));
    let status = Command::new("python")
        .arg(root().join("scripts/compat_manifest.py"))
        .arg("check-reference")
        .arg("--reference")
        .arg(&path)
        .arg("--fixtures")
        .arg(root().join("crates/bim-drawing/tests/fixtures/cases.json"))
        .arg("--evidence")
        .arg(root().join("docs/provenance/reference-sources.json"))
        .status()
        .expect("Python is required for reference integrity checks");
    assert!(
        status.success(),
        "missing, stale or invalid {consumer} reference export"
    );
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
#[derive(Debug, Clone)]
struct Line {
    ends: [[f64; 2]; 2],
    sources: BTreeSet<String>,
}
fn reference_lines(case: &Value, role: &str) -> Vec<Line> {
    case[role]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| Line {
            ends: std::array::from_fn(|i| {
                std::array::from_fn(|k| l["ends_metres"][i][k].as_f64().unwrap())
            }),
            sources: l["sources"]
                .as_array()
                .map(|a| a.iter().map(|s| s.as_str().unwrap().to_owned()).collect())
                .unwrap_or_default(),
        })
        .collect()
}
fn core_lines(v: &ProjectedView, role: ProjectionRole) -> Vec<Line> {
    v.segments
        .iter()
        .filter(|s| s.role == role)
        .map(|s| Line {
            ends: s.ends_metres,
            sources: s
                .contributors
                .iter()
                .map(|c| {
                    let a = &v.attributions[c.0];
                    let o = &v.objects[a.origin.object.0];
                    let Identity::Persistent(id) = &o.identity else {
                        panic!("fixture identity must be persistent")
                    };
                    format!("{}:{}", v.sources[o.source.0].identity.value, id.value)
                })
                .collect(),
        })
        .collect()
}
// Coverage of each physical line by collinear intervals, independent of direction,
// enumeration and triangulation subdivision. Expected geometry comes only from exports.
fn covered(a: &Line, others: &[Line]) -> bool {
    const TOL: f64 = 1e-4;
    let [p, q] = a.ends;
    let delta = [q[0] - p[0], q[1] - p[1]];
    let len = delta[0].hypot(delta[1]);
    if len == 0. {
        return false;
    }
    let d = delta.map(|x| x / len);
    let mut spans = vec![];
    for b in others {
        let distance = |x: [f64; 2]| ((x[0] - p[0]) * d[1] - (x[1] - p[1]) * d[0]).abs();
        if b.ends.iter().any(|x| distance(*x) > TOL) {
            continue;
        }
        let ts = b.ends.map(|x| (x[0] - p[0]) * d[0] + (x[1] - p[1]) * d[1]);
        spans.push((ts[0].min(ts[1]), ts[0].max(ts[1])));
    }
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut end = 0f64;
    for (lo, hi) in spans {
        if lo > end + TOL {
            break;
        }
        if hi > end {
            end = hi;
        }
        if end >= len - TOL {
            return true;
        }
    }
    false
}
fn equal_geometry(a: &[Line], b: &[Line], context: &str) {
    for line in a {
        assert!(
            covered(line, b),
            "{context}: unmatched line {line:?}; candidates {b:?}"
        );
    }
    for line in b {
        assert!(
            covered(line, a),
            "{context}: extra line {line:?}; candidates {a:?}"
        );
    }
}
fn compare(consumer: &str, role: &str, with_sources: bool) {
    let reference = reference(consumer);
    let fixtures: Value = serde_json::from_str(include_str!("fixtures/cases.json")).unwrap();
    for case in fixtures["cases"].as_array().unwrap() {
        if !case["compare_roles"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x == role)
        {
            continue;
        }
        let id = case["id"].as_str().unwrap();
        let s = FixtureScene::case(id);
        let v = project(s.request(id)).unwrap().view;
        let old = reference["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .expect("exported fixture");
        let a = core_lines(
            &v,
            if role == "cut" {
                ProjectionRole::Cut
            } else {
                ProjectionRole::Projected
            },
        );
        let b = reference_lines(old, role);
        let context = format!("{consumer}/{id}/{role}");
        equal_geometry(&a, &b, &context);
        if with_sources {
            let keys: BTreeSet<_> = a
                .iter()
                .chain(&b)
                .flat_map(|l| l.sources.iter().cloned())
                .collect();
            for key in keys {
                let filter = |ls: &[Line]| {
                    ls.iter()
                        .filter(|l| l.sources.contains(&key))
                        .cloned()
                        .collect::<Vec<_>>()
                };
                equal_geometry(&filter(&a), &filter(&b), &format!("{context}/{key}"));
            }
        }
    }
}
#[test]
fn both_reference_exports_are_required() {
    reference("ocs-f50150bf");
    reference("suite-50bae3d2");
}
#[test]
fn cut_geometry_matches_consumers() {
    for c in ["ocs-f50150bf", "suite-50bae3d2"] {
        compare(c, "cut", false);
    }
}
#[test]
fn visible_geometry_matches_consumers() {
    for c in ["ocs-f50150bf", "suite-50bae3d2"] {
        compare(c, "projected", false);
    }
}
#[test]
fn ocs_source_intervals_match() {
    for role in ["cut", "projected"] {
        compare("ocs-f50150bf", role, true);
    }
}
