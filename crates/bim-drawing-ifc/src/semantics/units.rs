//! IFClite resolves the actual unit scale. Reject conflicting declarations
//! instead of inheriting the first unit in an unordered assignment.
use super::Unit;
use ifc_lite_core::{EntityDecoder, IfcType};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct DeclaredUnits(BTreeMap<String, Option<Unit>>);
impl DeclaredUnits {
    pub fn read(decoder: &mut EntityDecoder, project: u32) -> Option<Self> {
        let id = decoder.decode_by_id(project).ok()?.get_ref(8)?;
        let assignment = decoder.decode_by_id(id).ok()?;
        if assignment.ifc_type != IfcType::IfcUnitAssignment {
            return None;
        }
        let mut units = Self::default();
        for id in assignment.get_refs(0)? {
            let Ok(entity) = decoder.decode_by_id(id) else {
                continue;
            };
            let Some(kind) = entity.get_enum(1) else {
                continue;
            };
            let kind = kind.trim_matches('.').to_ascii_uppercase();
            let resolved = resolve(decoder, id, &kind).map(|u| Unit {
                explicit_id: None,
                ..u
            });
            units
                .0
                .entry(kind)
                .and_modify(|u| *u = None)
                .or_insert(resolved);
        }
        Some(units)
    }
    pub fn get(&self, kind: &str) -> Option<&Unit> {
        self.0.get(kind)?.as_ref()
    }
}
pub(super) fn unit(
    decoder: &mut EntityDecoder,
    units: Option<&DeclaredUnits>,
    reference: Option<u32>,
    kind: &str,
) -> Option<Unit> {
    match reference {
        Some(id) => resolve(decoder, id, kind),
        None => units?.get(kind).cloned(),
    }
}
fn resolve(decoder: &mut EntityDecoder, id: u32, kind: &str) -> Option<Unit> {
    let (actual, u, _) = ifc_lite_core::resolve_unit_by_ref(decoder, id)?;
    if actual.as_deref() != Some(kind) || !u.si_scale.is_finite() || u.si_scale <= 0. {
        return None;
    }
    let entity = decoder.decode_by_id(id).ok()?;
    if entity.ifc_type == IfcType::IfcSIUnit {
        let required = match kind {
            "AREAUNIT" => Some("SQUARE_METRE"),
            "LENGTHUNIT" => Some("METRE"),
            _ => None,
        };
        if let Some(name) = required {
            if !entity
                .get_enum(3)?
                .trim_matches('.')
                .eq_ignore_ascii_case(name)
            {
                return None;
            }
        }
    }
    Some(Unit {
        explicit_id: Some(id),
        symbol: u.symbol,
        si_scale: u.si_scale,
    })
}
