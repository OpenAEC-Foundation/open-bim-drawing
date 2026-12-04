use super::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn escaped(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn vector<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| v[i].as_f64().unwrap())
}
fn selected(id: &str) -> bool {
    matches!(
        id,
        "ramp"
            | "crossing"
            | "occluder"
            | "horizontal-cylinder-24"
            | "ring-hole"
            | "box-whole-band"
            | "box-clipped-no-caps"
            | "edge-on-control"
            | "ifc-placed-walls-40"
    )
}
fn picture(case: &fixtures::Case, p: &Value) -> String {
    use std::fmt::Write;
    let edges: Vec<[P2; 2]> = p["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| [vector(&e[0]), vector(&e[1])])
        .collect();
    let candidates = p["recovery"]["spans"].as_array().unwrap();
    let supports = p["recovery"]["supports"].as_array().unwrap();
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for q in edges.iter().flatten() {
        for k in 0..2 {
            min[k] = min[k].min(q[k]);
            max[k] = max[k].max(q[k]);
        }
    }
    if !min[0].is_finite() {
        min = [0., 0.];
        max = [2., 1.];
    }
    let scale = (440. / (max[0] - min[0]).max(1e-6)).min(270. / (max[1] - min[1]).max(1e-6));
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let chart_edge = if matches!(case.oracle, fixtures::Oracle::Cylinder) {
        edges.iter().position(|e| (e[0][0] - e[1][0]).abs() < 1e-8)
    } else {
        edges
            .iter()
            .position(|e| e[0][1].abs() < 1e-8 && e[1][1].abs() < 1e-8)
    }
    .unwrap_or(0);
    let mut svg=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1100\" height=\"500\" viewBox=\"0 0 1100 500\"><rect width=\"1100\" height=\"500\" fill=\"#f8fafc\"/><g font-family=\"sans-serif\" fill=\"#172b4d\"><text x=\"20\" y=\"30\" font-size=\"21\">{}</text><text x=\"20\" y=\"55\" font-size=\"13\">{}; helper {}; {:?}. Geometric support, not causal provenance.</text><text x=\"20\" y=\"85\">UV: +u right, +v up; nominal gray, recovered teal</text><text x=\"575\" y=\"85\">Depth on edge {chart_edge}; +depth down/away</text><rect x=\"20\" y=\"100\" width=\"510\" height=\"310\" fill=\"white\" stroke=\"#ccd5df\"/><rect x=\"570\" y=\"100\" width=\"510\" height=\"310\" fill=\"white\" stroke=\"#ccd5df\"/>",escaped(&case.id),p["input_kind"].as_str().unwrap(),p["helper_status"].as_str().unwrap(),case.mode);
    let xy = |q: P2| {
        [
            275. + (q[0] - center[0]) * scale,
            255. - (q[1] - center[1]) * scale,
        ]
    };
    for edge in &edges {
        let [a, b] = edge.map(xy);
        write!(
            svg,
            "<path d=\"M{},{} L{},{}\" stroke=\"#a0a9b5\" stroke-width=\"4\"/>",
            a[0], a[1], b[0], b[1]
        )
        .unwrap();
    }
    for s in candidates {
        let a = xy([
            s["ends"][0][0].as_f64().unwrap(),
            s["ends"][0][1].as_f64().unwrap(),
        ]);
        let b = xy([
            s["ends"][1][0].as_f64().unwrap(),
            s["ends"][1][1].as_f64().unwrap(),
        ]);
        write!(
            svg,
            "<path d=\"M{},{} L{},{}\" stroke=\"#008b8b\" stroke-width=\"2\"/>",
            a[0], a[1], b[0], b[1]
        )
        .unwrap();
    }
    let expected: Vec<_> = if let Some(e) = edges.get(chart_edge) {
        (0..=200)
            .filter_map(|i| {
                let t = i as f64 / 200.;
                let q = std::array::from_fn(|k| e[0][k] + t * (e[1][k] - e[0][k]));
                case.expected_depth(q).map(|d| [t, d])
            })
            .collect()
    } else {
        vec![]
    };
    let mut depth_values: Vec<f64> = expected.iter().map(|p| p[1]).collect();
    for s in supports {
        if s["edge"] == chart_edge {
            for key in ["near", "far"] {
                for e in s[key].as_array().unwrap() {
                    depth_values.push(e[2].as_f64().unwrap());
                }
            }
        }
    }
    let low = depth_values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = depth_values
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let (low, high) = if low.is_finite() {
        (low - 0.1, high + 0.1)
    } else {
        (0., 4.)
    };
    let chart = |t: f64, d: f64| [600. + 450. * t, 125. + 260. * (d - low) / (high - low)];
    let mut draw = |points: Vec<[f64; 2]>, color: &str, width: f64| {
        let coords = points
            .iter()
            .map(|p| format!("{},{}", p[0], p[1]))
            .collect::<Vec<_>>()
            .join(" ");
        write!(svg,"<polyline points=\"{coords}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\"/>").unwrap();
    };
    draw(
        expected.iter().map(|p| chart(p[0], p[1])).collect(),
        "#172b4d",
        5.,
    );
    for s in supports {
        if s["edge"] == chart_edge {
            for key in ["near", "far"] {
                draw(
                    (0..2)
                        .map(|i| {
                            chart(
                                s["interval"][i].as_f64().unwrap(),
                                s[key][i][2].as_f64().unwrap(),
                            )
                        })
                        .collect(),
                    "#c4ccd5",
                    1.,
                );
            }
        }
    }
    for s in candidates {
        if s["edge"] == chart_edge {
            draw(
                (0..2)
                    .map(|i| {
                        chart(
                            s["interval"][i].as_f64().unwrap(),
                            s["ends"][i][2].as_f64().unwrap(),
                        )
                    })
                    .collect(),
                "#008b8b",
                2.,
            );
        }
    }
    write!(svg,"<text x=\"595\" y=\"432\" font-size=\"13\">t=0</text><text x=\"1020\" y=\"432\" font-size=\"13\">t=1</text><text x=\"585\" y=\"116\" font-size=\"12\">d={low:.3} m</text><text x=\"585\" y=\"405\" font-size=\"12\">d={high:.3} m</text><text x=\"20\" y=\"460\" font-size=\"13\">Black: independent depth oracle; pale: all source alternatives; teal: certified nearest intervals.</text><text x=\"20\" y=\"483\" font-size=\"12\">Empty/ambiguous/refused is not deletion. DirectLiftingControl is not end-to-end contour generation.</text></g></svg>").unwrap();
    svg
}
fn emit(directory: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let freeze_path = directory.with_file_name(format!(
        "{}.freeze.json",
        directory.file_name().unwrap().to_string_lossy()
    ));
    let freeze_bytes = fs::read(&freeze_path)?;
    let freeze: Value = serde_json::from_slice(&freeze_bytes)?;
    if freeze["schema"] != "contour-support-freeze-v1" {
        return Err("freeze version".into());
    }
    let run = freeze["run_id"].as_str().ok_or("run id")?;
    let fingerprint = sha(&freeze_bytes);
    fs::create_dir(directory)?;
    let mut files = vec![];
    let mut rows = vec![];
    for case in fixtures::cases() {
        if !case
            .id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        {
            return Err("unsafe case id".into());
        }
        let start = std::time::Instant::now();
        let mut p = packet::case_packet(&case, run);
        p["freeze_digest"] = json!(fingerprint);
        p["indicative_elapsed_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
        let bytes = serde_json::to_vec_pretty(&p)?;
        if bytes.len() > 8 * 1024 * 1024 {
            return Err("packet limit".into());
        }
        let name = format!("{}.json", case.id);
        fs::write(directory.join(&name), &bytes)?;
        files.push(json!({"name":name,"sha256":sha(&bytes)}));
        if selected(&case.id) {
            fs::write(
                directory.join(format!("{}.svg", case.id)),
                picture(&case, &p),
            )?;
        }
        rows.push(p);
    }
    fs::write(
        directory.join("manifest.json"),
        serde_json::to_vec_pretty(
            &json!({"schema":"contour-support-manifest-v1","run_id":run,"freeze_digest":fingerprint,"files":files}),
        )?,
    )?;
    write_summary(directory, &rows)?;
    Ok(())
}
fn write_summary(dir: &Path, rows: &[Value]) -> std::io::Result<()> {
    use std::fmt::Write;
    let mut out=String::from("# Contour surface/depth probe — producer measurements\n\nIFClite30.0.0; geometric support, not causal overlay provenance. Positive depth is away from the view. Original scene and recovered view coordinates are separate. Tests use epsilonUV0.1mm and epsilonDepth0.01mm. This packet/report stage does not by itself qualify actual core visibility. Single timings include catalogue/recovery and are indicative, not a speedup benchmark.\n\n| Case | Input | Mode | Helper | Source triangles / helper triangles | Lifted spans / alternatives | Unresolved intervals | Max UV residual m | Independent depth error m | Membership certificate | Work pairs / depth pairs | Indicative ms |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n");
    for p in rows {
        let id = p["id"].as_str().unwrap();
        let label = if selected(id) {
            format!("[{id}]({id}.svg)")
        } else {
            id.into()
        };
        let r = &p["recovery"];
        writeln!(
            out,
            "| {label} | {} | {} | {} | {} / {} | {} / {} | {} | {} | {} | {} | {} / {} | {} |",
            p["input_kind"],
            p["mode"],
            p["helper_status"],
            r["source_triangles"],
            r["helper_triangles"],
            r["spans"].as_array().unwrap().len(),
            r["supports"].as_array().unwrap().len(),
            r["unresolved"].as_array().unwrap().len(),
            r["uv_error"],
            r["oracle_depth_error"],
            r["certificate_valid"],
            r["pair_checks"],
            r["depth_pair_checks"],
            p["indicative_elapsed_ms"]
        )
        .unwrap();
    }
    out.push_str("\n## Interpretation\n\nSupport alternatives and unresolved reasons are retained per interval in the corresponding JSON packets. DirectLiftingControl rows exercise isolated edge-on mathematics separately; helper Empty remains NoContour. Whole-object contour support in a band does not prove complete band contours; clipped shells can lose all projected area without caps. No source deletion, persistent identity, material join or public backend change is inferred. The source-fidelity fields compare existing IFC dimensions independently: accurate lifting of an already distorted mesh does not repair IFC preparation (#19).\n");
    fs::write(dir.join("producer-report.md"), out)
}
#[test]
#[ignore = "Explicit frozen two-crate qualification only"]
fn emit_support_probe() {
    let path = std::env::var_os("BIM_DRAWING_CONTOUR_SUPPORT_RUN_DIR")
        .expect("explicit fresh run directory");
    let path = Path::new(&path);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    assert_eq!(
        path.parent().unwrap().canonicalize().unwrap(),
        root.join("compat-runs").canonicalize().unwrap()
    );
    emit(path).unwrap();
}
