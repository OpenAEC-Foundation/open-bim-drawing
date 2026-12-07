use super::*;
pub(super) fn svg(row: &Value) -> String {
    use std::fmt::Write;
    let wanted: Vec<Line> = row["oracle"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|e| [array(&e[0]).unwrap(), array(&e[1]).unwrap()])
                .collect()
        })
        .unwrap_or_default();
    let sets: Vec<Vec<Line>> = ["baseline_visible", "direct_visible", "helper_visible"]
        .iter()
        .map(|key| {
            row[key]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|s| uv(endpoints(&s["ends"]).unwrap()))
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect();
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for p in wanted.iter().chain(sets.iter().flatten()).flatten() {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let scale = (295. / (hi[0] - lo[0]).max(1e-6)).min(245. / (hi[1] - lo[1]).max(1e-6));
    let mut out=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1100\" height=\"410\"><rect width=\"1100\" height=\"410\" fill=\"#f8fafc\"/><g font-family=\"sans-serif\" fill=\"#172b4d\"><text x=\"20\" y=\"30\" font-size=\"22\">{}</text><text x=\"20\" y=\"55\" font-size=\"13\">Downward view; +u right, +v up. Gray: independently expected carrier lines (before occlusion).</text>",row["id"].as_str().unwrap());
    for (i, title) in [
        "Current features + cuts",
        "Direct silhouettes/features + cuts",
        "IFClite visible contours only",
    ]
    .iter()
    .enumerate()
    {
        let left = 20. + i as f64 * 360.;
        write!(out,"<text x=\"{left}\" y=\"85\" font-size=\"15\">{title}</text><rect x=\"{left}\" y=\"100\" width=\"340\" height=\"270\" fill=\"white\" stroke=\"#ccd5df\"/>").unwrap();
        let point = |p: [f64; 2]| {
            [
                left + 170. + (p[0] - (lo[0] + hi[0]) * 0.5) * scale,
                235. - (p[1] - (lo[1] + hi[1]) * 0.5) * scale,
            ]
        };
        let mut draw = |line: Line, color: &str, width: f64| {
            let [a, b] = line.map(point);
            write!(out,"<path d=\"M{},{} L{},{}\" stroke=\"{color}\" stroke-width=\"{width}\" fill=\"none\"/>",a[0],a[1],b[0],b[1]).unwrap();
        };
        for &line in &wanted {
            draw(line, "#c4cbd4", 5.);
        }
        for &line in &sets[i] {
            draw(
                line,
                if i == 0 {
                    "#cb621f"
                } else if i == 1 {
                    "#008b8b"
                } else {
                    "#6452a1"
                },
                2.,
            );
        }
        if i < 2 {
            for line in row["cut_lines"].as_array().unwrap() {
                draw(uv(endpoints(&line["ends"]).unwrap()), "#b72e43", 2.);
            }
        }
    }
    out.push_str("<text x=\"20\" y=\"397\" font-size=\"12\">Red: existing cut stage. Different roles/scopes; a footprint does not replace folds/cuts. Depth/support metrics are separate.</text></g></svg>");
    out
}
