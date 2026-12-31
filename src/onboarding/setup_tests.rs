//! Saving the chosen default, and the model list every frontend shares, with a
//! throwaway home and local mock servers.

use super::*;
use crate::agent::tests::{make_env_with, remove_dir_eventually, tmpdir};
use crate::permissions::Mode;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// `CHANTO_HOME` (and the other agents' homes) in a temp dir for the test.
struct Home {
    dir: std::path::PathBuf,
    saved: Vec<(&'static str, Option<std::ffi::OsString>)>,
    _lock: std::sync::MutexGuard<'static, ()>,
}

impl Home {
    fn new(name: &str) -> Home {
        let lock = crate::compat::TEST_HOME_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = tmpdir(name);
        let mut saved = Vec::new();
        for (k, v) in [
            ("CHANTO_HOME", dir.clone()),
            ("CHANTO_COMPAT_HOME", dir.clone()),
            ("CODEX_HOME", dir.join(".codex")),
        ] {
            saved.push((k, std::env::var_os(k)));
            // SAFETY: test-only, under TEST_HOME_LOCK.
            unsafe { std::env::set_var(k, v) };
        }
        Home {
            dir,
            saved,
            _lock: lock,
        }
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        for (k, v) in &self.saved {
            // SAFETY: test-only, under TEST_HOME_LOCK.
            unsafe {
                match v {
                    Some(v) => std::env::set_var(k, v),
                    None => std::env::remove_var(k),
                }
            }
        }
        remove_dir_eventually(&self.dir);
    }
}

/// Answers every request with an OpenAI-style model list.
async fn models_server(models: &[&str]) -> String {
    let body = serde_json::json!({
        "data": models.iter().map(|m| serde_json::json!({"id": m})).collect::<Vec<_>>()
    })
    .to_string();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let body = body.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let _ = sock.read(&mut buf).await;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            });
        }
    });
    format!("http://{addr}/v1")
}

/// Built-in providers are listed when they have credentials, which would
/// mean real network calls: these tests only run without any. (Cloud
/// platforms are never listed, so their ambient credentials don't count.)
fn no_ambient_credentials() -> bool {
    let none = crate::providers::CATALOG
        .iter()
        .filter(|h| !h.kind.is_cloud())
        .all(|h| detect::credential_source(h.id).is_none());
    if !none {
        eprintln!("skipped: provider credentials in the environment");
    }
    none
}

#[test]
fn bad_defaults_are_refused_before_anything_is_written() {
    let dir = tmpdir("setup-save");
    let path = dir.join("nested/config.toml");
    let err = |r: Result<()>| format!("{:#}", r.unwrap_err());
    assert!(err(save_to(&path, "  ", None, None)).starts_with("Model cannot be empty"));
    assert!(err(save_to(&path, "m", Some("pigeon"), None)).starts_with("Unknown provider"));
    assert!(err(save_to(&path, "m", None, Some("not a url"))).starts_with("Invalid base URL"));
    assert_eq!(
        err(save_to(&path, "m", None, Some("ftp://host/v1"))),
        "Base URL must use http or https"
    );
    assert!(!path.exists());
    // The parent directory is created on first save.
    save_to(&path, "m", Some("openai"), Some("http://localhost:1/v1")).unwrap();
    let t: toml::Table = toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(t["base_url"].as_str(), Some("http://localhost:1/v1"));
    // A config that doesn't parse is left for the user to fix.
    std::fs::write(&path, "model = = broken").unwrap();
    assert!(err(save_to(&path, "m", None, None)).starts_with("Cannot edit invalid chanto config"));
    remove_dir_eventually(&dir);
}

#[test]
fn candidates_are_saved_with_their_server() {
    let home = Home::new("setup-candidate");
    let read = || -> toml::Table {
        toml::from_str(&std::fs::read_to_string(home.dir.join("config.toml")).unwrap()).unwrap()
    };
    let c = |provider: &str, source: &str, model: Option<&str>| detect::Candidate {
        source: source.into(),
        provider: provider.into(),
        model: model.map(String::from),
        note: "found".into(),
        recommended: false,
    };
    save_candidate(&c("ollama", "http://localhost:11434", Some("qwen3"))).unwrap();
    let t = read();
    assert_eq!(t["model"].as_str(), Some("qwen3"));
    assert_eq!(t["provider"].as_str(), Some("ollama"));
    assert_eq!(t["base_url"].as_str(), Some("http://localhost:11434"));
    save_candidate(&c("lmstudio", "http://localhost:1234", Some("local"))).unwrap();
    let t = read();
    assert_eq!(t["provider"].as_str(), Some("openai"));
    assert_eq!(t["base_url"].as_str(), Some("http://localhost:1234/v1"));
    // A hosted provider's model carries its prefix; no server is pinned.
    save_candidate(&c("groq", "env", Some("groq/llama"))).unwrap();
    let t = read();
    assert_eq!(t["model"].as_str(), Some("groq/llama"));
    assert!(!t.contains_key("base_url"));
    assert_eq!(
        format!("{:#}", save_candidate(&c("groq", "env", None)).unwrap_err()),
        "candidate has no model"
    );
}

