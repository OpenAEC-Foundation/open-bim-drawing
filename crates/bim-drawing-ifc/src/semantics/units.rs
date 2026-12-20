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
            let Some(kind) = (if entity.ifc_type == IfcType::IfcMonetaryUnit {
                Some("MONETARYUNIT")
            } else {
                entity.get_enum(1)
            }) else {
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
    let (actual, u, monetary) = ifc_lite_core::resolve_unit_by_ref(decoder, id)?;
    let actual = if monetary {
        Some("MONETARYUNIT")
    } else {
        actual.as_deref()
    };
    if actual != Some(kind) || u.symbol.is_empty() || !u.si_scale.is_finite() || u.si_scale <= 0. {
        return None;
    }
    if matches!(kind, "AREAUNIT" | "LENGTHUNIT")
        || decoder.decode_by_id(id).ok()?.ifc_type == IfcType::IfcSIUnit
    {
        check_dimension(decoder, id, kind)?;
    }
    Some(Unit {
        explicit_id: Some(id),
        symbol: u.symbol,
        si_scale: u.si_scale,
    })
}

// The general display resolver accepts unknown prefixes at scale 1 and
// supports label-based fallback. Require explicit evidence for dimensions.
fn check_dimension(decoder: &mut EntityDecoder, mut id: u32, kind: &str) -> Option<()> {
    use ifc_lite_core::AttributeValue as Attr;
    let mut seen = std::collections::BTreeSet::new();
    while seen.insert(id) {
        let entity = decoder.decode_by_id(id).ok()?;
        if !entity.get_enum(1)?.eq_ignore_ascii_case(kind) {
            return None;
        }
        match entity.ifc_type {
            IfcType::IfcSIUnit => {
                match entity.get(2)? {
                    Attr::Null => {}
                    Attr::Enum(prefix) => {
                        ifc_lite_core::unit_labels::try_si_prefix_multiplier(prefix)?;
                    }
                    _ => return None,
                }
                let expected = match kind {
                    "AREAUNIT" => "SQUARE_METRE",
                    "LENGTHUNIT" => "METRE",
                    _ => return Some(()),
                };
                return entity
                    .get_enum(3)?
                    .eq_ignore_ascii_case(expected)
                    .then_some(());
            }
            IfcType::IfcConversionBasedUnit => {
                let measure = decoder.decode_by_id(entity.get_ref(3)?).ok()?;
                if measure.ifc_type != IfcType::IfcMeasureWithUnit {
                    return None;
                }
                let (ty, value) = measure.get(0)?.as_typed()?;
                let scale = value.as_float()?;
                if !scale.is_finite()
                    || scale <= 0.
                    || !matches!(ifc_lite_core::measure_unit(ty),Some(ifc_lite_core::MeasureUnit::Typed{unit_type,..}) if kind==unit_type)
                {
                    return None;
                }
                id = measure.get_ref(1)?;
            }
            _ => return None,
        }
    }
    None
}
