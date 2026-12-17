//! Comparison of already materialized visible strokes. No handles, persistence,
//! dimension semantics or physical source-feature identity are inferred here.
mod features;
mod match_lines;
mod points;
pub use points::*;
mod types;
mod validate;
pub use features::*;
pub use types::*;

/// Check a saved packet's structural integrity. Success preserves its recorded
/// qualification; it does not make partial/uncertain geometry comparable.
pub fn validate_snapshot(view: &ComparisonView) -> Result<(), ComparisonFailure> {
    validate::view(view, ComparisonSide::Current)
}

/// Validate saved/current views and the explicit comparison context. Differences
/// in source content revision or invocation ID alone are not incompatibility.
pub fn validate_comparison(
    previous: &ComparisonView,
    current: &ComparisonView,
    policy: &ComparisonPolicy,
) -> Result<(), ComparisonFailure> {
    validate::pair(previous, current, policy)
}

/// Find mutually unique unchanged whole visible strokes. A returned relation
/// does not resolve a CAD dimension or establish physical source-edge identity.
/// Unsupported contexts and resource exhaustion return no partial report.
pub fn compare_views(
    previous: &ComparisonView,
    current: &ComparisonView,
    policy: &ComparisonPolicy,
) -> Result<CorrespondenceReport, ComparisonFailure> {
    validate_comparison(previous, current, policy)?;
    match_lines::compare(previous, current, policy)
}
