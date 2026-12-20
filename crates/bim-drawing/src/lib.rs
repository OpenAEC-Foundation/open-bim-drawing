//! Source-attributed projection of borrowed evaluated meshes.
#[cfg(test)]
extern crate self as bim_drawing;
/// Bounded comparison of saved visible strokes, independent of CAD state.
pub mod compare;
pub mod input;
pub mod output;
#[cfg(not(target_arch = "wasm32"))]
pub mod preview;
#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod test_support;
use output::*;
mod engine;
mod validate;
/// Validate a request without running geometric projection stages.
pub fn validate_request(request: &ProjectionRequest<'_>) -> Result<(), ProjectionFailure> {
    validate::validate(request)
}
/// Validate explicit version-bound capabilities without running projection.
pub fn validate_request_with_profile(
    request: &ProjectionRequest<'_>,
    profile: input::ProjectionProfile,
) -> Result<(), ProjectionFailure> {
    validate::validate_profile(request, profile)
}
/// Validate and project a frozen scene into a downward floor plan.
///
/// Empty output is a valid complete result. Unsupported crop, seam, evidence or
/// view modes and invalid input return a failure with no replacement view.
pub fn project(request: ProjectionRequest<'_>) -> ProjectionResult {
    project_with_profile(request, input::ProjectionProfile::SharedV2)
}

/// Project using the selected generation route. Current reports its actual
/// semantics/output stamp; it is not a frozen old algorithm. The legacy profile
/// accepts only the original OCS evaluated-f32 contract; it never approximates
/// unsupported settings or upgrades a persisted reference implicitly.
pub fn project_with_profile(
    request: ProjectionRequest<'_>,
    profile: input::ProjectionProfile,
) -> ProjectionResult {
    validate::validate_profile(&request, profile)?;
    match profile {
        input::ProjectionProfile::SharedV2 => engine::project(&request),
        input::ProjectionProfile::OcsLegacyV1 => engine::legacy_ocs::project(&request),
        input::ProjectionProfile::Current => engine::project_current(&request),
    }
}