#[test]
fn a_picker_needs_choices_and_cancelling_says_how_to_continue() {
    assert_eq!(
        choose("Pick", &[], true).unwrap_err().to_string(),
        "No choices available"
    );
    assert!(Cancelled.to_string().starts_with("Setup cancelled."));
}

#[tokio::test]
async fn models_are_listed_per_provider_and_failures_named() {
    let _home = Home::new("setup-models");
    if !no_ambient_credentials() {
        return;
    }
    let default = models_server(&["local-a", "local-b"]).await;
    let corp = models_server(&["big"]).await;
    let empty = models_server(&[]).await;
    let mut cfg = Config::default();
    cfg.provider = crate::llm::ProviderKind::Openai;
    cfg.base_url = Some(default.clone());
    for (name, url) in [
        ("corp", corp.as_str()),
        ("empty", empty.as_str()),
        ("down", "http://127.0.0.1:1/v1"),
    ] {
        cfg.providers.insert(
            name.into(),
            crate::config::ProviderConfig {
                kind: crate::llm::ProviderKind::Openai,
                base_url: url.into(),
                ..Default::default()
            },
        );
    }
    let provider = crate::llm::Provider::new(cfg.provider, &default, None, 32768);
    let (models, failures) = available_models(&cfg, provider).await;
    for m in ["local-a", "local-b", "corp/big"] {
        assert!(models.iter().any(|x| x == m), "{m} missing from {models:?}");
    }
    assert!(
        failures.iter().any(|f| f == "empty returned no models"),
        "{failures:?}"
    );
    assert!(
        failures.iter().any(|f| f == "down: not running"),
        "{failures:?}"
    );
}

#[tokio::test]
async fn refreshed_models_are_cached_for_the_next_session() {
    let _home = Home::new("setup-cache");
    if !no_ambient_credentials() {
        return;
    }
    let base = models_server(&["cached-model"]).await;
    let dir = tmpdir("setup-cache-proj");
    let env = make_env_with(&base, &dir, Mode::Default, 32768, |c| {
        c.base_url = Some(base.clone());
    });
    assert!(cached_models(&env).is_none());
    let models = refresh_models(&env, false).await;
    assert!(models.iter().any(|m| m == "cached-model"), "{models:?}");
    let (cached, age) = cached_models(&env).expect("the list is cached");
    assert_eq!(cached, models);
    assert!(age < std::time::Duration::from_secs(60));
    // Another provider set has its own entry.
    let other = make_env_with("http://127.0.0.1:1/v1", &dir, Mode::Default, 32768, |_| {});
    assert!(cached_models(&other).is_none());
    remove_dir_eventually(&dir);
}

#[tokio::test]
async fn suggestions_include_the_existing_default() {
    let home = Home::new("setup-suggest");
    if !no_ambient_credentials() {
        return;
    }
    std::fs::write(
        home.dir.join("config.toml"),
        "model = \"my-default\"\nprovider = \"openai\"\n",
    )
    .unwrap();
    let s = suggestions(None).await;
    assert!(s.iter().any(|m| m == "my-default"), "{s:?}");
    let mut sorted = s.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(s, sorted, "sorted and without duplicates");
}

/// A candidate as the picker builds one before a model is chosen.
fn account_candidate(provider: &str) -> detect::Candidate {
    detect::Candidate {
        source: "env".into(),
        provider: provider.into(),
        model: None,
        note: "Credential available".into(),
        recommended: false,
    }
}

#[tokio::test]
async fn an_account_model_is_listed_and_its_failures_explained() {
    let _home = Home::new("setup-account");
    let hint =
        "Run `chanto models acme` to see its models, then `chanto setup --model acme/<model>`.";
    let provider =
        |base: &str| crate::llm::Provider::new(crate::llm::ProviderKind::Openai, base, None, 32768);

    let listed = models_server(&["model-a", "model-b"]).await;
    let models = account_models(provider(&listed), "acme", "Acme")
        .await
        .unwrap();
    assert_eq!(models, ["model-a", "model-b"]);

    let empty = models_server(&[]).await;
    assert_eq!(
        format!(
            "{:#}",
            account_models(provider(&empty), "acme", "Acme")
                .await
                .unwrap_err()
        ),
        format!("Acme listed no models. {hint}")
    );

    let down = "http://127.0.0.1:1/v1";
    assert!(
        format!(
            "{:#}",
            account_models(provider(down), "acme", "Acme")
                .await
                .unwrap_err()
        )
        .starts_with(&format!("Acme couldn't list its models. {hint}"))
    );
}

