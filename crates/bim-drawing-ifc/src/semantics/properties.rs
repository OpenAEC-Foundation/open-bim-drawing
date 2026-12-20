//! Resolve explicitly requested values. Decode a shared set once and retain links
//! rather than copying all of its values into each occurrence.
use super::*;
use ifc_lite_core::{AttributeValue as Attr, DecodedEntity, EntityDecoder, IfcType};
use ifc_lite_processing::data_model::property::{PropertyDecoder, PropertyScope};
use std::collections::{BTreeMap, BTreeSet, HashSet};

#[derive(Debug)]
pub struct ElementRecord {
    pub identity: RecordIdentity,
    pub ifc_type: String,
    pub name: Option<String>,
    pub membership: Membership,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Evidence {
    pub occurrence: RecordKey,
    pub set_id: u32,
    pub leaf_id: u32,
    pub type_id: Option<u32>,
    pub set: String,
    pub name: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Resolution<T> {
    Missing,
    Resolved { value: T, overridden: Vec<T> },
    Ambiguous(Vec<T>),
    Invalid(Vec<T>),
    Unsupported(Vec<T>),
}
impl<T> Resolution<T> {
    pub fn value(&self) -> Option<&T> {
        if let Self::Resolved { value, .. } = self {
            Some(value)
        } else {
            None
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Scalar {
    Text(String),
    Integer(i64),
    Real(f64),
    Boolean(bool),
    Unknown,
    Invalid,
    Unsupported,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    /// Explicit unit reference, or None for a unit from the project assignment.
    pub explicit_id: Option<u32>,
    pub symbol: String,
    pub si_scale: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PropertyValue {
    pub evidence: Evidence,
    pub ifc_type: String,
    pub raw: Scalar,
    pub unit: Option<Unit>,
}
impl PropertyValue {
    pub fn boolean(&self) -> Option<bool> {
        if let Scalar::Boolean(v) = self.raw {
            Some(v)
        } else {
            None
        }
    }
    pub fn text(&self) -> Option<&str> {
        if let Scalar::Text(s) = &self.raw {
            Some(s)
        } else {
            None
        }
    }
}
#[derive(Clone, Debug)]
pub(super) struct Fact {
    pub set: String,
    pub name: String,
    pub id: u32,
    pub ifc_type: String,
    pub raw: Scalar,
    pub unit: Option<Unit>,
    pub invalid: bool,
    pub is_quantity: bool,
}
impl SemanticRequest {
    pub fn with_property(mut self, set: &str, name: &str) -> Self {
        self.properties
            .entry(set.into())
            .or_default()
            .insert(name.into());
        self
    }
}
/// References stay in STEP space until the public query binds the occurrence.
#[derive(Debug, Default)]
pub(super) struct Definitions {
    direct: BTreeMap<u32, Vec<Arc<[u32]>>>,
    types: BTreeMap<u32, BTreeSet<u32>>,
    from_type: BTreeMap<u32, Vec<u32>>,
    values: BTreeMap<u32, Vec<Fact>>,
    broken: BTreeMap<u32, Option<(bool, String)>>,
}
#[derive(Debug)]
pub(super) enum Domain<'a> {
    Quantity,
    Property(&'a str),
}
impl Domain<'_> {
    fn accepts(&self, quantity: bool, set: &str) -> bool {
        match self {
            Self::Quantity => quantity,
            Self::Property(wanted) => !quantity && *wanted == set,
        }
    }
}
impl Definitions {
    pub fn record(&mut self, e: &DecodedEntity) {
        match e.ifc_type {
            IfcType::IfcRelDefinesByProperties => {
                let defs: Arc<[u32]> = e.get_refs(5).unwrap_or_default().into();
                for id in e.get_refs(4).unwrap_or_default() {
                    self.direct.entry(id).or_default().push(defs.clone());
                }
            }
            IfcType::IfcRelDefinesByType => {
                for id in e.get_refs(4).unwrap_or_default() {
                    self.types
                        .entry(id)
                        .or_default()
                        .insert(e.get_ref(5).unwrap_or(0));
                }
            }
            _ => {}
        }
    }
    pub fn read(
        &mut self,
        decoder: &mut EntityDecoder,
        units: Option<&DeclaredUnits>,
        request: &SemanticRequest,
        input_len: usize,
        diagnostics: &mut Vec<IfcDiagnostic>,
    ) {
        let mut sets = BTreeSet::new();
        for &ty in self.types.values().flatten() {
            if self.from_type.contains_key(&ty) {
                continue;
            }
            let ids = match decoder.decode_by_id(ty) {
                Ok(t) if t.ifc_type.is_subtype_of(IfcType::IfcTypeObject) => {
                    t.get_refs(5).unwrap_or_default()
                }
                _ => vec![0],
            };
            sets.extend(ids.iter().copied());
            self.from_type.insert(ty, ids);
        }
        let mut groups = HashSet::new();
        for group in self.direct.values().flatten() {
            if groups.insert(group.as_ptr()) {
                sets.extend(group.iter().copied());
            }
        }
        let mut reader = PropertyDecoder::for_input(input_len, PropertyScope::SingleValueOnly);
        for id in sets {
            let rows = decoder
                .decode_by_id(id)
                .ok()
                .and_then(|set| match set.ifc_type {
                    IfcType::IfcElementQuantity => {
                        super::quantities::read_set(&set, decoder, units)
                    }
                    IfcType::IfcPropertySet => read_set(&set, decoder, &mut reader, request, units),
                    other if other.is_subtype_of(IfcType::IfcPropertySetDefinition) => Some(vec![]),
                    _ => None,
                });
            match rows {
                Some(v) if !v.is_empty() => {
                    self.values.insert(id, v);
                }
                None => {
                    let field = decoder.decode_by_id(id).ok().and_then(|set| {
                        let quantity = match set.ifc_type {
                            IfcType::IfcPropertySet => false,
                            IfcType::IfcElementQuantity => true,
                            _ => return None,
                        };
                        Some((quantity, set.get_string(2)?.to_owned()))
                    });
                    self.broken.insert(id, field);
                    diagnostics.push(IfcDiagnostic {
                        code: "ifc.invalid_definition",
                        message: "Unreadable property or quantity set".into(),
                        object_step_id: Some(id),
                    });
                }
                _ => (),
            }
        }
    }
    pub(super) fn resolve<T>(
        &self,
        key: &RecordKey,
        domain: Domain<'_>,
        name: &str,
        build: impl Fn(&Fact, Evidence) -> T,
    ) -> Resolution<T> {
        let mut own = vec![];
        let mut inherited = vec![];
        let mut invalid = false;
        let mut unsupported = false;
        let mut broken = false;
        let mut visited = BTreeSet::new();
        let types = self.types.get(&key.step_id);
        let mut collect = |set_id: u32, ty: Option<u32>| {
            if !visited.insert((ty, set_id)) {
                return;
            }
            broken |= (ty.is_none() || own.is_empty())
                && (set_id == 0
                    || self.broken.get(&set_id).is_some_and(|field| {
                        field.as_ref().is_none_or(|(q, s)| domain.accepts(*q, s))
                    }));
            for f in self
                .values
                .get(&set_id)
                .into_iter()
                .flatten()
                .filter(|f| f.name == name && domain.accepts(f.is_quantity, &f.set))
            {
                if ty.is_none() || own.is_empty() {
                    invalid |= f.invalid;
                    unsupported |= matches!(f.raw, Scalar::Unsupported);
                }
                let value = build(
                    f,
                    Evidence {
                        occurrence: key.clone(),
                        set_id,
                        leaf_id: f.id,
                        type_id: ty,
                        set: f.set.clone(),
                        name: f.name.clone(),
                    },
                );
                if ty.is_none() {
                    own.push(value)
                } else {
                    inherited.push(value)
                }
            }
        };
        for group in self.direct.get(&key.step_id).into_iter().flatten() {
            if group.is_empty() {
                collect(0, None)
            }
            for &id in group.iter() {
                collect(id, None)
            }
        }
        for &ty in types.into_iter().flatten() {
            for &id in self.from_type.get(&ty).into_iter().flatten() {
                collect(id, Some(ty))
            }
        }
        let ambiguous = own.len() > 1
            || (own.is_empty() && (inherited.len() > 1 || types.is_some_and(|t| t.len() > 1)));
        if broken || invalid || unsupported || ambiguous {
            own.extend(inherited);
            return if broken || invalid {
                Resolution::Invalid(own)
            } else if ambiguous {
                Resolution::Ambiguous(own)
            } else {
                Resolution::Unsupported(own)
            };
        }
        match own.pop().or_else(|| inherited.pop()) {
            Some(value) => Resolution::Resolved {
                value,
                overridden: inherited,
            },
            None => Resolution::Missing,
        }
    }
}

fn read_set(
    set: &DecodedEntity,
    decoder: &mut EntityDecoder,
    reader: &mut PropertyDecoder,
    request: &SemanticRequest,
    units: Option<&DeclaredUnits>,
) -> Option<Vec<Fact>> {
    let mut out = vec![];
    let Some(set_name) = set.get_string(2) else {
        return Some(out);
    };
    let Some(wanted) = request.properties.get(set_name) else {
        return Some(out);
    };
    let mut leaves = vec![];
    for id in set.get_refs(4)? {
        let leaf = decoder.decode_by_id(id).ok()?;
        let name = leaf.get_string(0)?;
        if !wanted.contains(name) {
            continue;
        }
        if leaf.ifc_type == IfcType::IfcPropertySingleValue {
            leaves.push(leaf)
        } else {
            out.push(Fact {
                is_quantity: false,
                set: set_name.into(),
                name: name.into(),
                id,
                ifc_type: leaf.ifc_type.name().into(),
                raw: Scalar::Unsupported,
                unit: None,
                invalid: false,
            });
        }
    }
    if leaves.is_empty() {
        return Some(out);
    }
    let rows = reader.decode_set(decoder, set)?;
    let selected = rows
        .properties
        .into_iter()
        .filter(|r| wanted.contains(&r.name))
        .collect::<Vec<_>>();
    if selected.len() != leaves.len() {
        return None;
    }
    for (row, leaf) in selected.into_iter().zip(leaves) {
        let (ty, value) = row
            .nominal
            .as_ref()
            .and_then(Attr::as_typed)
            .unwrap_or(("", &Attr::Null));
        let raw = match (ty, value) {
            ("IFCBOOLEAN" | "IFCLOGICAL", _) => match value.as_logical() {
                Some(v) => v.to_bool().map_or(Scalar::Unknown, Scalar::Boolean),
                None => Scalar::Invalid,
            },
            (_, Attr::String(s)) => Scalar::Text(s.clone()),
            (_, Attr::Integer(n)) => Scalar::Integer(*n),
            (_, Attr::Float(n)) if n.is_finite() => Scalar::Real(*n),
            _ => Scalar::Invalid,
        };
        let explicit = leaf.get_ref(3);
        let malformed = !matches!(leaf.get(3), Some(Attr::EntityRef(_) | Attr::Null));
        let kind = match ifc_lite_core::measure_unit(ty) {
            Some(ifc_lite_core::MeasureUnit::Typed { unit_type, .. }) => Some(unit_type),
            Some(ifc_lite_core::MeasureUnit::Monetary) => Some("MONETARYUNIT"),
            _ => None,
        };
        let resolved = kind
            .filter(|_| !malformed)
            .and_then(|kind| unit(decoder, units, explicit, kind));
        let invalid = matches!(raw, Scalar::Invalid)
            || malformed
            || ((explicit.is_some() || kind.is_some()) && resolved.is_none());
        out.push(Fact {
            is_quantity: false,
            set: set_name.into(),
            name: row.name,
            id: leaf.id,
            ifc_type: ty.into(),
            raw,
            unit: resolved,
            invalid,
        });
    }
    Some(out)
}
impl SemanticIndex {
    pub fn elements(&self, scope: StoreyScope) -> Result<Vec<&ElementRecord>, QueryError> {
        let include = self.filter_storey(scope)?;
        Ok(self
            .elements
            .iter()
            .filter(|e| include(&e.membership))
            .collect())
    }
    pub fn property(
        &self,
        key: &RecordKey,
        set: &str,
        name: &str,
    ) -> Result<Resolution<PropertyValue>, QueryError> {
        let id = self.check_key(key)?;
        if self
            .elements
            .binary_search_by_key(&id, |e| e.identity.key.step_id)
            .is_err()
            && self
                .spaces
                .binary_search_by_key(&id, |e| e.identity.key.step_id)
                .is_err()
        {
            return Err(QueryError::WrongRecord);
        }
        if !self
            .request
            .properties
            .get(set)
            .is_some_and(|fields| fields.contains(name))
        {
            return Err(QueryError::NotRequested);
        }
        Ok(self
            .definitions
            .resolve(key, Domain::Property(set), name, |f, evidence| {
                PropertyValue {
                    evidence,
                    ifc_type: f.ifc_type.clone(),
                    raw: f.raw.clone(),
                    unit: f.unit.clone(),
                }
            }))
    }
}
