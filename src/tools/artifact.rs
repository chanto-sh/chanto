//! Artifact: a self-contained HTML page the model shows to the user.

use super::{Ctx, Tool, ToolKind, ToolOutput, arg_str};
use crate::agent::Event;
use anyhow::Result;
use async_trait::async_trait;
use serde_json::{Value, json};

/// Larger than any useful chart, diagram or small app, and small enough that a
/// run's event log stays readable.
pub(super) const MAX_ARTIFACT_BYTES: usize = 512 << 10;

pub struct Artifact;

#[async_trait]
impl Tool for Artifact {
    fn name(&self) -> String {
        "Artifact".into()
    }
    fn description(&self) -> String {
        "Show the user a self-contained HTML page as an artifact: a chart, a diagram, a report or a small \
interactive app. The page renders in a sandboxed frame with no network access, so keep its CSS, scripts and data \
inline. Use this rather than describing something visual in text."
            .into()
    }
    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "title": {"type": "string", "description": "Short name for the artifact, shown above it"},
                "html": {"type": "string", "description": "A complete HTML document, with inline CSS, scripts and data"}
            },
            "required": ["title", "html"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Interactive
    }
    fn label(&self, args: &Value) -> String {
        let title = args["title"].as_str().unwrap_or("artifact");
        format!("Artifact({})", crate::util::one_line(title, 60))
    }
    async fn run(&self, args: Value, ctx: &Ctx) -> Result<ToolOutput> {
        let title = arg_str(&args, "title")?.trim();
        let html = arg_str(&args, "html")?.trim();
        if html.is_empty() {
            anyhow::bail!("html is required");
        }
        if html.len() > MAX_ARTIFACT_BYTES {
            anyhow::bail!(
                "the artifact is {} KB, over the {} KB limit; trim the data or split it",
                html.len() / 1024,
                MAX_ARTIFACT_BYTES / 1024
            );
        }
        let title = crate::util::one_line(if title.is_empty() { "Artifact" } else { title }, 120);
        let id = uuid::Uuid::new_v4().simple().to_string();
        ctx.env.emit(Event::Artifact {
            id,
            title: title.clone(),
            html: html.to_string(),
        });
        Ok(ToolOutput::ok(format!(
            "Artifact \"{title}\" is now shown to the user ({} KB of HTML). Continue with your answer.",
            html.len().div_ceil(1024)
        )))
    }
}

#[cfg(test)]
mod tests;
