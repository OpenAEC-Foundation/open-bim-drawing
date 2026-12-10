//! Small geometry-only review artifacts; no application or CAD-document dependency.
#[path = "../tests/support/mod.rs"]
mod support;
use bim_drawing::{input::*, output::*, project_with_profile};
use std::{error::Error, fmt::Write, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let dest = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Specify a fresh output directory")?,
    );
    std::fs::create_dir(&dest)?;
    let mut html=String::from("<!doctype html><meta charset='utf-8'><title>Projectiekern: zichtbaarheid en silhouetten</title><style>body{background:#202124;color:#eee;font:18px system-ui;max-width:1100px;margin:30px auto}img{width:100%;background:#151617}p{line-height:1.5}</style><h1>Zichtbaarheid en silhouetten</h1><p>Links: bestaande SharedV2-referentie. Rechts: huidige projectiekern. Dit is een geometrievoorbeeld, geen OCS-viewer. Dezelfde IFC-voorbereiding blijft mogelijk; lijnkoppelingen worden afzonderlijk getest.</p>");
    let mut metrics = vec![];
    for (name, scene) in [
        ("cylinder", support::current_cases::cylinder()),
        ("ring", support::current_cases::ring()),
        ("roof", support::current_cases::roof()),
        ("stacked", support::current_cases::stacked()),
        ("crossing", support::current_cases::crossing()),
        ("broad-shadow", support::current_cases::broad_shadow()),
        ("wall-slab", support::current_cases::wall_slab()),
    ] {
        let old = project_with_profile(scene.request(name), ProjectionProfile::SharedV2)
            .map_err(|e| format!("{e:?}"))?;
        let now = project_with_profile(scene.request(name), ProjectionProfile::Current)
            .map_err(|e| format!("{e:?}"))?;
        let bound = now
            .view
            .bounds
            .as_ref()
            .ok_or("Expected a visible fixture")?;
        let span = (bound.max_metres[0] - bound.min_metres[0])
            .max(bound.max_metres[1] - bound.min_metres[1]);
        let scale = 240. / span;
        let mut svg=String::from("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 760 310'><rect width='760' height='310' fill='#151617'/><g font-family='sans-serif' font-size='16' fill='#ddd'><text x='25' y='25'>SharedV2</text><text x='405' y='25'>Current</text></g>");
        for (offset, view) in [(25., &old.view), (405., &now.view)] {
            for segment in &view.segments {
                let [a, b] = segment.ends_metres.map(|p| {
                    [
                        offset + (p[0] - bound.min_metres[0]) * scale,
                        285. - (p[1] - bound.min_metres[1]) * scale,
                    ]
                });
                let silhouette = segment
                    .contributors
                    .iter()
                    .any(|i| view.attributions[i.0].kind == DerivationKind::SilhouetteEdge);
                let color = if silhouette { "#56d8f5" } else { "#ddd" };
                writeln!(
                    svg,
                    "<path d='M {} {} L {} {}' stroke='{color}' stroke-width='2' fill='none'/>",
                    a[0], a[1], b[0], b[1]
                )?;
            }
        }
        svg.push_str("</svg>");
        std::fs::write(dest.join(format!("{name}.svg")), svg)?;
        let mut dxf=String::from("0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n6\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
        for e in &now.view.segments {
            let [a, b] = e.ends_metres;
            write!(
                dxf,
                "0\nLINE\n8\nPROJECTION\n10\n{}\n20\n{}\n30\n0\n11\n{}\n21\n{}\n31\n0\n",
                a[0], a[1], b[0], b[1]
            )?;
        }
        dxf.push_str("0\nENDSEC\n0\nEOF\n");
        std::fs::write(dest.join(format!("{name}.dxf")), dxf)?;
        writeln!(
            html,
            "<h2>{name}</h2><img src='{name}.svg'><p><a href='{name}.dxf'>DXF (meters)</a></p>"
        )?;
        let grid = match &now.view.visibility {
            VisibilityEvaluation::TriangleGrid(g) => {
                serde_json::json!({"triangles":g.clipped_triangles,"references":g.triangle_tile_references,"queries":g.point_queries,"tests":g.triangle_tests,"pixel":g.sample_pixel_metres})
            }
            _ => serde_json::Value::Null,
        };
        metrics.push(serde_json::json!({"case":name,"generation":now.view.generation.generator.semantics.revision,"output_contract":now.view.generation.generator.output_contract_version,"completion":format!("{:?}",now.view.completion),"old_segments":old.view.segments.len(),"current_segments":now.view.segments.len(),"grid":grid}));
    }
    html.push_str("<p>Blauwe lijnen zijn extra silhouetlijnen. Het ringgat en de daknok blijven behouden. Bij stacked moeten achterliggende bijdragen verdwijnen; dat is afzonderlijk op bronattributie getoetst, want het plaatje alleen toont geen diepte.</p>");
    std::fs::write(dest.join("index.html"), html)?;
    std::fs::write(
        dest.join("metrics.json"),
        serde_json::to_vec_pretty(&metrics)?,
    )?;
    Ok(())
}
