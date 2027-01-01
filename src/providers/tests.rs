use super::*;

#[test]
fn catalog_ids_are_unique_and_urls_are_https() {
    let mut ids: Vec<&str> = CATALOG.iter().map(|h| h.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), CATALOG.len());
    // Cloud platforms derive their endpoint from region, project or resource.
    assert!(CATALOG.iter().all(|h| h.base_url.starts_with("https://")
        || ((h.kind.is_cloud() || h.id == "chanto") && h.base_url.is_empty())));
    assert!(find("groq").is_some() && find("nope").is_none());
}

#[test]
fn every_provider_has_a_way_to_authenticate() {
    for h in CATALOG {
        assert!(
            !h.env.is_empty() || h.browser_login || h.kind.is_cloud() || h.id == "chanto",
            "{} has no key variable, login or cloud credentials",
            h.id
        );
    }
}

#[test]
fn coding_plans_use_their_own_openai_endpoints() {
    for id in [
        "zai",
        "kimi-coding",
        "kimi-coding-cn",
        "qwen-coding",
        "qwen-coding-cn",
        "tencent-coding",
        "volcengine-coding",
        "stepfun-plan",
        "stepfun-plan-cn",
        "cline",
    ] {
        let h = find(id).unwrap_or_else(|| panic!("{id} is in the catalog"));
        assert_eq!(h.kind, OAI, "{id} should be OpenAI-compatible");
        assert!(
            h.base_url.starts_with("https://"),
            "{id} needs an https endpoint"
        );
        assert!(!h.env.is_empty(), "{id} needs its own key variable");
    }
}

#[test]
fn commandcode_uses_its_provider_api() {
    let h = find("commandcode").expect("commandcode is in the catalog");
    assert_eq!(h.kind, OAI);
    assert_eq!(h.base_url, "https://api.commandcode.ai/provider/v1");
    assert_eq!(h.env, &["CMD_API_KEY"]);
    assert!(key_page("commandcode").is_some());
}

/// Vercel Token Pass uses the same AI Gateway endpoint with a standard key, a
/// Token Pass-scoped key or a Vercel OIDC token.
#[test]
fn vercel_accepts_gateway_token_pass_and_oidc_credentials() {
    let h = find("vercel").expect("vercel is in the catalog");
    assert_eq!(h.kind, OAI);
    assert_eq!(h.base_url, "https://ai-gateway.vercel.sh/v1");
    assert_eq!(
        h.env,
        &[
            "AI_GATEWAY_API_KEY",
            "TOKEN_PASS_API_KEY",
            "VERCEL_OIDC_TOKEN"
        ]
    );
    assert!(key_page("vercel").is_some());
}

#[tokio::test]
async fn a_vercel_oidc_token_is_re_read_for_each_request() {
    let _lock = crate::compat::TEST_HOME_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("chanto-vercel-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    let vars = [
        "CHANTO_HOME",
        "AI_GATEWAY_API_KEY",
        "TOKEN_PASS_API_KEY",
        "VERCEL_OIDC_TOKEN",
    ];
    let saved: Vec<_> = vars.iter().map(|v| (*v, std::env::var_os(v))).collect();
    let set = |k: &str, v: Option<&str>| unsafe {
        // SAFETY: test-only, under TEST_HOME_LOCK.
        match v {
            Some(v) => std::env::set_var(k, v),
            None => std::env::remove_var(k),
        }
    };
    set("CHANTO_HOME", Some(&dir.to_string_lossy()));
    set("AI_GATEWAY_API_KEY", None);
    set("TOKEN_PASS_API_KEY", None);
    set("VERCEL_OIDC_TOKEN", Some("oidc-one"));
    let p = crate::llm::builtin_provider("vercel", "zai/glm-5.3")
        .expect("a Vercel OIDC token is a credential");
    assert_eq!(p.bearer().await.unwrap().as_deref(), Some("oidc-one"));
    // Vercel rotates the token, so the next request picks up the new value.
    set("VERCEL_OIDC_TOKEN", Some("oidc-two"));
    assert_eq!(p.bearer().await.unwrap().as_deref(), Some("oidc-two"));
    // A Token Pass-scoped key works without a standard gateway key.
    set("VERCEL_OIDC_TOKEN", None);
    set("TOKEN_PASS_API_KEY", Some("vcst_scoped"));
    let p = crate::llm::builtin_provider("vercel", "zai/glm-5.3").expect("scoped key");
    assert_eq!(p.bearer().await.unwrap().as_deref(), Some("vcst_scoped"));
    assert!(p.token_env.is_none());
    // A standard key takes precedence over both.
    set("AI_GATEWAY_API_KEY", Some("standard"));
    set("VERCEL_OIDC_TOKEN", Some("oidc-three"));
    let p = crate::llm::builtin_provider("vercel", "zai/glm-5.3").expect("standard key");
    assert_eq!(p.bearer().await.unwrap().as_deref(), Some("standard"));
    for (k, v) in &saved {
        set(k, v.as_deref().and_then(|v| v.to_str()));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn command_code_models_use_their_published_windows() {
    assert_eq!(
        context("commandcode", "deepseek/deepseek-v4.1-flash"),
        Some(1_000_000)
    );
    assert_eq!(
        context("commandcode", "deepseek/deepseek-v4-flash-fast"),
        Some(1_000_000)
    );
    assert_eq!(context("commandcode", "zai-org/GLM-5"), Some(200_000));
    assert_eq!(
        context("commandcode", "moonshotai/Kimi-K2.7-Code"),
        Some(262_144)
    );
    assert_eq!(context("commandcode", "xai/grok-4.5"), Some(500_000));
    assert_eq!(context("commandcode", "mystery/model"), None);
}

#[test]
fn a_section_at_a_catalog_endpoint_inherits_its_windows() {
    let url = find("commandcode").unwrap().base_url;
    let model = "deepseek/deepseek-v4.1-flash";
    assert_eq!(section_context("commandcode", url, model), Some(1_000_000));
    assert_eq!(
        section_context("commandcode", &format!("{url}/"), model),
        Some(1_000_000)
    );
    assert_eq!(
        section_context("commandcode", "http://localhost:8080/v1", model),
        None
    );
    assert_eq!(section_context("custom", url, model), None);
}
