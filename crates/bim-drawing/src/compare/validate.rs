use super::*;
use crate::{input::Rect2, output::*};
use std::collections::HashSet;

pub(super) fn fail(
    code: ComparisonErrorCode,
    side: Option<ComparisonSide>,
    message: &str,
) -> ComparisonFailure {
    ComparisonFailure {
        code,
        side,
        message: message.into(),
    }
}
fn id(p: &PersistentId) -> bool {
    !p.scheme.trim().is_empty() && !p.value.trim().is_empty()
}
fn identity(p: &Identity) -> bool {
    match p {
        Identity::Persistent(p) => id(p),
        Identity::SnapshotLocal(s) => !s.trim().is_empty(),
    }
}
fn stamp(p: &PolicyStamp) -> bool {
    id(&p.identity) && !p.revision.is_empty() && !p.configuration.is_empty()
}
fn revision(p: &RevisionedId) -> bool {
    id(&p.identity) && !p.revision.is_empty()
}
fn same_revision(a: &RevisionedId, b: &RevisionedId) -> bool {
    a.identity == b.identity && a.revision == b.revision
}
fn rect(a: &Option<Rect2>, b: &Option<Rect2>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.min_metres == b.min_metres && a.max_metres == b.max_metres,
        _ => false,
    }
}

