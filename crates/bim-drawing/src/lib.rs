//! Source-attributed projection of borrowed evaluated meshes.
pub mod input;
pub mod output;
use output::*;
mod engine;
mod validate;
pub fn project(request: ProjectionRequest<'_>) -> ProjectionResult {
    validate::validate(&request)?;
    engine::project(&request)
}
