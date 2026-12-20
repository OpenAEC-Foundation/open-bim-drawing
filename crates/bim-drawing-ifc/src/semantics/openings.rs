//! Explicit openings only. Fillings are shared by all candidate hosts.
use super::{
    relationships::{element, key, shape_ok, Groups},
    *,
};
use ifc_lite_core::{DecodedEntity, SchemaVersion};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug)]
pub struct FillingRecord {
    pub relation: RecordKey,
    pub element: RecordKey,
    pub ifc_type: String,
}

#[derive(Debug)]
pub struct OpeningRecord {
    /// The IfcRelVoidsElement, independently of other links to the same opening.
    pub relation: RecordKey,
    pub opening: RecordKey,
    /// More than one void relationship targets this opening.
    pub ambiguous_host: bool,
    /// Every IfcRelFillsElement, including multiple or repeated assignments.
    pub fillings: Arc<[FillingRecord]>,
}

impl SemanticIndex {
    /// The host key can come from a storey selection. The linked items are
    /// resolved across the entire source, independent of geometry selection.
    pub fn openings(&self, host: &RecordKey) -> Result<&[OpeningRecord], QueryError> {
        let id = self.element_id(host)?;
        self.relations()?.openings.get(id)
    }
}

#[derive(Default)]
struct Candidates {
    hosts: Vec<(u32, u32)>,
    fills: Vec<FillingRecord>,
    incomplete: bool,
}

pub(super) fn build(
    schema: SchemaVersion,
    scope: &Arc<Scope>,
    elements: &[ElementRecord],
    links: &[DecodedEntity],
    diagnostics: &mut Vec<IfcDiagnostic>,
) -> Groups<OpeningRecord> {
    let mut out = Groups::default();
    let mut candidates = BTreeMap::<u32, Candidates>::new();
    let mut assigned = BTreeSet::new();
    let key = |id| key(scope, id);
    let mut report = |id, code, message: &str| {
        diagnostics.push(IfcDiagnostic {
            code,
            object_step_id: Some(id),
            message: message.into(),
        })
    };
    for e in links {
        let void = e.ifc_type == ifc_lite_core::IfcType::IfcRelVoidsElement;
        let (opening, target) = if void {
            (e.get_ref(5), e.get_ref(4))
        } else {
            (e.get_ref(4), e.get_ref(5))
        };
        let op = opening
            .and_then(|id| element(elements, id))
            .filter(|el| schema.is_subtype_of(&el.ifc_type, "IFCOPENINGELEMENT"));
        let other = target
            .filter(|id| Some(*id) != opening)
            .and_then(|id| element(elements, id));
        let valid = shape_ok(schema, e)
            && [4, 5]
                .iter()
                .all(|i| matches!(e.get(*i), Some(ifc_lite_core::AttributeValue::EntityRef(_))));
        let (Some(op), Some(other), true) = (op, other, valid) else {
            if void {
                out.incomplete.extend(target);
            }
            if let Some(id) = opening {
                candidates.entry(id).or_default().incomplete = true;
            }
            report(
                e.id,
                "ifc.incomplete_opening",
                "Damaged or unsupported void/fill endpoints",
            );
            continue;
        };
        let id = op.identity.key.step_id;
        let target = other.identity.key.step_id;
        let row = candidates.entry(id).or_default();
        if void {
            row.hosts.push((e.id, target));
        } else {
            if !assigned.insert(target) {
                report(
                    e.id,
                    "ifc.repeated_filling",
                    "Element appears in multiple filling assignments",
                );
            }
            row.fills.push(FillingRecord {
                relation: key(e.id),
                element: key(target),
                ifc_type: other.ifc_type.clone(),
            });
        }
    }
    for (opening, mut row) in candidates {
        if row.hosts.is_empty() {
            for fill in &row.fills {
                report(
                    fill.relation.step_id,
                    "ifc.orphan_filling",
                    "Filling without a valid host",
                );
            }
            continue;
        }
        let ambiguous_host = row.hosts.len() > 1;
        if ambiguous_host {
            report(
                opening,
                "ifc.multiple_voids",
                "Multiple candidate void relationships",
            )
        }
        if row.fills.len() > 1 {
            report(
                opening,
                "ifc.multiple_fillings",
                "Multiple candidate fillings",
            )
        }
        row.fills.sort_unstable_by_key(|r| r.relation.step_id);
        let fillings: Arc<[FillingRecord]> = row.fills.into();
        for (relation, host) in row.hosts {
            if row.incomplete {
                out.incomplete.insert(host);
            }
            out.push(
                host,
                OpeningRecord {
                    relation: key(relation),
                    opening: key(opening),
                    ambiguous_host,
                    fillings: fillings.clone(),
                },
            );
        }
    }
    for rows in out.rows.values_mut() {
        rows.sort_unstable_by_key(|r| r.relation.step_id)
    }
    out
}
