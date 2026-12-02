// Explicit evaluation utility. Preserve the actual pre-migration CAD output.
// Copyright 2026 Bjorn Fidder. LGPL-3.0-or-later.
#[test]
#[ignore = "explicit pre-migration output capture"]
fn capture_before_loader() {
    let output = std::env::var("BIM_DRAWING_BEFORE_LOADER_OUTPUT").expect("output path required");
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/ifc-xref");
    let mut cases = vec![];
    for file in ["two-walls.ifc", "wall-moved.ifc", "wall-with-opening.ifc"] {
        let model = super::load_model(&std::fs::read(root.join(file)).unwrap()).unwrap();
        for cut in [0.8, 1.2, 2.4] {
            let lines = super::shared_projection::drawing_lines(&model, file, cut, 3.).unwrap();
            let lines:Vec<_>=lines.into_iter().map(|l|serde_json::json!({"ends_mm":[l.start,l.end],"layer":l.layer,"step_ids":l.sources})).collect();
            cases.push(
                serde_json::json!({"file":file,"cut_metres":cut,"depth_metres":3.,"lines":lines}),
            );
        }
    }
    std::fs::write(output,serde_json::to_vec_pretty(&serde_json::json!({"schema":1,"ocs_base":"f50150bf4bda58d18b9e7376ae480d23ede67721","stage":"shared-kernel-before-reader-migration","cases":cases})).unwrap()).unwrap();
}
