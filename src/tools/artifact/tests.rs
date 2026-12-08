use super::*;
use crate::agent::{Event, Frontend, PermissionReply, PermissionRequest};
use crate::permissions::Mode;
use std::sync::{Arc, Mutex};

/// Records every event the agent emits, so the test can see the artifact.
struct Recorder(Mutex<Vec<Event>>);

#[async_trait]
impl Frontend for Recorder {
    fn emit(&self, e: Event) {
        self.0.lock().unwrap().push(e);
    }
    async fn permission(&self, _: PermissionRequest) -> PermissionReply {
        PermissionReply::Allow
    }
    async fn question(&self, _: &str, _: &[String]) -> Option<String> {
        None
    }
}

fn ctx(dir: &std::path::Path) -> (Ctx, Arc<Recorder>) {
    let rec = Arc::new(Recorder(Mutex::new(vec![])));
    let env = crate::agent::tests::make_interactive_env(
        "http://localhost:1",
        dir,
        Mode::Default,
        rec.clone(),
    );
    let ctx = Ctx {
        env,
        cancel: tokio_util::sync::CancellationToken::new(),
        depth: 0,
        call_id: None,
        cwd_override: None,
        reads: None,
    };
    (ctx, rec)
}

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("chanto-artifact-{tag}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test]
async fn the_page_reaches_the_frontend_and_the_model_gets_a_short_reply() {
    let dir = tmpdir("show");
    let (ctx, rec) = ctx(&dir);
    let html = "<!doctype html><h1>Sales</h1><canvas id=c></canvas><script>draw()</script>";
    let out = Artifact
        .run(json!({"title": "Sales chart", "html": html}), &ctx)
        .await
        .unwrap();
    assert!(!out.is_error, "{}", out.content);
    assert!(out.content.contains("Sales chart"), "{}", out.content);
    assert!(
        out.content.len() < 200,
        "the model gets a summary, not the page: {}",
        out.content
    );
    let events = rec.0.lock().unwrap();
    let Some(Event::Artifact {
        title, html: sent, ..
    }) = events.iter().find(|e| matches!(e, Event::Artifact { .. }))
    else {
        panic!("no artifact event: {events:?}");
    };
    assert_eq!(title, "Sales chart");
    assert_eq!(sent, html);
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn an_empty_or_oversized_page_is_refused() {
    let dir = tmpdir("limits");
    let (ctx, rec) = ctx(&dir);
    assert!(
        Artifact
            .run(json!({"title": "x", "html": "   \n"}), &ctx)
            .await
            .is_err()
    );
    let huge = "a".repeat(MAX_ARTIFACT_BYTES + 1);
    let err = Artifact
        .run(json!({"title": "x", "html": huge}), &ctx)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("512 KB"), "{err}");
    // A title is optional; an untitled page still has a name.
    Artifact
        .run(json!({"title": "  ", "html": "<p>ok</p>"}), &ctx)
        .await
        .unwrap();
    let events = rec.0.lock().unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Artifact { title, .. } if title == "Artifact"))
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_tool_is_advertised() {
    assert!(crate::tools::Registry::builtin().get("Artifact").is_some());
}

#[test]
fn the_tool_describes_itself() {
    let artifact = Artifact;
    assert_eq!(artifact.name(), "Artifact");
    assert!(artifact.description().contains("sandboxed frame"));
    let schema = artifact.schema();
    assert_eq!(schema["required"], json!(["title", "html"]));
    assert!(matches!(artifact.kind(), ToolKind::Interactive));
    assert_eq!(
        artifact.label(&json!({"title": "Sales chart"})),
        "Artifact(Sales chart)"
    );
    assert_eq!(artifact.label(&json!({})), "Artifact(artifact)");
}
