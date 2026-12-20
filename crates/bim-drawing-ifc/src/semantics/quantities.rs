//! Only authored floor areas. A length unit cannot stand in for an area unit.
use super::{
    properties::{unit, Fact},
    *,
};
use ifc_lite_core::{DecodedEntity, EntityDecoder, ProjectUnits};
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
    units: Option<&ProjectUnits>,
) -> Option<Vec<Fact>> {
    if !matches!(
        set.get_string(2),
        Some("BaseQuantities" | "Qto_SpaceBaseQuantities")
    ) {
        return Some(vec![]);
    }
    let rows = decode_quantity_records(decoder, set, None, QuantityDecodeMode::AuthoredAnalysis)?;
    if rows.rejected_members != 0 || set.get_refs(5)?.len() != rows.records.len() {
        return None;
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
        self.definitions.resolve(
            key,
            |f| f.is_quantity && f.name == name,
            |f, evidence| {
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
            },
        )
    }
}
