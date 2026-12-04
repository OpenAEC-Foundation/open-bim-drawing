use super::*;

struct Comparison {
    case: ProbeCase,
    probe: ProbeResult,
    core: Option<Vec<Span>>,
    core_elapsed: std::time::Duration,
}

fn compare(case: &ProbeCase) -> Comparison {
    let result = probe(case);
    let start = std::time::Instant::now();
    let core = matches!(
        result.status,
        ProbeStatus::Contours | ProbeStatus::EmptyProjectedArea
    )
    .then(|| baseline::project(case));
    Comparison {
        case: case.clone(),
        probe: result,
        core,
        core_elapsed: start.elapsed(),
    }
}

fn selected(id: &str) -> bool {
    matches!(
        id,
        "asymmetric-l"
            | "horizontal-cylinder-24"
            | "ring-hole"
            | "real-1mm-gap"
            | "roof-interior-ridge"
            | "sloped-depth"
            | "tall-box-no-caps"
            | "ifc-placed-walls-40"
            | "coincident-occurrences"
            | "ifc-wall-with-opening-41"
    )
}

fn write_report(directory: &std::path::Path, rows: &[Comparison]) -> std::io::Result<()> {
    use std::{
        fmt::Write,
        io::{Error, ErrorKind},
    };
    let invalid = || {
        Error::new(
            ErrorKind::InvalidInput,
            "Report exceeds bounded fixture scope or has unsafe/duplicate IDs",
        )
    };
    if rows.len() > 40 {
        return Err(invalid());
    }
    let mut ids = std::collections::BTreeSet::new();
    for row in rows {
        let id = &row.case.id;
        if id.is_empty()
            || id.len() > 100
            || !id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
            || !ids.insert(id)
            || row.case.indices.len() / 3 > 50_100
            || row.probe.rings.iter().map(Vec::len).sum::<usize>() > 512
            || row.core.as_ref().is_some_and(|s| s.len() > 512)
        {
            return Err(invalid());
        }
    }
    // A report is an immutable candidate. Never overwrite accepted evidence.
    std::fs::create_dir(directory)?;
    let mut text=String::from("# IFClite contour evaluation — executed fixture matrix\n\nIFClite 30.0.0, existing `mesh_outline_2d`, Z axis / flipped=false. SharedV2 core uses the same evaluated f64 positions, 20 degree crease threshold, 0.1 mm snap/minimum segment, 2048-pixel long side, 0.02 m absolute depth bias and 4 pixel bias. Helper conversion is measured separately. The core receives original index buffers/batch ranges (including repeated delivery); only the helper reassembles and deduplicates occurrence ranges. No production API/backend/manifest/lockfile changed.\n\nCoverage is length-weighted collinear interval union at 0.1 mm positional tolerance, independent of segmentation/order. Distances are maximum directed distances over complete polygonal spans using a piecewise-quadratic nearest-segment envelope, combined symmetrically. Infinity means the nonempty expected boundary has no counterpart. No snapping is applied to distance/area. Empty actual output has vacuous reverse coverage 1.0; this is not successful recovery. Refused/invalid rows are status probes, not measured footprint quality. Expected geometry is analytic, not copied from either generator. Topology/area are evaluated per occurrence with even/odd nesting of disjoint/nested simple rings. Scope indices and ring order are not persistent identity.\n\nCore/expected coverage measures exterior strokes; core-only interior strokes can be legitimate. Core reverse coverage/distance is reported to expose those differences, not to label all interior lines errors. Timings are single indicative observations including adapter work, with other tasks allowed: not a benchmark, comparison of equivalent work, or speedup claim. Six committed IFC object cases are prepared once per report process; parsing is outside timed contour/core work. No OCS or Suite build.\n\n## Measurements\n\n| Case | Helper status | Expected→helper | Helper→expected | Expected→core | Core→expected | Symmetric distance helper/core (m) | Topology expected/helper (components, holes) | Area expected/helper (m²) | Source triangles / submitted helper triangles / rings / vertices | f64→f32 max coordinate loss (m) | Helper/core indicative ms |\n| --- | --- | ---: | ---: | ---: | ---: | --- | --- | --- | --- | ---: | --- |\n");
    for row in rows {
        let c = &row.case;
        let p = &row.probe;
        let expected = compare::spans(&c.expected);
        let actual = compare::spans(&p.rings);
        let topology = p
            .groups
            .iter()
            .map(|(_, r)| compare::topology(&p.rings[r.clone()]))
            .fold((0, 0), |(a, b), (x, y)| (a + x, b + y));
        let expected_top = compare::topology(&c.expected);
        let expected_top = (
            expected_top.0 * c.objects.len(),
            expected_top.1 * c.objects.len(),
        );
        let area: f64 = p
            .groups
            .iter()
            .map(|(_, r)| compare::filled_area(&p.rings[r.clone()]))
            .sum();
        let distance = |x: &[Span], y: &[Span]| {
            compare::directed_distance(x, y).max(compare::directed_distance(y, x))
        };
        let core_cov = row
            .core
            .as_ref()
            .map(|core| {
                format!(
                    "{:.5} | {:.5}",
                    compare::coverage(&expected, core, 1e-4),
                    compare::coverage(core, &expected, 1e-4)
                )
            })
            .unwrap_or_else(|| "not run | not run".into());
        let core_distance = row
            .core
            .as_ref()
            .map(|core| format!("{:.9}", distance(&expected, core)))
            .unwrap_or_else(|| "not run".into());
        let label = if selected(&c.id) {
            format!("[{}]({}.svg)", c.id, c.id)
        } else {
            c.id.clone()
        };
        let core_time = if row.core.is_some() {
            format!("{:.3}", row.core_elapsed.as_secs_f64() * 1000.)
        } else {
            "not run".into()
        };
        let quality = if matches!(
            p.status,
            ProbeStatus::Contours | ProbeStatus::EmptyProjectedArea
        ) {
            format!("{:.5} | {:.5} | {core_cov} | {:.9} / {core_distance} | {expected_top:?} / {topology:?} | {:.9} / {area:.9}",compare::coverage(&expected,&actual,1e-4),compare::coverage(&actual,&expected,1e-4),distance(&expected,&actual),compare::filled_area(&c.expected)*c.objects.len() as f64)
        } else {
            "not measured | not measured | not run | not run | not measured | not measured | not measured".into()
        };
        writeln!(
            text,
            "| {label} | {:?} | {quality} | {} / {} / {} / {} | {:.9} | {:.3} / {core_time} |",
            p.status,
            c.indices.len() / 3,
            p.submitted_triangles,
            p.rings.len(),
            p.rings.iter().map(Vec::len).sum::<usize>(),
            p.conversion_error,
            p.elapsed.as_secs_f64() * 1000.
        )
        .unwrap();
        if selected(&c.id) {
            std::fs::write(
                directory.join(format!("{}.svg", c.id)),
                svg(c, &actual, row.core.as_deref().unwrap_or(&[])),
            )?;
        }
    }
    text.push_str("\n## Scope, frames and interpretation\n\nExternal origins are f64 metadata, subtracted before helper conversion. Extent along Z is not per-contour-point depth. Missing/empty/unsupported output is never source deletion. Source revision is recorded independently of object identity. Synthetic fixture topology describes geometric footprint expectations, not proof of a closed volume.\n\n");
    for row in rows {
        let c = &row.case;
        writeln!(text,"- **{}**: source `{}:{}`, revision `{}`; objects `{:?}`; coordinate system `{:?}`; external frame origin `{:?}`; placement `{:?}`; clipping `{:?}`; helper Z extent `{:?}`. {}",c.id,c.source.scheme,c.source.value,c.revision,c.objects,c.coordinate_system,c.external_origin,c.placement,c.clip,row.probe.axis_range,c.note).unwrap();
    }
    text.push_str("\n## Decision\n\n**Limit / retain as a qualified candidate for additional exterior contours; do not adopt as a replacement backend.** The helper recovers the horizontal cylinder silhouette and preserves the tested hole, winding, retessellation and 1 mm clearance. It deliberately omits the roof ridge that the current core correctly retains. Clipping a tall closed box to a depth slab removes both caps: the remaining shell has no projected area although the solid slab has a nonempty footprint. Sliver filtering can discard genuine nonzero projected area. The coincident-occurrence case retains two independently scoped helper footprints while current scene-level edge adjacency suppresses all their core lines (follow-up #1). The remote fixed wall in placed-walls already loses 25 mm at preparation: its intended 0.2 m width becomes 0.25 m, before this helper adds any conversion error. These are independently recorded existing limitations, not contour fixes.\n\nBefore a production experiment: (1) truthful optional contour support/derivation semantics, including object/part/material attribution; (2) qualified per-point/interval surface depth into the common visibility pipeline; (3) explicit depth-band/cut-region reconstruction policy without silently capping open geometry; (4) supported grouping/material boundaries and tolerance/cap failure behavior; (5) continuity/consumer qualification of new output. Preserve interior feature generation and frozen OcsLegacyV1. No mandatory input/output extension is justified by this test alone. Follow-ups #2, #8, #10, #11 and #12.\n");
    std::fs::write(directory.join("report.md"), text)
}

