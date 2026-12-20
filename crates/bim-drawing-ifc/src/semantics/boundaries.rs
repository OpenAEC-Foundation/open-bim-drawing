//! Authored space boundaries, including virtual and external endpoints.
use super::{
    relationships::{element, key, shape_ok, Groups},
    *,
};
use ifc_lite_core::{AttributeValue as Attr, DecodedEntity, EntityDecoder, SchemaVersion};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryLevel {
    Base,
    First,
    Second,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryPhysical {
    Physical,
    Virtual,
    NotDefined,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundarySide {
    Internal,
    External,
    ExternalEarth,
    ExternalWater,
    ExternalFire,
    NotDefined,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryRecord {
    pub relation: RecordKey,
    /// Either an IfcSpace or an external spatial element. The latter is not a room.
    pub space: RecordKey,
    pub external_space: bool,
    pub element: Option<RecordKey>,
    pub physical: BoundaryPhysical,
    pub side: BoundarySide,
    /// A reference only. It supplies no evaluated contour.
    pub connection_geometry: Option<RecordKey>,
    pub level: BoundaryLevel,
    pub parent: Option<RecordKey>,
    pub corresponding: Option<RecordKey>,
}
#[derive(Debug, Default)]
pub(super) struct Boundaries {
    spaces: Groups<BoundaryRecord>,
    elements: Groups<BoundaryRecord>,
}
impl SemanticIndex {
    pub fn boundaries(&self, space: &RecordKey) -> Result<&[BoundaryRecord], QueryError> {
        let id = self.check_key(space)?;
        let groups = &self.relations()?.boundaries.spaces;
        if !groups.rows.contains_key(&id)
            && self
                .spaces
                .binary_search_by_key(&id, |r| r.identity.key.step_id)
                .is_err()
        {
            return Err(QueryError::WrongRecord);
        }
        groups.get(id)
    }
    pub fn boundaries_for_element(
        &self,
        element: &RecordKey,
    ) -> Result<&[BoundaryRecord], QueryError> {
        let id = self.element_id(element)?;
        self.relations()?.boundaries.elements.get(id)
    }
}

fn reference(
    schema: SchemaVersion,
    e: &DecodedEntity,
    field: &str,
) -> Result<Option<u32>, &'static str> {
    let slot = schema
        .attribute(e.ifc_type.as_str(), field)
        .ok_or("Unsupported boundary field")?;
    match e.get(slot.index) {
        Some(Attr::EntityRef(id)) => Ok(Some(*id)),
        Some(Attr::Null) if slot.optional => Ok(None),
        _ => Err("Invalid or missing boundary reference"),
    }
}

// Classify each parent chain once. A repeated node on the current path
// marks both the cycle and all routes leading into it as damaged.
fn invalid_parents(rows: &BTreeMap<u32, DecodedEntity>) -> BTreeSet<u32> {
    let mut bad = BTreeSet::new();
    let mut done = BTreeSet::new();
    for &id in rows.keys() {
        if done.contains(&id) {
            continue;
        }
        let mut path = BTreeSet::new();
        let mut at = id;
        let invalid = loop {
            if done.contains(&at) {
                break bad.contains(&at);
            }
            if !path.insert(at) {
                break true;
            }
            let Some(e) = rows.get(&at) else { break true };
            let Some(next) = e.get_ref(9) else {
                break false;
            };
            at = next;
        };
        if invalid {
            bad.extend(path.iter().copied())
        }
        done.extend(path);
    }
    bad
}
struct Reader<'a, 'b> {
    schema: SchemaVersion,
    scope: &'a Arc<Scope>,
    elements: &'a [ElementRecord],
    rows: &'a BTreeMap<u32, DecodedEntity>,
    decoder: &'a mut EntityDecoder<'b>,
}
impl Reader<'_, '_> {
    fn read(&mut self, e: &DecodedEntity) -> Result<BoundaryRecord, &'static str> {
        use ifc_lite_core::IfcType::*;
        let schema = self.schema;
        if !shape_ok(schema, e) {
            return Err("Unsupported or truncated boundary");
        }
        let level = match e.ifc_type {
            IfcRelSpaceBoundary1stLevel => BoundaryLevel::First,
            IfcRelSpaceBoundary2ndLevel => BoundaryLevel::Second,
            _ => BoundaryLevel::Base,
        };
        let reference = |name| reference(schema, e, name);
        let space = reference("RelatingSpace")?.ok_or("Missing space")?;
        let spatial = self
            .decoder
            .decode_by_id(space)
            .map_err(|_| "Dangling space")?;
        let kind = spatial.ifc_type.as_str();
        let external_space = schema != SchemaVersion::Ifc2x3
            && schema.is_subtype_of(kind, "IFCEXTERNALSPATIALELEMENT");
        if !external_space && !schema.is_subtype_of(kind, "IFCSPACE") {
            return Err("Unsupported space endpoint");
        }
        let related = reference("RelatedBuildingElement")?;
        if related.is_some_and(|id| element(self.elements, id).is_none()) {
            return Err("Invalid related element");
        }
        let geometry = reference("ConnectionGeometry")?;
        if let Some(id) = geometry {
            let g = self
                .decoder
                .decode_by_id(id)
                .map_err(|_| "Dangling connection geometry")?;
            if !schema.is_subtype_of(g.ifc_type.as_str(), "IFCCONNECTIONGEOMETRY") {
                return Err("Invalid connection geometry");
            }
        }
        let physical = match e.get_enum(7) {
            Some("PHYSICAL") => BoundaryPhysical::Physical,
            Some("VIRTUAL") => BoundaryPhysical::Virtual,
            Some("NOTDEFINED") => BoundaryPhysical::NotDefined,
            _ => return Err("Invalid physical boundary flag"),
        };
        let side = match e.get_enum(8) {
            Some("INTERNAL") => BoundarySide::Internal,
            Some("EXTERNAL") => BoundarySide::External,
            Some("EXTERNAL_EARTH") if schema != SchemaVersion::Ifc2x3 => {
                BoundarySide::ExternalEarth
            }
            Some("EXTERNAL_WATER") if schema != SchemaVersion::Ifc2x3 => {
                BoundarySide::ExternalWater
            }
            Some("EXTERNAL_FIRE") if schema != SchemaVersion::Ifc2x3 => BoundarySide::ExternalFire,
            Some("NOTDEFINED") => BoundarySide::NotDefined,
            _ => return Err("Invalid internal/external boundary flag"),
        };
        let parent = if level == BoundaryLevel::Base {
            None
        } else {
            reference("ParentBoundary")?
        };
        let corresponding = if level == BoundaryLevel::Second {
            reference("CorrespondingBoundary")?
        } else {
            None
        };
        if let Some(id) = parent {
            let row = self.rows.get(&id).ok_or("Dangling parent")?;
            if row.ifc_type == IfcRelSpaceBoundary || row.get_ref(4) != Some(space) {
                return Err("Invalid boundary parent");
            }
        }
        if let Some(id) = corresponding {
            if id == e.id
                || self
                    .rows
                    .get(&id)
                    .is_none_or(|r| r.ifc_type != IfcRelSpaceBoundary2ndLevel)
            {
                return Err("Invalid corresponding boundary");
            }
        }
        let key = |id| key(self.scope, id);
        Ok(BoundaryRecord {
            relation: key(e.id),
            space: key(space),
            external_space,
            element: related.map(key),
            physical,
            side,
            connection_geometry: geometry.map(key),
            level,
            parent: parent.map(key),
            corresponding: corresponding.map(key),
        })
    }
}
impl Boundaries {
    pub fn build(
        schema: SchemaVersion,
        scope: &Arc<Scope>,
        elements: &[ElementRecord],
        rows: &BTreeMap<u32, DecodedEntity>,
        decoder: &mut EntityDecoder,
        diagnostics: &mut Vec<IfcDiagnostic>,
    ) -> Self {
        let bad = invalid_parents(rows);
        let mut reader = Reader {
            schema,
            scope,
            elements,
            rows,
            decoder,
        };
        let mut out = Self::default();
        for e in rows.values() {
            let record = if bad.contains(&e.id) {
                Err("Cyclic or dangling boundary parent")
            } else {
                reader.read(e)
            };
            match record {
                Ok(r) => {
                    if let Some(k) = &r.element {
                        out.elements.push(k.step_id, r.clone())
                    }
                    out.spaces.push(r.space.step_id, r);
                }
                Err(message) => {
                    out.spaces.incomplete.extend(e.get_ref(4));
                    out.elements.incomplete.extend(e.get_ref(5));
                    diagnostics.push(IfcDiagnostic {
                        code: "ifc.incomplete_boundary",
                        object_step_id: Some(e.id),
                        message: message.into(),
                    });
                }
            }
        }
        out
    }
}
