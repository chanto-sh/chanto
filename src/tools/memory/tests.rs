use super::*;

#[tokio::test]
async fn a_saved_memory_summary_carries_no_styling_of_its_own() {
    let dir = std::env::temp_dir().join(format!("chanto-memory-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let env = crate::agent::tests::make_env(
        "http://localhost:1",
        &dir,
        crate::permissions::Mode::Default,
        32768,
    );
    let ctx = Ctx {
        env,
        cancel: tokio_util::sync::CancellationToken::new(),
        depth: 0,
        call_id: None,
        cwd_override: None,
        reads: None,
    };
    let name = format!("a-{}", uuid::Uuid::new_v4().simple());
    let out = Memory
        .run(
            json!({
                "action": "save",
                "scope": "user",
                "name": name,
                "description": "the filter mangled the tokenizer",
                "type": "project",
                "body": "A redaction filter rewrites tool-call text.",
            }),
            &ctx,
        )
        .await
        .unwrap();
    let display = out.display.unwrap_or_default();
    // Each frontend dims a tool's summary itself, so an escape sequence here
    // would dim it a second time in the TUI (a saved memory reading at about
    // #464646 on #262626).
    assert!(!display.contains('\u{1b}'), "{display:?}");
    assert!(display.contains(&name), "{display}");
    assert!(display.contains("mangled the tokenizer"), "{display}");
    let _ = std::fs::remove_dir_all(dir);
}