fn matrix() -> Vec<ProbeCase> {
    let mut cases = vec![
        fixtures::l_shape(),
        fixtures::box_case(),
        fixtures::cylinder(),
        fixtures::ring(),
        fixtures::gap(),
        fixtures::roof(),
    ];
    let mut reverse = fixtures::l_shape();
    reverse.id = "reversed-winding".into();
    for t in reverse.indices.as_chunks_mut::<3>().0 {
        t.swap(0, 2);
    }
    cases.push(reverse);
    let mut tess = fixtures::rectangle("retessellated", 0., 4., 2.);
    tess.positions.extend([2., 1., 0.]);
    tess.indices = vec![0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4];
    cases.push(tess);
    let mut batch = fixtures::l_shape();
    batch.id = "split-reordered-repeated".into();
    batch.batches = vec![
        ProbeBatch {
            triangles: 2..4,
            object: 0,
            attribution: 0,
        },
        ProbeBatch {
            triangles: 0..2,
            object: 0,
            attribution: 0,
        },
        ProbeBatch {
            triangles: 0..2,
            object: 0,
            attribution: 0,
        },
    ];
    cases.push(batch.clone());
    batch.id = "coincident-occurrences".into();
    batch
        .objects
        .push(Identity::SnapshotLocal("object-b".into()));
    batch.batches.push(ProbeBatch {
        triangles: 0..4,
        object: 1,
        attribution: 0,
    });
    cases.push(batch);
    for (width, id) in [
        (0.002, "slender-above-filter"),
        (0.0005, "slender-below-filter"),
    ] {
        let mut c = fixtures::slender(width);
        c.id = id.into();
        c.note="A genuine slender face may be removed by helper aspect-ratio filtering; do not relax expectation to hide loss.";
        cases.push(c);
    }
    let mut rebased = fixtures::l_shape();
    rebased.id = "millimetres-rotated-rebased".into();
    for p in &mut rebased.positions {
        *p *= 1000.;
    }
    rebased.placement.metres_per_unit = 0.001;
    rebased.placement.linear = [[0., -1., 0.], [1., 0., 0.], [0., 0., 1.]];
    rebased.external_origin = [1e9, 2e9, 3e9];
    rebased.placement.translation_metres = [1e9 + 10., 2e9 + 20., 3e9];
    rebased.expected = vec![vec![
        [10., 20.],
        [10., 24.],
        [9., 24.],
        [9., 21.],
        [7., 21.],
        [7., 20.],
    ]];
    cases.push(rebased);
    let mut sloped = fixtures::l_shape();
    sloped.id = "sloped-depth".into();
    sloped.positions = vec![0., 0., 0., 4., 0., 4., 0., 2., 0.];
    sloped.indices = vec![0, 1, 2];
    sloped.clip = Some([0., 2.]);
    sloped.expected = vec![vec![[0., 0.], [2., 0.], [2., 1.], [0., 2.]]];
    cases.push(sloped);
    let mut tall = fixtures::box_case();
    tall.id = "tall-box-no-caps".into();
    tall.clip = Some([0., 2.]);
    tall.note="Expected solid-band footprint is nonempty; cap-less shell area is empty. This deliberate mismatch is an adoption blocker, not proof of deletion.";
    cases.push(tall);
    let mut contact = fixtures::rectangle("coplanar-limit-contact", 0., 4., 2.);
    contact.clip = Some([0., 2.]);
    cases.push(contact);
    cases.extend_from_slice(ifc_cases::cases());
    let mut invalid = fixtures::l_shape();
    invalid.id = "invalid-index".into();
    invalid.indices[0] = 999;
    cases.push(invalid);
    let mut cap = fixtures::l_shape();
    cap.id = "over-budget".into();
    cap.indices =
        [0, 1, 3].repeat(ifc_lite_geometry::projection_outline::MAX_OVERLAY_TRIANGLES + 1);
    cap.expected = vec![vec![[0., 0.], [4., 0.], [1., 1.]]];
    cases.push(cap);
    let mut mixed = fixtures::l_shape();
    mixed.id = "unsupported-mixed-attribution".into();
    mixed.batches = vec![
        ProbeBatch {
            triangles: 0..2,
            object: 0,
            attribution: 0,
        },
        ProbeBatch {
            triangles: 2..4,
            object: 0,
            attribution: 1,
        },
    ];
    cases.push(mixed);
    cases
}

