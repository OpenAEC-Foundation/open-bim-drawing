//! Comparison of already materialized visible strokes. No handles, persistence,
//! dimension semantics or physical source-feature identity are inferred here.
mod types;
mod validate;
pub use types::*;

/// Validate saved/current views and the explicit comparison context. Differences
/// in source content revision or invocation ID alone are not incompatibility.
pub fn validate_comparison(
    previous: &ComparisonView,
    current: &ComparisonView,
    policy: &ComparisonPolicy,
) -> Result<(), ComparisonFailure> {
    validate::pair(previous, current, policy)
}
