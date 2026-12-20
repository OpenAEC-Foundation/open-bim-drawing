use super::*;
use crate::{
    admission::{check_step_envelope, error},
    ifc_source_revision,
    storeys::global_id,
};
use ifc_lite_core::{
    decode_ifc_string, DecodedEntity, EntityDecoder, EntityScanner, SchemaVersion,
};
use std::collections::{BTreeMap, HashSet};

pub(super) fn text(e: &DecodedEntity, at: usize) -> Option<String> {
    e.get_string(at)
        .map(|s| decode_ifc_string(s).into())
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
    _request: &SemanticRequest,
) -> Result<SemanticIndex, IfcLoadError> {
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
    let mut scanner = EntityScanner::new(content);
    while let Some((id, kind, start, end)) = scanner.next_entity() {
        if !schema.is_subtype_of(kind, "IFCROOT") {
            continue;
        }
        let e = src
            .decoder
            .decode_at_uncached(start, end)
            .map_err(|_| error("ifc.invalid_step", "Invalid source record"))?;
        if let Some(gid) = e.get_string(0).and_then(global_id) {
            if !seen.insert(gid.clone()) {
                src.duplicates.insert(gid);
            }
        }
        if kind.eq_ignore_ascii_case("IFCBUILDINGSTOREY") {
            records.insert(id, e);
        }
    }
    drop(seen);
    let mut storeys = vec![];
    for e in records.values() {
        storeys.push(StoreyRecord {
            identity: src.identity(e),
            name: text(e, 2),
        });
    }
    Ok(SemanticIndex {
        scope,
        storeys,
        diagnostics: src.diagnostics,
    })
}