pub(super) fn view(v: &ComparisonView, side: ComparisonSide) -> Result<(), ComparisonFailure> {
    let err = |code, message| fail(code, Some(side), message);
    let c = &v.context;
    if !matches!(
        (
            v.snapshot_contract_version,
            c.generation.output_contract_version
        ),
        (1, 1) | (2, 2)
    ) {
        return Err(err(
            ComparisonErrorCode::UnsupportedSnapshot,
            "Unsupported snapshot/output contract",
        ));
    }
    if !id(&v.result_id)
        || !id(&c.coordinate_system)
        || ![&c.preparation, &c.selection, &c.materialization, &c.recipe]
            .into_iter()
            .all(stamp)
        || !revision(&c.generation.implementation)
        || !revision(&c.generation.semantics)
        || c.scene_revision.is_empty()
        || c.preparation_revision.is_empty()
        || c.projection_configuration.is_empty()
    {
        return Err(err(
            ComparisonErrorCode::InvalidIdentity,
            "Empty identity, revision or effective configuration",
        ));
    }
    if !c.view.frame.origin_metres.iter().all(|n| n.is_finite())
        || !c.view.depth_metres.is_finite()
        || c.view.depth_metres <= 0.
    {
        return Err(err(
            ComparisonErrorCode::InvalidGeometry,
            "Non-finite or invalid view extent",
        ));
    }
    if c.view.frame.origin_metres[..2] != [0., 0.]
        || c.view.frame.right != [1., 0., 0.]
        || c.view.frame.up != [0., 1., 0.]
        || c.view.frame.forward != [0., 0., -1.]
        || c.view.crop.is_some()
    {
        return Err(err(
            ComparisonErrorCode::InvalidContext,
            "Only canonical downward world-plane snapshots without crop are qualified",
        ));
    }
    if v.lines.len() > 1_000_000 || v.objects.len() > 1_000_000 || v.sources.len() > 1_000_000 {
        return Err(err(
            ComparisonErrorCode::ResourceLimit,
            "Snapshot exceeds the one-million-entry limit",
        ));
    }
    let mut sources = HashSet::new();
    for source in &v.sources {
        if !id(&source.identity) || source.revision.is_empty() {
            return Err(err(ComparisonErrorCode::InvalidIdentity, "Invalid source"));
        }
        if !sources.insert(&source.identity) {
            return Err(err(
                ComparisonErrorCode::DuplicateIdentity,
                "Duplicate source scope",
            ));
        }
    }
    let mut objects = HashSet::new();
    for object in &v.objects {
        if !id(&object.key.source) || !identity(&object.key.identity) {
            return Err(err(
                ComparisonErrorCode::InvalidIdentity,
                "Invalid object identity",
            ));
        }
        if !sources.contains(&object.key.source) {
            return Err(err(
                ComparisonErrorCode::InvalidBinding,
                "Object source absent from snapshot",
            ));
        }
        if !objects.insert(&object.key) {
            return Err(err(
                ComparisonErrorCode::DuplicateIdentity,
                "Duplicate object occurrence identity",
            ));
        }
    }
    let mut contributor_count = 0usize;
    for line in &v.lines {
        if v.snapshot_contract_version == 1
            && line
                .contributors
                .iter()
                .any(|c| c.kind == DerivationKind::SilhouetteEdge)
        {
            return Err(err(
                ComparisonErrorCode::UnsupportedSnapshot,
                "Silhouette attribution requires snapshot/output contract 2",
            ));
        }
        let [a, b] = line.ends_metres;
        if !a.into_iter().chain(b).all(f64::is_finite)
            || !(b[0] - a[0]).hypot(b[1] - a[1]).is_finite()
        {
            return Err(err(
                ComparisonErrorCode::InvalidGeometry,
                "Non-finite stroke geometry",
            ));
        }
        contributor_count = contributor_count
            .checked_add(line.contributors.len())
            .ok_or_else(|| {
                err(
                    ComparisonErrorCode::ResourceLimit,
                    "Contributor count overflow",
                )
            })?;
        if contributor_count > 4_000_000 {
            return Err(err(
                ComparisonErrorCode::ResourceLimit,
                "Snapshot exceeds contributor limit",
            ));
        }
        if line.contributors.is_empty() {
            return Err(err(
                ComparisonErrorCode::InvalidBinding,
                "Stroke has no contributors",
            ));
        }
        let mut unique = HashSet::new();
        for contributor in &line.contributors {
            if !objects.contains(&contributor.object) {
                return Err(err(
                    ComparisonErrorCode::InvalidBinding,
                    "Contributor object absent from snapshot",
                ));
            }
            if contributor.part.as_ref().is_some_and(|p| !identity(p)) {
                return Err(err(
                    ComparisonErrorCode::InvalidIdentity,
                    "Invalid part identity",
                ));
            }
            if let Some(material) = &contributor.material {
                if !id(&material.source) || !identity(&material.identity) {
                    return Err(err(
                        ComparisonErrorCode::InvalidIdentity,
                        "Invalid material identity",
                    ));
                }
                if !sources.contains(&material.source) {
                    return Err(err(
                        ComparisonErrorCode::InvalidBinding,
                        "Material source absent from snapshot",
                    ));
                }
            }
            if !unique.insert(contributor) {
                return Err(err(
                    ComparisonErrorCode::InvalidBinding,
                    "Duplicate contributor record",
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn pair(
    previous: &ComparisonView,
    current: &ComparisonView,
    policy: &ComparisonPolicy,
) -> Result<(), ComparisonFailure> {
    pair_context(previous, current, policy, true)
}

pub(super) fn pair_context(
    previous: &ComparisonView,
    current: &ComparisonView,
    policy: &ComparisonPolicy,
    require_qualified: bool,
) -> Result<(), ComparisonFailure> {
    if !revision(&policy.identity)
        || policy.identity.identity.scheme != "bim-drawing.comparison"
        || policy.identity.identity.value != "unchanged-visible-line"
        || policy.identity.revision != "1"
        || !policy.endpoint_tolerance_metres.is_finite()
        || policy.endpoint_tolerance_metres <= 0.
        || policy.endpoint_tolerance_metres != 0.000001
        || !((2. * policy.endpoint_tolerance_metres).is_finite())
        || policy.max_candidate_pairs == 0
        || policy.allowed_generation_pairs.is_empty()
        || policy
            .allowed_generation_pairs
            .iter()
            .any(|p| !revision(&p.previous) || !revision(&p.current))
    {
        return Err(fail(
            ComparisonErrorCode::InvalidPolicy,
            None,
            "Invalid or unsupported comparison policy",
        ));
    }
    view(previous, ComparisonSide::Previous)?;
    view(current, ComparisonSide::Current)?;
    for (side, v) in [
        (ComparisonSide::Previous, previous),
        (ComparisonSide::Current, current),
    ] {
        if require_qualified && v.completion != Completion::Complete {
            return Err(fail(
                ComparisonErrorCode::IncompleteView,
                Some(side),
                "Partial views cannot replace the accepted baseline",
            ));
        }
        if require_qualified && v.preparation != PreparationQualification::Qualified {
            return Err(fail(
                ComparisonErrorCode::UnqualifiedPreparation,
                Some(side),
                "Unlocalized preparation failure",
            ));
        }
    }
    let a = &previous.context;
    let b = &current.context;
    if !policy.allowed_generation_pairs.iter().any(|p| {
        same_revision(&a.generation.semantics, &p.previous)
            && same_revision(&b.generation.semantics, &p.current)
    }) {
        return Err(fail(
            ComparisonErrorCode::UnsupportedSemantics,
            Some(ComparisonSide::Current),
            "Generation pair has no qualified rule",
        ));
    }
    if a.coordinate_system != b.coordinate_system
        || a.view.frame.origin_metres != b.view.frame.origin_metres
        || a.view.depth_metres != b.view.depth_metres
        || !rect(&a.view.crop, &b.view.crop)
        || a.preparation != b.preparation
        || a.selection != b.selection
        || a.materialization != b.materialization
        || a.projection_configuration != b.projection_configuration
    {
        return Err(fail(
            ComparisonErrorCode::IncompatibleContext,
            Some(ComparisonSide::Current),
            "Coordinate/view/preparation/selection/materialization context changed",
        ));
    }
    // Both results must describe the same source namespace set, independently of
    // source order or content digest. An adapter may explicitly scope/remap inputs.
    let sources = |v: &ComparisonView| {
        v.sources
            .iter()
            .map(|s| s.identity.clone())
            .collect::<HashSet<_>>()
    };
    if sources(previous) != sources(current) {
        return Err(fail(
            ComparisonErrorCode::IncompatibleContext,
            Some(ComparisonSide::Current),
            "Source namespace set changed",
        ));
    }
    Ok(())
}
