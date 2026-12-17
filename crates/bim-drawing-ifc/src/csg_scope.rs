use ifc_lite_processing::{
    process, ProcessingRequest, ProcessingResult, ProcessingSink, ProcessingStats,
    ProductGeometryAudit,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

// This replay is for a small, attributed set. A wider or ambiguous set keeps
// the original conservative classification.
const MAX_REPLAY_PRODUCTS: usize = 16;

/// Keep the producer's request-local product receipts alongside the full pass.
pub(super) struct ScopeAudit(Option<ProductGeometryAudit>);

impl ScopeAudit {
    pub(super) fn new(enabled: bool) -> Self {
        Self(enabled.then(ProductGeometryAudit::default))
    }

    pub(super) fn complete_product(&self, id: u32) -> bool {
        self.0
            .as_ref()
            .is_some_and(|audit| audit.require_complete(id).is_ok())
    }

    fn incomplete_emitted_products(&self, result: &ProcessingResult) -> Option<BTreeSet<u32>> {
        let audit = self.0.as_ref()?;
        let ids = result
            .meshes
            .iter()
            .map(|mesh| mesh.express_id)
            .collect::<BTreeSet<_>>();
        let mut incomplete = BTreeSet::new();
        for id in ids {
            if let Err(message) = audit.require_complete(id) {
                // IFClite 30 exposes refusal details as text. Unknown or absent
                // receipts cannot certify coverage of the scoped replay.
                let expected_prefix = format!("incomplete product #{id}: ");
                let reason = message.strip_prefix(&expected_prefix)?;
                if !matches!(
                    reason,
                    "CSG diagnostic/fallback"
                        | "degenerate triangles dropped"
                        | "CSG diagnostic/fallback; degenerate triangles dropped"
                ) {
                    return None;
                }
                incomplete.insert(id);
            }
        }
        Some(incomplete)
    }
}

impl ProcessingSink for ScopeAudit {
    fn product_geometry_audit(&self) -> Option<ProductGeometryAudit> {
        self.0.clone()
    }
}

pub(super) fn verified_affected_products(
    source: &[u8],
    request: &ProcessingRequest,
    full: &ProcessingResult,
    full_audit: &ScopeAudit,
    known_csg_hosts: &BTreeSet<u32>,
) -> Option<BTreeSet<u32>> {
    if !auditable_loss(&full.stats) || !complete_host_list(&full.stats, known_csg_hosts) {
        return None;
    }
    let scope = full_audit.incomplete_emitted_products(full)?;
    if scope.is_empty()
        || scope.len() > MAX_REPLAY_PRODUCTS
        || !known_csg_hosts.is_subset(&scope)
        || (full.stats.degenerate_triangles_dropped == 0 && scope != *known_csg_hosts)
    {
        return None;
    }

    // The pinned backstop removes indices while retaining positions. If the
    // loader would skip an empty mesh, its usual bounds cannot cover that part.
    if full.meshes.iter().any(|mesh| {
        scope.contains(&mesh.express_id) && (mesh.indices.is_empty() || mesh.positions.is_empty())
    }) {
        return None;
    }

    // The full file is resolved in both passes. The supported IFClite filter
    // excludes other product jobs while retaining placements and cutters.
    let request = request
        .clone()
        .ids(Some(Arc::new(scope.iter().copied().collect())));
    let mut replay_audit = ScopeAudit::new(true);
    let replay = process(source, &request, &mut replay_audit);
    (same_diagnostics(&full.stats, &replay.stats)
        && same_meshes(full, &replay, &scope)
        && replay_audit.incomplete_emitted_products(&replay).as_ref() == Some(&scope))
    .then_some(scope)
}

fn auditable_loss(stats: &ProcessingStats) -> bool {
    (stats.total_csg_failures != 0 || stats.degenerate_triangles_dropped != 0)
        && !stats.from_cache
        && stats.refused_input_elements == 0
        && stats.refused_prepass_records == 0
        && stats.geometry_diagnostics.as_ref().map_or_else(
            || {
                // This summary has no backstop counter. A pass with only backstop
                // drops can legitimately have no detailed CSG/opening diagnostics.
                stats.total_csg_failures == 0 && stats.products_with_failures == 0
            },
            |details| {
                details.schema_version == 6
                    && details.total_csg_failures == stats.total_csg_failures
                    && details.products_with_failures == stats.products_with_failures
                    && details.total_unsupported_items == 0
                    && details.total_budget_refusals == 0
                    && details.oversized_ref_drops == 0
            },
        )
}

fn complete_host_list(stats: &ProcessingStats, known_hosts: &BTreeSet<u32>) -> bool {
    stats.products_with_failures == known_hosts.len() as u64
        && host_counts(stats).is_some_and(|hosts| {
            hosts.keys().eq(known_hosts.iter())
                && hosts
                    .values()
                    .try_fold(0_u64, |sum, n| sum.checked_add(*n))
                    .is_some_and(|sum| sum <= stats.total_csg_failures)
        })
}

fn host_counts(stats: &ProcessingStats) -> Option<BTreeMap<u32, u64>> {
    let mut hosts = BTreeMap::new();
    for host in stats
        .geometry_diagnostics
        .iter()
        .flat_map(|d| &d.worst_hosts)
        .filter(|h| h.csg_failures != 0)
    {
        if host.product_id == 0 || hosts.insert(host.product_id, host.csg_failures).is_some() {
            return None;
        }
    }
    Some(hosts)
}

fn same_diagnostics(full: &ProcessingStats, replay: &ProcessingStats) -> bool {
    if !auditable_loss(replay)
        || full.degenerate_triangles_dropped != replay.degenerate_triangles_dropped
        || full.total_csg_failures != replay.total_csg_failures
        || full.products_with_failures != replay.products_with_failures
        || host_counts(full) != host_counts(replay)
    {
        return false;
    }
    let reasons = |stats: &ProcessingStats| {
        stats
            .geometry_diagnostics
            .iter()
            .flat_map(|d| &d.failures_by_reason)
            .map(|r| (r.reason.clone(), r.count))
            .collect::<BTreeMap<_, _>>()
    };
    reasons(full) == reasons(replay)
}

fn same_meshes(full: &ProcessingResult, replay: &ProcessingResult, scope: &BTreeSet<u32>) -> bool {
    if full.frame != replay.frame
        || full.metadata.length_unit_scale != replay.metadata.length_unit_scale
        || replay
            .meshes
            .iter()
            .map(|m| m.express_id)
            .collect::<BTreeSet<_>>()
            != *scope
    {
        return false;
    }
    let expected = full
        .meshes
        .iter()
        .filter(|mesh| scope.contains(&mesh.express_id));
    if expected.clone().count() != replay.meshes.len() {
        return false;
    }
    expected.zip(&replay.meshes).all(|(a, b)| {
        a.express_id == b.express_id
            && a.geometry_class == b.geometry_class
            && a.origin == b.origin
            && a.positions == b.positions
            && a.indices == b.indices
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ifc_lite_geometry::{GeometryDiagnostics, ReasonCount, WorstHost};

    fn diagnostic() -> ProcessingStats {
        ProcessingStats {
            total_csg_failures: 2,
            products_with_failures: 1,
            geometry_diagnostics: Some(GeometryDiagnostics {
                total_csg_failures: 2,
                products_with_failures: 1,
                worst_hosts: vec![WorstHost {
                    product_id: 53,
                    ifc_type: "IFCWALL".into(),
                    openings: 1,
                    csg_failures: 1,
                    first_failure_label: Some("KernelError".into()),
                    bbox: None,
                    triangle_count: None,
                }],
                failures_by_reason: vec![ReasonCount {
                    reason: "KernelError".into(),
                    count: 2,
                }],
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn replay_must_reproduce_unattributed_failure_without_new_loss() {
        let full = diagnostic();
        let mut replay = diagnostic();
        assert!(same_diagnostics(&full, &replay));
        replay
            .geometry_diagnostics
            .as_mut()
            .unwrap()
            .failures_by_reason[0]
            .reason = "NoBoundsOverlap".into();
        assert!(!same_diagnostics(&full, &replay));

        replay = diagnostic();
        replay.geometry_diagnostics.as_mut().unwrap().worst_hosts[0].product_id = 54;
        assert!(!same_diagnostics(&full, &replay));

        replay = diagnostic();
        replay.degenerate_triangles_dropped = 1;
        assert!(!same_diagnostics(&full, &replay));
    }

    #[test]
    fn replay_must_account_for_every_removed_triangle_as_well_as_each_csg_failure() {
        let mut full = diagnostic();
        full.degenerate_triangles_dropped = 5;
        let mut replay = full.clone();
        assert!(same_diagnostics(&full, &replay));
        replay.degenerate_triangles_dropped = 4;
        assert!(!same_diagnostics(&full, &replay));
        replay.degenerate_triangles_dropped = 6;
        assert!(!same_diagnostics(&full, &replay));
        replay.degenerate_triangles_dropped = 5;
        replay
            .geometry_diagnostics
            .as_mut()
            .unwrap()
            .total_unsupported_items = 1;
        assert!(!same_diagnostics(&full, &replay));
    }

    #[test]
    fn replay_can_account_for_dropped_triangles_without_csg() {
        let full = ProcessingStats {
            degenerate_triangles_dropped: 2,
            ..Default::default()
        };
        assert!(same_diagnostics(&full, &full));
        assert!(complete_host_list(&full, &BTreeSet::new()));
    }
}
