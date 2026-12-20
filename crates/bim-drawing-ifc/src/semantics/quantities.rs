//! Only authored floor areas. A length unit cannot stand in for an area unit.
use super::{
    properties::{Domain, Fact},
    *,
};
use ifc_lite_core::{DecodedEntity, EntityDecoder};
use ifc_lite_processing::data_model::quantity::{decode_quantity_records, QuantityDecodeMode};

#[derive(Clone, Debug, PartialEq)]
pub struct AreaValue {
    pub evidence: Evidence,
    pub raw: f64,
    pub unit: Option<Unit>,
    pub square_metres: Option<f64>,
}

pub(super) fn read_set(
    set: &DecodedEntity,
    decoder: &mut EntityDecoder,
    units: Option<&DeclaredUnits>,
) -> Option<Vec<Fact>> {
    if !matches!(
        set.get_string(2),
        Some("BaseQuantities" | "Qto_SpaceBaseQuantities")
    ) {
        return Some(vec![]);
    }
    let rows = decode_quantity_records(decoder, set, None, QuantityDecodeMode::AuthoredAnalysis)?;
    let members = set.get(5)?.as_list()?;
    if members.len() != rows.records.len() + rows.rejected_members {
        return None;
    }
    if rows.rejected_members != 0 {
        // IFClite returns only simple quantities. Unrelated named complex
        // quantities cannot change either requested value.
        let parsed = rows
            .records
            .iter()
            .map(|r| r.id)
            .collect::<std::collections::HashSet<_>>();
        for member in members {
            let id = member.as_entity_ref()?;
            if parsed.contains(&id) {
                continue;
            }
            let q = decoder.decode_by_id(id).ok()?;
            if q.ifc_type != ifc_lite_core::IfcType::IfcPhysicalComplexQuantity
                || matches!(q.get_string(0)?, "" | "NetFloorArea" | "GrossFloorArea")
            {
                return None;
            }
        }
    }
    let mut out = vec![];
    for row in rows.records {
        if !matches!(row.value.name.as_str(), "NetFloorArea" | "GrossFloorArea") {
            continue;
        }
        let raw = row.value.value;
        let resolved = if row.invalid_unit_ref {
            None
        } else {
            unit(decoder, units, row.unit_id, "AREAUNIT")
        };
        let invalid = row.value.kind != "Area"
            || raw < 0.
            || resolved
                .as_ref()
                .is_none_or(|u| !(raw * u.si_scale).is_finite());
        out.push(Fact {
            set: rows.name.clone(),
            name: row.value.name,
            id: row.id,
            is_quantity: true,
            ifc_type: row.value.kind.into(),
            raw: Scalar::Real(raw),
            unit: resolved,
            invalid,
        });
    }
    Some(out)
}
impl SemanticIndex {
    pub(super) fn area(&self, key: &RecordKey, name: &str) -> Resolution<AreaValue> {
        self.definitions
            .resolve(key, Domain::Quantity, name, |f, evidence| {
                let Scalar::Real(raw) = f.raw else {
                    unreachable!("quantity facts carry numeric values")
                };
                AreaValue {
                    evidence,
                    raw,
                    unit: f.unit.clone(),
                    square_metres: f
                        .unit
                        .as_ref()
                        .filter(|_| !f.invalid)
                        .map(|u| raw * u.si_scale),
                }
            })
    }
}
