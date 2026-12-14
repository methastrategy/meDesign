pub mod codec;
pub mod command;
pub mod export;
pub mod layout;
pub mod model;
pub mod tokens;

pub use codec::{from_json, to_json};
pub use command::{Command, Engine, NodePatch};
pub use export::{export_html_css, export_svg, export_tailwind};
pub use layout::{compute_layout, ComputedRect};
pub use model::*;
pub use tokens::{TokenOr, TokenRegistry, TokenValue};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unsupported .meinter schema version: {0}")]
    SchemaVersion(String),
    #[error("invalid document or command: {0}")]
    Invalid(String),
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("layout failed: {0}")]
    Layout(String),
}

#[cfg(test)]
mod tests;
