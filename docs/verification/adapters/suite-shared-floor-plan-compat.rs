// Test-only adapter for the frozen schema-1 projection comparison.
// Copyright 2026 Bjorn Fidder. LGPL-3.0-or-later.
use serde_json::{json, Value};
use std::{fs, path::PathBuf, process::Command};
fn parse_cases(bytes: &[u8]) -> Result<Vec<Value>, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if v["schema"] != 1 {
        return Err("unsupported fixture schema".into());
    }
    let cases = v["cases"].as_array().ok_or("missing cases")?;
    for c in cases {
        let objects = c["objects"].as_array().ok_or("missing objects")?;
        let sources = c["sources"].as_array().ok_or("missing sources")?;
        for o in objects {
            let source = o["source"].as_u64().ok_or("missing source index")? as usize;
            if sources.get(source).and_then(|s| s["id"].as_str()).is_none()
                || o["id"].as_str().is_none()
            {
                return Err("unresolved source/object".into());
            }
        }
        let meshes = c["meshes"].as_array().ok_or("missing meshes")?;
        for m in meshes {
            let p = m["positions"].as_array().ok_or("missing positions")?;
            let indices = m["indices"].as_array().ok_or("missing indices")?;
            if p.len() % 3 != 0
                || indices.len() % 3 != 0
                || p.iter()
                    .any(|p| p.as_f64().is_none_or(|x| !(x as f32).is_finite()))
                || indices
                    .iter()
                    .any(|i| i.as_u64().is_none_or(|i| i >= p.len() as u64 / 3))
            {
                return Err("invalid mesh".into());
            }
        }
        for b in c["batches"].as_array().ok_or("missing batches")? {
            let m = meshes
                .get(b["mesh"].as_u64().ok_or("missing mesh index")? as usize)
                .ok_or("unresolved mesh")?;
            if objects
                .get(b["object"].as_u64().ok_or("missing object index")? as usize)
                .is_none()
            {
                return Err("unresolved object".into());
            }
            let a = b["triangles"][0].as_u64().ok_or("missing start")?;
            let z = b["triangles"][1].as_u64().ok_or("missing end")?;
            if a > z || z > m["indices"].as_array().unwrap().len() as u64 / 3 {
                return Err("invalid triangle range".into());
            }
            if ["cut", "project", "occlude"].iter().any(|k| b[*k] != true)
                || b["tone"] != "normal"
                || !b["part"].is_null()
                || !b["material"].is_null()
                || !b["cut_style"].is_null()
                || !b["projected_style"].is_null()
            {
                return Err("fixture exceeds common legacy profile".into());
            }
        }
    }
    Ok(cases.clone())
}
fn source_keys(c: &Value) -> Vec<String> {
    c["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| {
            format!(
                "{}:{}",
                c["sources"][o["source"].as_u64().unwrap() as usize]["id"]
                    .as_str()
                    .unwrap(),
                o["id"].as_str().unwrap()
            )
        })
        .collect()
}
fn frozen() -> (PathBuf, Value, Vec<Value>) {
    let path = PathBuf::from(
        std::env::var_os("BIM_DRAWING_COMPAT_MANIFEST")
            .expect("BIM_DRAWING_COMPAT_MANIFEST required"),
    );
    let output = PathBuf::from(
        std::env::var_os("BIM_DRAWING_COMPAT_OUTPUT").expect("BIM_DRAWING_COMPAT_OUTPUT required"),
    );
    let manifest: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(manifest["schema"], 1);
    assert_eq!(output, PathBuf::from(manifest["output"].as_str().unwrap()));
    let status = Command::new("python")
        .arg(manifest["verifier"].as_str().unwrap())
        .arg("verify")
        .arg("--manifest")
        .arg(&path)
        .status()
        .expect("execute freeze verifier");
    assert!(status.success(), "frozen inputs changed");
    let cases = parse_cases(&fs::read(manifest["fixtures"].as_str().unwrap()).unwrap())
        .expect("valid common fixture schema");
    assert_eq!(
        cases.iter().map(|c| c["id"].clone()).collect::<Vec<_>>(),
        *manifest["case_ids"].as_array().unwrap()
    );
    (output, manifest, cases)
}
fn write_reference(output: PathBuf, manifest: Value, cases: Vec<Value>, sourced: bool) {
    let reference = json!({"schema":1,"consumer":manifest["consumer"],"base_sha":manifest["base_sha"],"fixture_sha256":manifest["fixture_sha256"],"originals":manifest["originals"],"files":manifest["files"],"verifier_sha256":manifest["verifier_sha256"],"profile":manifest["profile"],"source_attribution":sourced,"cases":cases});
    fs::write(output, serde_json::to_vec_pretty(&reference).unwrap()).unwrap();
}
#[test]
fn rejects_bad_schema() {
    assert!(parse_cases(br#"{"schema":2,"cases":[]}"#).is_err());
}
#[test]
fn rejects_unresolved_sources() {
    let bytes=br#"{"schema":1,"cases":[{"sources":[],"objects":[{"source":1,"id":"A"}],"meshes":[],"batches":[]}] }"#;
    assert!(parse_cases(bytes).is_err());
}

fn layers(c: &Value) -> Vec<crate::model::Layer> {
    c["batches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            let m = &c["meshes"][b["mesh"].as_u64().unwrap() as usize];
            let positions = m["positions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p.as_f64().unwrap() as f32)
                .collect();
            let start = b["triangles"][0].as_u64().unwrap() as usize * 3;
            let end = b["triangles"][1].as_u64().unwrap() as usize * 3;
            let indices: Vec<_> = m["indices"].as_array().unwrap()[start..end]
                .iter()
                .map(|i| i.as_u64().unwrap() as u32)
                .collect();
            crate::model::Layer {
                positions,
                elements: vec![(b["object"].as_u64().unwrap() + 1, 0, indices.len() as u32)],
                indices,
                ..Default::default()
            }
        })
        .collect()
}
#[test]
fn uncovered_layer_ranges_remain_geometry() {
    let layer = crate::model::Layer {
        positions: vec![0., 0., -1., 1., 0., -1., 0., 1., -1.],
        indices: vec![0, 1, 2],
        ..Default::default()
    };
    let model = crate::model::Model::new(PathBuf::from("fixture"), "fixture", vec![layer]);
    let cut = super::plan_at(&model, super::Shown::all(), -2., 0.);
    assert_eq!(cut.below.len(), 3);
}
#[test]
#[ignore = "explicit frozen-input reference exporter"]
fn export_reference() {
    let (output, manifest, cases) = frozen();
    assert_eq!(manifest["consumer"], "suite");
    assert_eq!(
        manifest["base_sha"],
        "50bae3d24f4df55fe47ed739ac4cf4d2c826fa96"
    );
    let cases=cases.iter().map(|c| {
        let _keys=source_keys(c);let model=crate::model::Model::new(PathBuf::from("fixture"),"fixture",layers(c));
        let origin=std::array::from_fn::<_,3,_>(|k|c["view"]["origin_metres"][k].as_f64().unwrap() as f32);let high=origin[2];let low=high-c["view"]["depth_metres"].as_f64().unwrap() as f32;
        let cut=super::plan_at(&model,super::Shown::all(),low,high);
        let convert=|lines:Vec<super::Segment>|lines.into_iter().map(|line|json!({"ends_metres":line.map(|p|[p[0]-origin[0],p[1]-origin[1]]),"sources":null})).collect::<Vec<_>>();
        json!({"id":c["id"],"cut":convert(cut.segments),"projected":convert(cut.below)})
    }).collect();
    write_reference(output, manifest, cases, false);
}
