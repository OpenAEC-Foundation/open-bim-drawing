//! Diagnostic probe: inspect backend output without changing loader admission.
use ifc_lite_processing::{process, ProcessingRequest};

fn main() -> Result<(), String> {
    let path = std::env::args().nth(1).ok_or("Expected IFC filename")?;
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let result = ifc_lite_processing::run_on_geometry_pool(|| {
        process(
            &bytes,
            &ProcessingRequest::full_pass().instancing(false),
            &mut (),
        )
    })
    .map_err(|e| e.to_string())?;
    println!(
        "schema={} meshes={} unit_scale={:?}",
        result.metadata.schema_version,
        result.meshes.len(),
        result.metadata.length_unit_scale
    );
    println!("{:#?}", result.stats);
    if let Some(diagnostics) = &result.stats.geometry_diagnostics {
        let mut decoder = ifc_lite_core::EntityDecoder::new(&bytes);
        for host in &diagnostics.worst_hosts {
            println!("affected_product={}", host.product_id);
            if let Ok(entity) = decoder.decode_by_id(host.product_id) {
                println!(
                    "global_id={:?} name={:?}",
                    entity.get_string(0),
                    entity.get_string(2)
                );
            }
            for mesh in result
                .meshes
                .iter()
                .filter(|m| m.express_id == host.product_id)
            {
                println!(
                    "fallback_mesh type={} vertices={} triangles={}",
                    mesh.ifc_type,
                    mesh.positions.len() / 3,
                    mesh.indices.len() / 3
                );
            }
        }
    }
    Ok(())
}
