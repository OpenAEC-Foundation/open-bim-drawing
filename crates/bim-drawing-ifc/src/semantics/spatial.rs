use super::*;
use ifc_lite_core::{DecodedEntity, EntityDecoder};
use std::collections::{BTreeMap, HashSet};
#[derive(Clone, Debug)]
pub enum StoreyScope {
    All,
    One(RecordKey),
    Unresolved,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Membership {
    Storey(RecordKey),
    Unassigned,
    Conflicting,
    Cyclic,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Placement {
    Missing,
    Invalid,
    /// Row-major world transform, Z up. Only the translation is in metres.
    WorldMetres([[f64; 4]; 4]),
}
#[derive(Debug)]
pub struct SpaceRecord {
    pub identity: RecordIdentity,
    pub name: Option<String>,
    pub long_name: Option<String>,
    pub placement: Placement,
    pub membership: Membership,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryError {
    ForeignSource,
    WrongRecord,
    NotRequested,
    /// A damaged relationship prevents a complete answer for this key.
    Incomplete,
}
impl SemanticIndex {
    pub(super) fn check_key(&self, key: &RecordKey) -> Result<u32, QueryError> {
        if key.scope != self.scope {
            return Err(QueryError::ForeignSource);
        }
        Ok(key.step_id)
    }
    pub(super) fn filter_storey(
        &self,
        scope: StoreyScope,
    ) -> Result<impl Fn(&Membership) -> bool, QueryError> {
        if let StoreyScope::One(ref key) = scope {
            self.check_key(key)?;
            if !self.storeys.iter().any(|s| &s.identity.key == key) {
                return Err(QueryError::WrongRecord);
            }
        }
        Ok(move |m: &Membership| match (&scope, m) {
            (StoreyScope::All, _) => true,
            (StoreyScope::One(id), Membership::Storey(actual)) => id == actual,
            (StoreyScope::Unresolved, Membership::Storey(_)) => false,
            (StoreyScope::Unresolved, _) => true,
            _ => false,
        })
    }
    pub fn spaces(&self, scope: StoreyScope) -> Result<Vec<&SpaceRecord>, QueryError> {
        let include = self.filter_storey(scope)?;
        Ok(self
            .spaces
            .iter()
            .filter(|s| include(&s.membership))
            .collect())
    }
}

#[derive(Default)]
pub(super) struct Hierarchy {
    storeys: HashSet<u32>,
    // A containment edge supplies a missing aggregate parent. Conflicting explicit
    // parents remain unresolved, including conflicts between both kinds of edge.
    parents: BTreeMap<u32, Option<u32>>,
    known: BTreeMap<u32, Membership>,
}
impl Hierarchy {
    pub fn record(&mut self, kind: &str, e: &DecodedEntity) {
        let (parent, children) = match kind.to_ascii_uppercase().as_str() {
            "IFCBUILDINGSTOREY" => {
                self.storeys.insert(e.id);
                return;
            }
            "IFCRELAGGREGATES" => (4, 5),
            "IFCRELCONTAINEDINSPATIALSTRUCTURE" => (5, 4),
            _ => return,
        };
        let p = e.get_ref(parent);
        for id in e.get_refs(children).unwrap_or_default() {
            self.parents
                .entry(id)
                .and_modify(|old| {
                    if *old != p {
                        *old = None
                    }
                })
                .or_insert(p);
        }
    }
    pub(super) fn membership(&mut self, mut id: u32, scope: &Arc<Scope>) -> Membership {
        let mut path = HashSet::new();
        let result = loop {
            if self.storeys.contains(&id) {
                break Membership::Storey(RecordKey {
                    scope: scope.clone(),
                    step_id: id,
                });
            }
            if let Some(found) = self.known.get(&id) {
                break found.clone();
            }
            if !path.insert(id) {
                break Membership::Cyclic;
            }
            match self.parents.get(&id) {
                Some(Some(parent)) => id = *parent,
                Some(None) => break Membership::Conflicting,
                None => break Membership::Unassigned,
            }
        };
        for node in path {
            self.known.insert(node, result.clone());
        }
        result
    }
}

pub(super) fn placement(
    e: &DecodedEntity,
    decoder: &mut EntityDecoder,
    units: Option<&DeclaredUnits>,
) -> Placement {
    use ifc_lite_geometry::placement::resolve_object_placement;
    let matrix = match resolve_object_placement(e, decoder) {
        Ok(None) => return Placement::Missing,
        Ok(Some(m)) => m,
        Err(_) => return Placement::Invalid,
    };
    let Some(unit) = units.and_then(|u| u.get("LENGTHUNIT")) else {
        return Placement::Invalid;
    };
    if unit.si_scale <= 0. {
        return Placement::Invalid;
    }
    let world: [[f64; 4]; 4] = std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            if c == 3 && r < 3 {
                matrix[(r, c)] * unit.si_scale
            } else {
                matrix[(r, c)]
            }
        })
    });
    if world.iter().flatten().all(|n| n.is_finite()) {
        Placement::WorldMetres(world)
    } else {
        Placement::Invalid
    }
}