#[test]
#[ignore = "Explicit bounded artifact generation; set BIM_DRAWING_CONTOUR_REPORT_DIR to a fresh directory"]
fn emit_report() {
    let directory = std::env::var_os("BIM_DRAWING_CONTOUR_REPORT_DIR")
        .expect("explicit fresh report directory required");
    let rows: Vec<_> = matrix().iter().map(compare).collect();
    write_report(std::path::Path::new(&directory), &rows).unwrap();
}

#[test]
fn writer_produces_bounded_report_and_refuses_unsafe_or_existing_output() {
    let root = std::env::temp_dir().join(format!("bim-contour-report-{}", std::process::id()));
    assert!(!root.exists());
    let rows = vec![compare(&fixtures::l_shape())];
    write_report(&root, &rows).unwrap();
    let report = std::fs::read_to_string(root.join("report.md")).unwrap();
    assert!(report.contains("IFClite 30.0.0"));
    assert!(report.contains("asymmetric-l.svg"));
    assert!(write_report(&root, &rows).is_err());
    std::fs::remove_file(root.join("asymmetric-l.svg")).unwrap();
    std::fs::remove_file(root.join("report.md")).unwrap();
    std::fs::remove_dir(&root).unwrap();
    let mut invalid = compare(&fixtures::l_shape());
    invalid.case.id = "../escape".into();
    assert!(write_report(&root, &[invalid]).is_err());
    assert!(!root.exists());
}

#[test]
fn refused_probe_is_not_reported_as_measured_empty_geometry() {
    let mut invalid = fixtures::l_shape();
    invalid.id = "invalid".into();
    invalid.indices[0] = 999;
    let directory =
        std::env::temp_dir().join(format!("bim-contour-refused-{}", std::process::id()));
    write_report(&directory, &[compare(&invalid)]).unwrap();
    let report = std::fs::read_to_string(directory.join("report.md")).unwrap();
    std::fs::remove_file(directory.join("report.md")).unwrap();
    std::fs::remove_dir(directory).unwrap();
    let row = report
        .lines()
        .find(|line| line.starts_with("| invalid |"))
        .unwrap();
    assert!(row.contains("not measured"), "{row}");
    assert!(
        !row.contains("inf"),
        "refused computation supplies no geometric distance: {row}"
    );
}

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
    if case.id == "real-1mm-gap" {
        svg=svg.replace("Footprint rings have no point depth. The visible drawing can include legitimate interior features.","The real 1 mm clearance is subpixel at this overview scale; topology and measured coverage verify both separate boundaries.");
    }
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
