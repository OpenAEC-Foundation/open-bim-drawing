//! Relationship queries are explicitly requested and scoped to a single read.
use super::*;
use ifc_lite_core::{DecodedEntity, SchemaVersion};
use std::collections::{BTreeMap, BTreeSet};

impl SemanticRequest {
    /// Include explicit IFC relationships. No adjacency is inferred from shapes.
    pub fn with_relationships(mut self) -> Self {
        self.relationships = true;
        self
    }
}
#[derive(Default)]
pub(super) struct RawLinks {
    pub openings: Vec<DecodedEntity>,
    pub boundaries: BTreeMap<u32, DecodedEntity>,
}
impl RawLinks {
    pub fn record(&mut self, e: &DecodedEntity) {
        use ifc_lite_core::IfcType::*;
        match e.ifc_type {
            IfcRelSpaceBoundary | IfcRelSpaceBoundary1stLevel | IfcRelSpaceBoundary2ndLevel => {
                self.boundaries.insert(e.id, e.clone());
            }
            IfcRelVoidsElement | IfcRelFillsElement => self.openings.push(e.clone()),
            _ => {}
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Relationships {
    pub openings: Groups<OpeningRecord>,
    pub boundaries: boundaries::Boundaries,
}

#[derive(Debug)]
pub(super) struct Groups<T> {
    pub rows: BTreeMap<u32, Vec<T>>,
    pub incomplete: BTreeSet<u32>,
}
impl<T> Default for Groups<T> {
    fn default() -> Self {
        Self {
            rows: BTreeMap::new(),
            incomplete: BTreeSet::new(),
        }
    }
}
impl<T> Groups<T> {
    pub fn get(&self, key: u32) -> Result<&[T], QueryError> {
        if self.incomplete.contains(&key) {
            return Err(QueryError::Incomplete);
        }
        Ok(self.rows.get(&key).map_or(&[], Vec::as_slice))
    }
    pub fn push(&mut self, key: u32, record: T) {
        self.rows.entry(key).or_default().push(record);
    }
}
pub(super) fn key(scope: &Arc<Scope>, step_id: u32) -> RecordKey {
    RecordKey {
        scope: scope.clone(),
        step_id,
    }
}
pub(super) fn element(elements: &[ElementRecord], id: u32) -> Option<&ElementRecord> {
    let i = elements
        .binary_search_by_key(&id, |e| e.identity.key.step_id)
        .ok()?;
    Some(&elements[i])
}
impl SemanticIndex {
    pub(super) fn relations(&self) -> Result<&Relationships, QueryError> {
        self.relationships.as_ref().ok_or(QueryError::NotRequested)
    }
    pub(super) fn element_id(&self, k: &RecordKey) -> Result<u32, QueryError> {
        let id = self.check_key(k)?;
        self.relations()?;
        element(&self.elements, id).ok_or(QueryError::WrongRecord)?;
        Ok(id)
    }
}
pub(super) fn shape_ok(schema: SchemaVersion, e: &DecodedEntity) -> bool {
    schema
        .attribute_names(e.ifc_type.as_str())
        .is_some_and(|names| names.len() == e.attributes.len())
}
