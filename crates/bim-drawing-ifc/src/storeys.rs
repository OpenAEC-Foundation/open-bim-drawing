// Adapted from Bjorn Fidder IFC2PLAN; LGPL-3.0-or-later.
// Modified 2026-12-02 for independent owned metadata.
use crate::IfcStorey;
use ifc_lite_core::{decode_ifc_string, EntityDecoder, EntityScanner};
use ifc_lite_geometry::placement::resolve_object_placement;
use std::collections::BTreeSet;
pub(crate) fn global_id(value: &str) -> Option<String> {
    (value.len() == 22
        && value.as_bytes()[0] <= b'3'
        && value.as_bytes()[0] >= b'0'
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$'))
    .then(|| value.to_owned())
}

type ProjectAndStoreys = (
    Option<String>,
    Vec<IfcStorey>,
    BTreeSet<String>,
    Option<BTreeSet<u32>>,
);

pub(crate) fn read_project_and_storeys(
    content: &[u8],
    scale: f64,
    building_z: f64,
    cancel: &crate::IfcLoadCancellation,
) -> Result<ProjectAndStoreys, crate::IfcLoadError> {
    let mut scanner = EntityScanner::new(content);
    let mut decoder = EntityDecoder::new(content);
    let mut storeys = Vec::new();
    let mut projects = Vec::new();
    let mut external_features = Some(BTreeSet::new());
    let schema = ifc_lite_core::parser::header::first_declared_schema(
        content,
        ifc_lite_core::SchemaVersion::from_file_schema,
    );
    let mut seen_ids = std::collections::HashSet::new();
    let mut ambiguous_ids = std::collections::BTreeSet::new();
    while let Some((id, keyword, start, end)) = scanner.next_entity() {
        cancel.check()?;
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
        if keyword.eq_ignore_ascii_case("IFCRELVOIDSELEMENT")
            || keyword.eq_ignore_ascii_case("IFCRELPROJECTSELEMENT")
        {
            if let Some(host) = decoder
                .decode_at_uncached(start, end)
                .ok()
                .and_then(|e| e.get_ref(4))
            {
                if let Some(known) = &mut external_features {
                    known.insert(host);
                }
            } else {
                external_features = None;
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
    Ok((project, storeys, ambiguous_ids, external_features))
}

/// Source details needed to rehydrate a previously accepted view. No new
/// geometry, object continuity or validity of a stored drawing is inferred.
#[derive(Debug)]
pub struct IfcReferenceMetadata {
    pub project: String,
    /// Only unambiguous placement-based elevations, in metres.
    pub elevations: std::collections::HashMap<String, f64>,
    /// Unique source GlobalId to STEP number and uppercase entity name.
    pub products: std::collections::HashMap<String, (u32, String)>,
}

/// Recheck STEP admission without meshing. Callers must also verify the
/// exact source revision and recipe before using a stored projection.
pub fn read_ifc_reference_metadata(bytes: &[u8]) -> Option<IfcReferenceMetadata> {
    let content = crate::admission::check_step_envelope(bytes).ok()?;
    let schema = ifc_lite_core::parser::header::first_declared_schema(
        content,
        ifc_lite_core::SchemaVersion::from_file_schema,
    )?;
    let mut scanner = EntityScanner::new(content);
    let mut decoder = EntityDecoder::new(content);
    let mut project = None;
    let mut elevations = std::collections::HashMap::new();
    let mut products = std::collections::HashMap::new();
    let mut seen = std::collections::HashSet::new();
    while let Some((id, kind, start, end)) = scanner.next_entity() {
        if !schema.is_subtype_of(kind, "IFCROOT") {
            continue;
        }
        let entity = decoder.decode_at_uncached(start, end).ok()?;
        let guid = entity.get_string(0).and_then(global_id);
        if kind.eq_ignore_ascii_case("IFCPROJECT") {
            if project.replace(guid.clone()?).is_some() {
                return None;
            }
        }
        let Some(guid) = guid else {
            continue;
        };
        if !seen.insert(guid.clone()) {
            return None;
        }
        if kind.eq_ignore_ascii_case("IFCBUILDINGSTOREY") && entity.get_ref(5).is_some() {
            if let Some(matrix) = resolve_object_placement(&entity, &mut decoder)
                .ok()
                .flatten()
            {
                let z = matrix[(2, 3)] * decoder.length_unit_scale();
                if z.is_finite() {
                    elevations.insert(guid.clone(), z);
                }
            }
        }
        if schema.is_subtype_of(kind, "IFCPRODUCT") {
            products.insert(guid, (id, kind.to_ascii_uppercase()));
        }
    }
    Some(IfcReferenceMetadata {
        project: project?,
        elevations,
        products,
    })
}

#[cfg(test)]
#[test]
fn reference_metadata_needs_no_geometry_pass_and_rejects_duplicate_identity() {
    let source = include_str!("../tests/fixtures/two-walls.ifc");
    let before = crate::BACKEND_PASSES.with(|n| n.get());
    let index = read_ifc_reference_metadata(source.as_bytes()).unwrap();
    assert!(!index.products.is_empty());
    assert!(!index.elevations.is_empty());
    let id = index
        .products
        .keys()
        .find(|id| !index.elevations.contains_key(*id))
        .unwrap();
    assert!(read_ifc_reference_metadata(source.replace(id, &index.project).as_bytes()).is_none());
    assert_eq!(crate::BACKEND_PASSES.with(|n| n.get()), before);
}
