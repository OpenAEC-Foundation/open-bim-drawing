//! Source-attributed projection of borrowed evaluated meshes.
/// Bounded comparison of saved visible strokes, independent of CAD state.
pub mod compare;
pub mod input;
pub mod output;
use output::*;
mod engine;
mod validate;
/// Validate a request without running geometric projection stages.
pub fn validate_request(request: &ProjectionRequest<'_>) -> Result<(), ProjectionFailure> {
    validate::validate(request)
}
/// Validate and project a frozen scene into a downward floor plan.
///
/// Empty output is a valid complete result. Unsupported crop, seam, evidence or
/// view modes and invalid input return a failure with no replacement view.
pub fn project(request: ProjectionRequest<'_>) -> ProjectionResult {
    project_with_profile(request, input::ProjectionProfile::SharedV2)
}

/// Project with explicit, version-bound geometry semantics. The legacy profile
/// accepts only the original OCS evaluated-f32 contract; it never approximates
/// unsupported settings or upgrades a persisted reference implicitly.
pub fn project_with_profile(
    request: ProjectionRequest<'_>,
    profile: input::ProjectionProfile,
) -> ProjectionResult {
    validate::validate(&request)?;
    match profile {
        input::ProjectionProfile::SharedV2 => engine::project(&request),
        input::ProjectionProfile::OcsLegacyV1 => engine::legacy_ocs::project(&request),
    }
}
