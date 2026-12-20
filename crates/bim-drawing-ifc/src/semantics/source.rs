use super::*;
use crate::{
    admission::{check_step_envelope, error},
    ifc_source_revision,
    storeys::global_id,
};
use ifc_lite_core::{DecodedEntity, EntityDecoder, EntityScanner, SchemaVersion};
use std::collections::{BTreeMap, HashSet};

pub(super) fn text(e: &DecodedEntity, at: usize) -> Option<String> {
    e.get_string(at)
        .map(str::to_owned)
        .filter(|s: &String| !s.trim().is_empty())
}

struct Source<'a> {
    decoder: EntityDecoder<'a>,
    scope: Arc<Scope>,
    duplicates: HashSet<String>,
    diagnostics: Vec<IfcDiagnostic>,
}
impl Source<'_> {
    fn identity(&mut self, e: &DecodedEntity) -> RecordIdentity {
        let raw_global_id = e.get_string(0).map(str::to_owned);
        let status = match raw_global_id.as_deref() {
            None => IdentityStatus::Missing,
            Some(s) if global_id(s).is_none() => IdentityStatus::Invalid,
            Some(s) if self.duplicates.contains(s) => IdentityStatus::Duplicate,
            _ => IdentityStatus::Unique,
        };
        if status != IdentityStatus::Unique {
            self.diagnostics.push(IfcDiagnostic {
                code: "ifc.semantic_identity",
                message: format!("{status:?} GlobalId"),
                object_step_id: Some(e.id),
            });
        }
        RecordIdentity {
            key: RecordKey {
                scope: self.scope.clone(),
                step_id: e.id,
            },
            raw_global_id,
            status,
        }
    }
}

/// Read the selected facts without invoking the tessellator or retaining the IFC file.
pub fn read_semantics(
    bytes: &[u8],
    source: &IfcSourceDescriptor,
    request: &SemanticRequest,
) -> Result<SemanticIndex, IfcLoadError> {
    #[cfg(test)]
    SEMANTIC_READS.set(SEMANTIC_READS.get() + 1);
    if [&source.identity, &source.coordinate_system]
        .iter()
        .any(|id| id.scheme.is_empty() || id.value.is_empty())
    {
        return Err(error("ifc.invalid_source", "Empty source/frame identity"));
    }
    let content = check_step_envelope(bytes)?;
    let scope = Arc::new(Scope {
        source: source.identity.clone(),
        frame: source.coordinate_system.clone(),
        revision: ifc_source_revision(bytes),
    });
    let schema = ifc_lite_core::parser::header::first_declared_schema(
        content,
        SchemaVersion::from_file_schema,
    )
    .ok_or_else(|| error("ifc.invalid_step", "Unknown schema"))?;
    let index = Arc::new(ifc_lite_core::build_entity_index(content));
    let mut src = Source {
        decoder: EntityDecoder::with_arc_index(content, index),
        scope: scope.clone(),
        duplicates: HashSet::new(),
        diagnostics: vec![],
    };
    let mut seen = HashSet::new();
    let mut records = BTreeMap::new();
    let mut hierarchy = spatial::Hierarchy::default();
    let mut definitions = properties::Definitions::default();
    let mut element_rows = BTreeMap::new();
    let mut links = request.relationships.then(relationships::RawLinks::default);
    let mut projects = vec![];
    let mut scanner = EntityScanner::new(content);
    while let Some((id, kind, start, end)) = scanner.next_entity() {
        let declared_root = schema.is_subtype_of(kind, "IFCROOT");
        if !declared_root
            && !(request.relationships
                && (kind.eq_ignore_ascii_case("IFCRELSPACEBOUNDARY1STLEVEL")
                    || kind.eq_ignore_ascii_case("IFCRELSPACEBOUNDARY2NDLEVEL")))
        {
            continue;
        }
        let e = src
            .decoder
            .decode_at_uncached(start, end)
            .map_err(|_| error("ifc.invalid_step", "Invalid source record"))?;
        if let Some(links) = &mut links {
            links.record(&e, request.relationship_limit.unwrap_or(usize::MAX))?;
        }
        // Keep unsupported relationship variants for diagnostics only. Opting
        // in must never change which declared roots participate in identity.
        if !declared_root {
            continue;
        }
        if let Some(gid) = e.get_string(0).and_then(global_id) {
            if !seen.insert(gid.clone()) {
                src.duplicates.insert(gid);
            }
        }
        hierarchy.record(kind, &e);
        definitions.record(&e);
        if schema.is_subtype_of(kind, "IFCELEMENT") {
            element_rows.insert(id, (kind.to_ascii_uppercase(), e));
            continue;
        }
        if kind.eq_ignore_ascii_case("IFCPROJECT") {
            projects.push(id);
        }
        if kind.eq_ignore_ascii_case("IFCBUILDINGSTOREY") || schema.is_subtype_of(kind, "IFCSPACE")
        {
            records.insert(id, e);
        }
    }
    drop(seen);
    let mut storeys = vec![];
    let units = match projects.as_slice() {
        [id] => DeclaredUnits::read(&mut src.decoder, *id),
        _ => {
            src.diagnostics.push(IfcDiagnostic {
                code: "ifc.unresolved_project_units",
                message: "Project units require exactly one project".into(),
                object_step_id: None,
            });
            None
        }
    };
    let mut spaces = vec![];
    for e in records.values() {
        if e.ifc_type != ifc_lite_core::IfcType::IfcBuildingStorey {
            let membership = hierarchy.membership(e.id, &scope);
            let placement = spatial::placement(e, &mut src.decoder, units.as_ref());
            if placement == Placement::Invalid {
                src.diagnostics.push(IfcDiagnostic {
                    code: "ifc.invalid_placement",
                    message: "Unresolved space placement or length units".into(),
                    object_step_id: Some(e.id),
                });
            }
            if !matches!(membership, Membership::Storey(_)) {
                src.diagnostics.push(IfcDiagnostic {
                    code: "ifc.unresolved_storey",
                    message: format!("{membership:?}"),
                    object_step_id: Some(e.id),
                });
            }
            spaces.push(SpaceRecord {
                identity: src.identity(e),
                name: text(e, 2),
                long_name: text(e, 7),
                placement,
                membership,
            });
            continue;
        }
        storeys.push(StoreyRecord {
            identity: src.identity(e),
            name: text(e, 2),
        });
    }
    let elements: Vec<_> = element_rows
        .into_values()
        .map(|(ifc_type, e)| ElementRecord {
            identity: src.identity(&e),
            name: text(&e, 2),
            ifc_type,
            membership: hierarchy.membership(e.id, &scope),
        })
        .collect();
    definitions.read(
        &mut src.decoder,
        units.as_ref(),
        request,
        content.len(),
        &mut src.diagnostics,
    );
    let relationships = links.map(|links| relationships::Relationships {
        counts: links.counts,
        openings: openings::build(
            schema,
            &scope,
            &elements,
            &links.openings,
            &mut src.diagnostics,
        ),
        boundaries: boundaries::Boundaries::build(
            schema,
            &scope,
            &elements,
            &links.boundaries,
            &mut src.decoder,
            &mut src.diagnostics,
        ),
        incomplete: links.incomplete(&scope, &src.diagnostics),
    });
    Ok(SemanticIndex {
        relationships,
        request: request.clone(),
        elements,
        definitions,
        scope,
        storeys,
        spaces,
        diagnostics: src.diagnostics,
    })
}