#[tokio::test]
async fn a_cloud_platform_is_not_asked_for_an_account_model() {
    let _home = Home::new("setup-account-cloud");
    let err = choose_account_model(account_candidate("bedrock"), true)
        .await
        .unwrap_err();
    assert!(
        format!("{err:#}").starts_with("Amazon Bedrock needs its endpoint in the config."),
        "{err:#}"
    );
}

#[tokio::test]
async fn an_unknown_provider_says_how_to_log_in() {
    let _home = Home::new("setup-account-unknown");
    let err = choose_account_model(account_candidate("pigeon"), true)
        .await
        .unwrap_err();
    assert_eq!(format!("{err:#}"), "Run chanto login pigeon first");
}

#[tokio::test]
async fn a_candidate_that_already_has_a_model_is_kept() {
    let _home = Home::new("setup-account-model");
    let mut c = account_candidate("openai");
    c.model = Some("openai/gpt-5".into());
    let picked = choose_account_model(c, true).await.unwrap();
    assert_eq!(picked.model.as_deref(), Some("openai/gpt-5"));
}

#[test]
fn a_picker_row_names_the_model_or_the_account_catalog() {
    let label = |provider: &str, model: Option<&str>, recommended: bool| {
        let mut c = account_candidate(provider);
        c.model = model.map(String::from);
        c.recommended = recommended;
        candidate_label(&c)
    };
    assert_eq!(
        label("openai", Some("gpt-5"), true),
        "Recommended: gpt-5 — Credential available (env)"
    );
    assert_eq!(
        label("chanto", None, false),
        "chanto cloud models — Credential available (env)"
    );
    assert_eq!(
        label("chatgpt", None, false),
        "ChatGPT account catalog — Credential available (env)"
    );
    // A catalog provider shows its display name; an unknown one only its id.
    assert_eq!(
        label("openrouter", None, false),
        "OpenRouter — Credential available (env)"
    );
    assert_eq!(
        label("pigeon", None, false),
        "pigeon — Credential available (env)"
    );
}

#[test]
fn a_custom_provider_section_is_written_with_its_default_model() {
    let dir = tmpdir("setup-custom-save");
    let path = dir.join("config.toml");
    std::fs::write(&path, "mode = \"default\"\nmodel = \"local\"\n").unwrap();
    let p = CustomProvider {
        name: "MyAPI".into(),
        kind: crate::llm::ProviderKind::Openai,
        base_url: "https://api.example.com/v1/".into(),
        api_key: Some("sk-secret".into()),
        headers: [("X-Custom".to_string(), "yes".to_string())]
            .into_iter()
            .collect(),
        model: "big-model".into(),
    };
    save_custom_provider_to(&path, &p).unwrap();
    let t: toml::Table = toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(t["model"].as_str(), Some("myapi/big-model"));
    assert_eq!(t["mode"].as_str(), Some("default"));
    let sec = t["providers"]["myapi"].as_table().unwrap();
    assert_eq!(sec["kind"].as_str(), Some("openai"));
    assert_eq!(sec["base_url"].as_str(), Some("https://api.example.com/v1"));
    assert_eq!(sec["api_key"].as_str(), Some("sk-secret"));
    assert_eq!(sec["headers"]["X-Custom"].as_str(), Some("yes"));
    // Re-running replaces the section instead of keeping an old key or headers.
    save_custom_provider_to(
        &path,
        &CustomProvider {
            kind: crate::llm::ProviderKind::Anthropic,
            api_key: None,
            headers: Default::default(),
            model: "claude-x".into(),
            ..p.clone()
        },
    )
    .unwrap();
    let t: toml::Table = toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let sec = t["providers"]["myapi"].as_table().unwrap();
    assert_eq!(sec["kind"].as_str(), Some("anthropic"));
    assert!(sec.get("api_key").is_none() && sec.get("headers").is_none());
    assert_eq!(t["model"].as_str(), Some("myapi/claude-x"));
    // Bad input is refused before the file changes.
    let before = std::fs::read_to_string(&path).unwrap();
    let bad = CustomProvider {
        name: "openai".into(),
        ..p
    };
    assert!(save_custom_provider_to(&path, &bad).is_err());
    for raw in ["bad name", "openai", ""] {
        assert!(valid_provider_name(raw).is_err(), "{raw}");
    }
    assert_eq!(valid_provider_name(" My-API ").unwrap(), "my-api");
    for raw in ["", "not a url", "ftp://host/v1"] {
        assert!(valid_endpoint(raw).is_err(), "{raw}");
    }
    assert_eq!(parse_headers("X-One: 1, A: b:c").unwrap()["A"], "b:c");
    assert!(parse_headers("nope").is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    remove_dir_eventually(&dir);
}

/// Run the wizard with scripted answers; `picks` are returned by `choose`.
async fn scripted_wizard(
    asks: &[&str],
    secret: &str,
    picks: &[usize],
) -> (Result<Candidate>, Vec<String>) {
    let asks = std::sync::Mutex::new(
        asks.iter()
            .map(|s| s.to_string())
            .collect::<std::collections::VecDeque<_>>(),
    );
    let picks = std::sync::Mutex::new(
        picks
            .iter()
            .copied()
            .collect::<std::collections::VecDeque<_>>(),
    );
    let titles = std::sync::Mutex::new(Vec::new());
    let mut ask = |p: &str| {
        asks.lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| anyhow::anyhow!("unexpected prompt {p}"))
    };
    let mut ask_secret = |_p: &str| Ok(secret.to_string());
    let mut choose_io = |title: &str, labels: &[String]| {
        titles.lock().unwrap().push(title.to_string());
        if title == "Choose the default model" {
            assert!(labels.last().unwrap().starts_with("Type a model name"));
        }
        picks
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| anyhow::anyhow!("unexpected picker {title}"))
    };
    let mut io = Wizard {
        ask: &mut ask,
        secret: &mut ask_secret,
        choose: &mut choose_io,
    };
    let c = run_custom_provider(&mut io).await;
    (c, titles.into_inner().unwrap())
}

