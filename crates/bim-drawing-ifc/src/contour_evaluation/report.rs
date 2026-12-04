use super::*;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn svg(case: &ProbeCase, candidate: &[Span], core: &[Span]) -> String {
    use std::fmt::Write;
    let expected = compare::spans(&case.expected);
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for p in expected.iter().chain(candidate).chain(core).flatten() {
        for k in 0..2 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    if !min[0].is_finite() {
        min = [0., 0.];
        max = [1., 1.];
    }
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let scale = (260. / (max[0] - min[0]).max(1e-6)).min(245. / (max[1] - min[1]).max(1e-6));
    let mut svg=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1000\" height=\"410\" viewBox=\"0 0 1000 410\"><rect width=\"1000\" height=\"410\" fill=\"#f8fafc\"/><g font-family=\"sans-serif\" fill=\"#172b4d\"><text x=\"20\" y=\"30\" font-size=\"20\">{}</text><text x=\"20\" y=\"55\" font-size=\"13\">Downward XY, metres. +X / u right; +Y / v up. Same frame and scale in all panels.</text>",escape(&case.id));
    for (panel, (title, color, lines)) in [
        ("Independent expected", "#475569", expected.as_slice()),
        ("IFClite raw footprint", "#008b8b", candidate),
        ("SharedV2 visible drawing", "#d05a00", core),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 170. + panel as f64 * 330.;
        write!(svg,"<text x=\"{}\" y=\"88\" text-anchor=\"middle\" font-size=\"16\">{title}</text><rect x=\"{}\" y=\"100\" width=\"310\" height=\"275\" fill=\"white\" stroke=\"#ccd5df\"/><g transform=\"translate({x},237) scale({scale})\"><g transform=\"scale(1,-1)\" stroke=\"{color}\" stroke-width=\"{}\" fill=\"none\">",x,x-155.,2./scale).unwrap();
        for [a, b] in lines {
            write!(
                svg,
                "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
                a[0] - center[0],
                a[1] - center[1],
                b[0] - center[0],
                b[1] - center[1]
            )
            .unwrap();
        }
        svg.push_str("</g></g>");
    }
    svg.push_str("<text x=\"20\" y=\"398\" font-size=\"12\">Footprint rings have no point depth. The visible drawing can include legitimate interior features.</text></g></svg>");
    svg
}

#[test]
fn report_has_explicit_asymmetric_orientation_and_escaped_labels() {
    let mut c = fixtures::l_shape();
    c.id = "<L & orientation>".into();
    let image = svg(&c, &compare::spans(&c.expected), &[]);
    assert!(image.contains("+X / u right"));
    assert!(image.contains("+Y / v up"));
    assert!(image.contains("&lt;L &amp; orientation&gt;"));
    assert!(
        image.contains("scale(1,-1)"),
        "SVG y-down must not mirror the model"
    );
}
