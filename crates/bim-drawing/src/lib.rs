//! Source-attributed projection of borrowed evaluated meshes.
pub mod input;
pub mod output;
use output::*;
mod engine;
mod validate;
/// Validate and project a frozen scene into a downward floor plan.
///
/// Empty output is a valid complete result. Unsupported crop, seam, evidence or
/// view modes and invalid input return a failure with no replacement view.
pub fn project(request: ProjectionRequest<'_>) -> ProjectionResult {
    validate::validate(&request)?;
    engine::project(&request)
}