#[tokio::test]
async fn the_custom_provider_wizard_configures_a_provider_from_its_endpoint() {
    let home = Home::new("setup-custom-wizard");
    let base = models_server(&["model-b", "model-a"]).await;
    // Kind: OpenAI-compatible; then the sorted list's second model, model-b.
    let (c, titles) = scripted_wizard(&["corp", &base, "X-Team: core"], "sk-test", &[0, 1]).await;
    let c = c.unwrap();
    assert_eq!(c.provider, "corp");
    assert_eq!(c.model.as_deref(), Some("corp/model-b"));
    assert_eq!(
        titles,
        ["Which API does it speak?", "Choose the default model"]
    );
    let t: toml::Table =
        toml::from_str(&std::fs::read_to_string(home.dir.join("config.toml")).unwrap()).unwrap();
    assert_eq!(t["model"].as_str(), Some("corp/model-b"));
    let sec = t["providers"]["corp"].as_table().unwrap();
    assert_eq!(sec["kind"].as_str(), Some("openai"));
    assert_eq!(sec["base_url"].as_str(), Some(base.as_str()));
    assert_eq!(sec["api_key"].as_str(), Some("sk-test"));
    assert_eq!(sec["headers"]["X-Team"].as_str(), Some("core"));
}

#[tokio::test]
async fn the_custom_provider_wizard_asks_for_a_model_when_the_endpoint_has_none() {
    let _home = Home::new("setup-custom-empty");
    let base = models_server(&[]).await;
    // Default name "custom", no key, no headers, OpenAI-compatible, typed model.
    // An empty model name is refused, then the typed one is taken.
    let (c, _) = scripted_wizard(&["", &base, "", "", "typed-model"], "", &[0]).await;
    let c = c.unwrap();
    assert_eq!(c.provider, "custom");
    assert_eq!(c.model.as_deref(), Some("custom/typed-model"));
}

#[tokio::test]
async fn the_custom_provider_wizard_asks_for_a_model_when_the_endpoint_is_unreachable() {
    let home = Home::new("setup-custom-down");
    let (c, _) = scripted_wizard(
        &["custom", "http://127.0.0.1:1/v1", "", "typed-model"],
        "",
        &[0],
    )
    .await;
    assert_eq!(c.unwrap().model.as_deref(), Some("custom/typed-model"));
    // The Anthropic Messages kind is offered too.
    let (c, _) = scripted_wizard(&["claude", "http://127.0.0.1:1", "", "claude-x"], "", &[1]).await;
    let c = c.unwrap();
    assert_eq!(c.model.as_deref(), Some("claude/claude-x"));
    let t: toml::Table =
        toml::from_str(&std::fs::read_to_string(home.dir.join("config.toml")).unwrap()).unwrap();
    assert_eq!(t["providers"]["claude"]["kind"].as_str(), Some("anthropic"));
}
