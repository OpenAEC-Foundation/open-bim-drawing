// Adapted from Bjorn Fidder IFC2PLAN; LGPL-3.0-or-later.
// Modified 2026-12-02 for independent owned metadata.
use crate::IfcStorey;
use ifc_lite_core::{decode_ifc_string, EntityDecoder, EntityScanner};
use ifc_lite_geometry::placement::resolve_object_placement;
pub(crate) fn global_id(value: &str) -> Option<String> {
    (value.len() == 22
        && value.as_bytes()[0] <= b'3'
        && value.as_bytes()[0] >= b'0'
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$'))
    .then(|| value.to_owned())
}

pub(crate) fn read_project_and_storeys(
    content: &[u8],
    scale: f64,
    building_z: f64,
) -> (
    Option<String>,
    Vec<IfcStorey>,
    std::collections::BTreeSet<String>,
) {
    let mut scanner = EntityScanner::new(content);
    let mut decoder = EntityDecoder::new(content);
    let mut storeys = Vec::new();
    let mut projects = Vec::new();
    let schema = ifc_lite_core::parser::header::first_declared_schema(
        content,
        ifc_lite_core::SchemaVersion::from_file_schema,
    );
    let mut seen_ids = std::collections::HashSet::new();
    let mut ambiguous_ids = std::collections::BTreeSet::new();
    while let Some((id, keyword, start, end)) = scanner.next_entity() {
        // Identity is a property of the source, not its drawable mesh subset.
        // Include representation-free products, excluded openings, and all other
        // IfcRoot instances using the source schema's actual inheritance graph.
        if schema.is_some_and(|s| s.is_subtype_of(keyword, "IFCROOT")) {
            if let Some(guid) = decoder
                // Do not retain decoded model records just to classify IDs.
                .decode_at_uncached(start, end)
                .ok()
                .and_then(|e| e.get_string(0).and_then(global_id))
            {
                if !seen_ids.insert(guid.clone()) {
                    ambiguous_ids.insert(guid);
                }
            }
        }
        if keyword.eq_ignore_ascii_case("IFCPROJECT") {
            projects.push(
                decoder
                    .decode_at(start, end)
                    .ok()
                    .and_then(|project| project.get_string(0).and_then(global_id)),
            );
        }
        if !keyword.eq_ignore_ascii_case("IFCBUILDINGSTOREY") {
            continue;
        }
        let Ok(storey) = decoder.decode_at(start, end) else {
            continue;
        };
        let text = |i| {
            storey
                .get_string(i)
                .map(|s| decode_ifc_string(s).trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let name = text(2)
            .or_else(|| text(7))
            .unwrap_or_else(|| format!("Storey #{id}"));
        let elevation = storey
            .get_ref(5)
            .and_then(|_| {
                resolve_object_placement(&storey, &mut decoder)
                    .ok()
                    .flatten()
            })
            .map(|m| m[(2, 3)] * scale)
            .or_else(|| storey.get_float(9).map(|z| building_z + z * scale));
        if let Some(elevation) = elevation.filter(|z| z.is_finite()) {
            storeys.push(IfcStorey {
                step_id: id,
                global_id: storey.get_string(0).and_then(global_id),
                name,
                elevation_metres: elevation,
            });
        }
    }
    storeys.sort_by(|a, b| {
        a.elevation_metres
            .total_cmp(&b.elevation_metres)
            .then(a.step_id.cmp(&b.step_id))
    });
    let project = if projects.len() == 1 {
        projects.pop().flatten()
    } else {
        None
    };
    (project, storeys, ambiguous_ids)
}
