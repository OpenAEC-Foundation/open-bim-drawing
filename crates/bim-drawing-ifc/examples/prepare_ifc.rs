//! Load once, prepare two views without tessellating again.
use bim_drawing::{input::*, output::PersistentId};
use bim_drawing_ifc::*;

fn main() -> Result<(), String> {
    let path = std::env::args().nth(1).ok_or("Expected an IFC filename")?;
    let source = std::env::args()
        .nth(2)
        .ok_or("Expected a caller source key")?;
    let cut: f64 = std::env::args()
        .nth(3)
        .ok_or("Expected an absolute cut height in metres")?
        .parse()
        .map_err(|_| "Invalid cut")?;
    let depth: f64 = std::env::args()
        .nth(4)
        .ok_or("Expected a view depth in metres")?
        .parse()
        .map_err(|_| "Invalid depth")?;
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let loaded = load_ifc(
        &bytes,
        &IfcLoadOptions {
            source: IfcSourceDescriptor {
                identity: PersistentId {
                    scheme: "example.input".into(),
                    value: source.clone(),
                },
                coordinate_system: PersistentId {
                    scheme: "example.frame".into(),
                    value: source,
                },
            },
            profile: IfcPreparationProfile::OcsCompatibleV1,
        },
    )
    .map_err(|e| format!("{}: {}", e.code, e.message))?;
    for d in loaded.diagnostics {
        eprintln!("{}: {}", d.code, d.message);
    }
    let model = loaded.model;
    for storey in model.storeys() {
        println!(
            "Storey {}: {} at {} m",
            storey.step_id, storey.name, storey.elevation_metres
        );
    }
    let options = ProjectionOptions {
        identity_policy: IdentityPolicy::AllowSnapshotLocalObjects,
        tolerances: GeometryTolerances {
            edge_snap_metres: 1e-4,
            min_segment_metres: 1e-4,
            crease_angle_radians: 20f64.to_radians(),
        },
        visibility: DepthRasterOptions {
            long_side_pixels: 2048,
            min_pixel_metres: 1e-4,
            absolute_bias_metres: 0.02,
            pixel_bias: 4.,
        },
    };
    for (index, selection) in [GeometrySelection::All, GeometrySelection::DepthRange]
        .into_iter()
        .enumerate()
    {
        let plan = model
            .prepare_plan(&PlanPreparation {
                cut_elevation_metres: cut,
                depth_metres: depth,
                boundary_margin_metres: 1e-4,
                selection,
            })
            .map_err(|e| format!("{}: {}", e.code, e.message))?;
        let result_id = format!("this-invocation-view-{index}");
        let output = plan
            .project(
                PersistentIdRef {
                    scheme: "example.result",
                    value: &result_id,
                },
                None,
                &options,
            )
            .map_err(|e| format!("{:?}", e.diagnostics))?;
        let counts = plan.selection_report();
        println!(
            "Cut {} m: {}/{} objects, {} triangles, {} segments",
            cut,
            counts.selected_objects,
            counts.total_objects,
            counts.selected_triangles,
            output.view.segments.len()
        );
    }
    Ok(())
}
