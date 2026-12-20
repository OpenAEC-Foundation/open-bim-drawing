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
    pub counts: RelationshipCounts,
    pub openings: Vec<DecodedEntity>,
    pub boundaries: BTreeMap<u32, DecodedEntity>,
}
impl RawLinks {
    pub fn record(&mut self, e: &DecodedEntity, limit: usize) -> Result<(), IfcLoadError> {
        use ifc_lite_core::IfcType::*;
        let count = match e.ifc_type {
            IfcRelSpaceBoundary | IfcRelSpaceBoundary1stLevel | IfcRelSpaceBoundary2ndLevel => {
                &mut self.counts.boundaries
            }
            IfcRelVoidsElement => &mut self.counts.voids,
            IfcRelFillsElement => &mut self.counts.fills,
            _ => return Ok(()),
        };
        // One admitted STEP id per edge. Each such record supplies a
        // fixed number of scalar references. Never expand host × fill paths.
        let fail = || {
            crate::admission::error(
                "ifc.relationship_limit",
                "Relationship table limit exceeded",
            )
        };
        let n = self
            .boundaries
            .len()
            .checked_add(self.openings.len())
            .ok_or_else(fail)?;
        if n >= limit {
            return Err(fail());
        }
        *count = count.checked_add(1).ok_or_else(fail)?;
        match e.ifc_type {
            IfcRelVoidsElement | IfcRelFillsElement => {
                self.openings.try_reserve(1).map_err(|_| fail())?;
                self.openings.push(e.clone());
            }
            _ => {
                self.boundaries.insert(e.id, e.clone());
            }
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub(super) struct Relationships {
    pub incomplete: Vec<IncompleteLink>,
    pub counts: RelationshipCounts,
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
/// Number of authored relationship instances, including damaged or orphaned
/// records. Check the diagnostics and individual queries before using endpoints.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RelationshipCounts {
    pub boundaries: usize,
    pub voids: usize,
    pub fills: usize,
}
impl SemanticIndex {
    pub fn relationship_counts(&self) -> Result<RelationshipCounts, QueryError> {
        Ok(self.relations()?.counts)
    }
}
impl SemanticRequest {
    /// Request relationships with a ceiling on the number of authored links.
    /// Exceeding it rejects the entire read with `ifc.relationship_limit`.
    pub fn with_relationship_limit(mut self, limit: usize) -> Self {
        self.relationships = true;
        self.relationship_limit = Some(limit);
        self
    }
}
/// Original reference numbers for a damaged or orphaned link. They may
/// dangle. Interpret only within the revision of `relation`.
#[derive(Clone, Debug)]
pub struct IncompleteLink {
    pub relation: RecordKey,
    pub ifc_type: String,
    pub relating_id: Option<u32>,
    pub related_id: Option<u32>,
}
impl SemanticIndex {
    /// The diagnostic for each affected relation explains why it cannot be used.
    pub fn incomplete_links(&self) -> Result<&[IncompleteLink], QueryError> {
        Ok(&self.relations()?.incomplete)
    }
}
impl RawLinks {
    pub fn incomplete(
        &self,
        scope: &Arc<Scope>,
        diagnostics: &[IfcDiagnostic],
    ) -> Vec<IncompleteLink> {
        let ids = diagnostics
            .iter()
            .filter(|d| {
                matches!(
                    d.code,
                    "ifc.incomplete_boundary" | "ifc.incomplete_opening" | "ifc.orphan_filling"
                )
            })
            .filter_map(|d| d.object_step_id)
            .collect::<BTreeSet<_>>();
        if ids.is_empty() {
            return vec![];
        }
        let mut records = self
            .boundaries
            .values()
            .chain(&self.openings)
            .filter(|e| ids.contains(&e.id))
            .map(|e| IncompleteLink {
                relation: key(scope, e.id),
                ifc_type: e.ifc_type.as_str().into(),
                relating_id: e.get_ref(4),
                related_id: e.get_ref(5),
            })
            .collect::<Vec<_>>();
        records.sort_unstable_by_key(|r| r.relation.step_id);
        records
    }
}
