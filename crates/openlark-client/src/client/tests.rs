use super::{Client, ClientBuilder};
use crate::Result;
use openlark_core::error::ErrorTrait;
use std::time::Duration;

#[test]
fn test_client_builder() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .timeout(Duration::from_secs(30))
        .build();

    assert!(client.is_ok());
}

#[test]
fn test_client_builder_populates_core_config_options() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .timeout(Duration::from_secs(45))
        .retry_count(4)
        .enable_log(false)
        .max_response_size(8 * 1024 * 1024)
        .add_header("X-Test", "true")
        .build()
        .unwrap();

    assert_eq!(client.config().req_timeout(), Some(Duration::from_secs(45)));
    assert_eq!(client.config().retry_count(), 4);
    assert!(!client.config().enable_log());
    assert_eq!(client.config().max_response_size(), 8 * 1024 * 1024);
    assert_eq!(
        client.config().header().get("X-Test"),
        Some(&"true".to_string())
    );
}

#[test]
fn test_client_with_core_config() {
    let core_config = openlark_core::config::Config::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .base_url("https://open.feishu.cn")
        .retry_count(2)
        .build();

    let client = Client::with_core_config(core_config).unwrap();

    assert_eq!(client.config().app_id(), "test_app_id");
    assert_eq!(client.config().app_secret(), "test_app_secret");
    assert_eq!(client.config().retry_count(), 2);
}

#[test]
fn test_client_config() {
    let config = openlark_core::config::Config::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .base_url("https://open.feishu.cn")
        .build();

    let client = Client::with_core_config(config).unwrap();
    assert_eq!(client.config().app_id(), "test_app_id");
    assert_eq!(client.config().app_secret(), "test_app_secret");
    assert!(client.is_configured());
}

#[test]
fn test_client_not_configured() {
    let config = openlark_core::config::Config::builder().build();

    let client_result = Client::with_core_config(config);
    assert!(client_result.is_err());

    if let Err(error) = client_result {
        assert!(error.is_config_error() || error.is_validation_error());
        assert!(!error.user_message().unwrap_or("未知错误").is_empty());
    }
}

// ===== #416: unified with_checked_core_config seam =====

/// `Config::validate` 经 `validation_builder` 时 field 在 `CoreError::Validation` 变体上；
/// `validation_error()` 还会写入 context。两种路径都接受。
fn validation_field(err: &openlark_core::error::CoreError) -> Option<&str> {
    match err {
        openlark_core::error::CoreError::Validation { field, .. } => Some(field.as_ref()),
        _ => err.context().get_context("field"),
    }
}

#[test]
fn test_with_core_config_rejects_custom_host_without_flag() {
    let config = openlark_core::config::Config::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .base_url("https://proxy.example.com")
        .build();
    let err = Client::with_core_config(config).unwrap_err();
    assert!(err.is_validation_error());
    assert_eq!(validation_field(&err), Some("base_url"));
    assert_eq!(
        err.context().get_context("operation"),
        Some("Client::with_core_config")
    );
    let msg = format!("{err}");
    assert!(
        msg.contains("allow_custom_base_url") || msg.contains("白名单"),
        "with_core_config 必须执行白名单: {msg}"
    );
}

#[test]
fn test_with_core_config_allows_custom_host_with_flag() {
    let config = openlark_core::config::Config::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .base_url("https://proxy.example.com")
        .allow_custom_base_url(true)
        .build();
    let client = Client::with_core_config(config).unwrap();
    assert!(client.config().allow_custom_base_url());
    assert_eq!(client.config().base_url(), "https://proxy.example.com");
}

#[test]
fn test_with_core_config_accepts_unset_timeout() {
    let config = openlark_core::config::Config::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .base_url("https://open.feishu.cn")
        .build();
    assert!(config.req_timeout().is_none());
    let client = Client::with_core_config(config).unwrap();
    assert!(client.config().req_timeout().is_none());
}

#[test]
fn test_with_core_config_rejects_zero_timeout() {
    let config = openlark_core::config::Config::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .base_url("https://open.feishu.cn")
        .req_timeout(Duration::ZERO)
        .build();
    let err = Client::with_core_config(config).unwrap_err();
    assert!(err.is_validation_error());
    assert_eq!(validation_field(&err), Some("timeout"));
    assert_eq!(
        err.context().get_context("operation"),
        Some("Client::with_core_config")
    );
}

#[test]
fn test_client_builder_rejects_zero_timeout() {
    let err = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .timeout(Duration::ZERO)
        .build()
        .unwrap_err();
    assert!(err.is_validation_error());
    assert_eq!(validation_field(&err), Some("timeout"));
    assert_eq!(
        err.context().get_context("operation"),
        Some("ClientBuilder::build")
    );
}

#[test]
fn test_client_builder_validation_error_has_operation_context() {
    let err = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .base_url("https://proxy.example.com")
        .build()
        .unwrap_err();
    assert!(err.is_validation_error());
    assert_eq!(validation_field(&err), Some("base_url"));
    assert_eq!(
        err.context().get_context("operation"),
        Some("ClientBuilder::build")
    );
}

#[test]
fn test_with_core_config_empty_app_id_field_and_operation() {
    let config = openlark_core::config::Config::builder()
        .app_secret("secret")
        .base_url("https://open.feishu.cn")
        .build();
    let err = Client::with_core_config(config).unwrap_err();
    assert!(err.is_validation_error());
    assert_eq!(validation_field(&err), Some("app_id"));
    let other = openlark_core::error::configuration_error("offline");
    assert_eq!(validation_field(&other), None);
    assert_eq!(
        err.context().get_context("operation"),
        Some("Client::with_core_config")
    );
}

#[test]
fn test_client_clone() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let cloned_client = client.clone();
    assert_eq!(client.config().app_id(), cloned_client.config().app_id());
}

#[cfg(feature = "cardkit")]
#[test]
fn test_cardkit_chain_exists() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let _ = &client.cardkit.v1.card;
}

#[cfg(feature = "docs")]
#[test]
fn test_docs_chain_exists() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let _ = client.docs.config();
}

#[cfg(feature = "communication")]
#[test]
fn test_communication_chain_exists() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let _ = client.communication.config();
}

#[cfg(feature = "meeting")]
#[test]
fn test_meeting_chain_exists() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let _ = client.meeting.config();
}

#[cfg(feature = "communication")]
#[test]
fn test_communication_aily_chain_exists() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let aily = &client.communication.aily;

    let _ = aily.aily_session().create();
    let _ = aily.aily_session().delete("session_123");
    let _ = aily.aily_session().get("session_123");
    let _ = aily.aily_session().update("session_123");

    let _ = aily.aily_session().aily_message().create("session_123");
    let _ = aily
        .aily_session()
        .aily_message()
        .get("session_123", "message_123");
    let _ = aily.aily_session().aily_message().list("session_123");

    let _ = aily.aily_session().run().cancel("session_123", "run_123");
    let _ = aily.aily_session().run().create("session_123");
    let _ = aily.aily_session().run().get("session_123", "run_123");
    let _ = aily.aily_session().run().list("session_123");

    let _ = aily.app().data_asset().create("app_123");
    let _ = aily.app().data_asset().delete("app_123", "asset_123");
    let _ = aily.app().data_asset().get("app_123", "asset_123");
    let _ = aily.app().data_asset().list("app_123");
    let _ = aily.app().data_asset().upload_file("app_123");
    let _ = aily.app().data_asset_tag().list("app_123");
    let _ = aily.app().knowledge().ask("app_123");
    let _ = aily.app().skill().get("app_123", "skill_123");
    let _ = aily.app().skill().list("app_123");
    let _ = aily.app().skill().start("app_123", "skill_123");

    let _ = aily
        .agent()
        .agent_artifact()
        .get("agent_123", "artifact_123");
    let _ = aily.agent().agent_attachment().create("agent_123");
    let _ = aily.agent().agent_chat().create("agent_123");
    let _ = aily.agent().agent_chat().get("agent_123", "chat_123");
    let _ = aily.agent().agent_chat_session().create("agent_123");
    let _ = aily
        .agent()
        .agent_chat_session()
        .get("agent_123", "session_123");
    let _ = aily.agent().agent_visibility().check("agent_123");

    let _ = aily.tenant().app_stat().list();
    let _ = client.communication.aily.config();
}

#[cfg(feature = "hr")]
#[test]
fn test_hr_okr_v2_chain_exists() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let okr_v2 = client.hr.okr.v2();

    let _ = okr_v2.alignment().get("alignment_123");
    let _ = okr_v2.alignment().delete("alignment_123");
    let _ = okr_v2.category().list();
    let _ = okr_v2
        .cycle()
        .list("user_123")
        .user_id_type("open_id")
        .page_size(20);
    let _ = okr_v2.cycle().objectives_position("cycle_123");
    let _ = okr_v2.cycle().objectives_weight("cycle_123");
    let _ = okr_v2.cycle().create_objective("cycle_123");
    let _ = okr_v2.cycle().list_objectives("cycle_123");
    let _ = okr_v2.indicator().patch("indicator_123");
    let _ = okr_v2.key_result().get("kr_123");
    let _ = okr_v2.key_result().delete("kr_123");
    let _ = okr_v2.key_result().patch("kr_123");
    let _ = okr_v2.key_result().list_indicators("kr_123");
    let _ = okr_v2.key_result().list_progresses("kr_123");
    let _ = okr_v2.objective().get("obj_123");
    let _ = okr_v2.objective().delete("obj_123");
    let _ = okr_v2.objective().patch("obj_123");
    let _ = okr_v2.objective().key_results_position("obj_123");
    let _ = okr_v2.objective().key_results_weight("obj_123");
    let _ = okr_v2.objective().create_alignment("obj_123");
    let _ = okr_v2.objective().list_alignments("obj_123");
    let _ = okr_v2.objective().list_indicators("obj_123");
    let _ = okr_v2.objective().create_key_result("obj_123");
    let _ = okr_v2.objective().list_key_results("obj_123");
    let _ = okr_v2.objective().list_progresses("obj_123");
    let _ = okr_v2.config();
}

#[cfg(feature = "meeting")]
#[test]
fn test_meeting_vc_note_chain_exists() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    // Verify VC note chain access compiles
    let _ = client.meeting.vc.v1.note.get("note_123");
    let _ = client.meeting.vc.v1.note.subscribe();
    let _ = client.meeting.vc.v1.note.unsubscribe();
    let _ = client.meeting.vc.v1.note.config();
}

#[cfg(feature = "workflow")]
#[test]
fn test_workflow_task_v2_chain_exists() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let task = client.workflow.v2().task();

    let _ = task.create();
    let _ = task.update("task_123");
    let _ = task.delete("task_123");
    let _ = task.get("task_123");
    let _ = task.list();
    let _ = task.complete("task_123");
    let _ = task.uncomplete("task_123");
    let _ = task.subtask("task_123");
    let _ = task.add_tasklist("task_123");
    let _ = task.remove_tasklist("task_123");
    let _ = task.tasklists("task_123");
    let _ = task.add_members("task_123");
    let _ = task.remove_members("task_123");
    let _ = task.add_reminders("task_123");
    let _ = task.remove_reminders("task_123");
    let _ = task.add_dependencies("task_123");
    let _ = task.remove_dependencies("task_123");
    let _ = task.set_ancestor_task("task_123");
    let _ = task
        .search()
        .page_size(20)
        .page_token("token_abc")
        .user_id_type("open_id");

    let _ = client
        .workflow
        .v2()
        .tasklist()
        .search()
        .page_size(20)
        .page_token("token_abc")
        .user_id_type("open_id");
}

/// `execute_with_context` 是 `ClientErrorHandling` trait（#471 已移除）后保留的等价
/// inherent 方法：为异步操作结果附加 `operation` / `component` 上下文。
#[tokio::test]
async fn test_execute_with_context_attaches_operation_context() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let result = client
        .execute_with_context("test_operation", async {
            Err::<i32, _>(crate::error::network_error("async error"))
        })
        .await;

    assert!(result.is_err());
    if let Err(error) = result {
        assert!(error.context().has_context("operation"));
        assert_eq!(
            error.context().get_context("operation"),
            Some("test_operation")
        );
        assert_eq!(error.context().get_context("component"), Some("Client"));
    }
}

#[test]
fn test_from_env_missing_vars() {
    let builder = ClientBuilder::default();
    let result = builder.build();
    assert!(result.is_err());
}

#[test]
fn test_from_app_id_string() {
    crate::test_utils::with_env_vars(
        &[
            ("OPENLARK_APP_ID", Some("test_app_id")),
            ("OPENLARK_APP_SECRET", Some("test_secret")),
        ],
        || {
            let result: Result<Client> = Client::from_env();
            assert!(result.is_ok());

            if let Ok(client) = result {
                assert_eq!(client.config().app_id(), "test_app_id");
                assert_eq!(client.config().app_secret(), "test_secret");
            }
        },
    );
}

#[test]
fn test_builder_default_requires_credentials() {
    struct AlwaysTrace;
    impl tracing::Subscriber for AlwaysTrace {
        fn enabled(&self, _metadata: &tracing::Metadata<'_>) -> bool {
            true
        }
        fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            tracing::span::Id::from_u64(1)
        }
        fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}
        fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}
        fn event(&self, _event: &tracing::Event<'_>) {}
        fn enter(&self, _span: &tracing::span::Id) {}
        fn exit(&self, _span: &tracing::span::Id) {}
    }
    let _guard = tracing::subscriber::set_default(AlwaysTrace);
    let first = tracing::info_span!("unit67_client_a");
    let second = tracing::info_span!("unit67_client_b", detail = tracing::field::Empty);
    second.follows_from(&first);
    second.record("detail", "offline");
    let _entered = second.enter();
    // 空 builder 构建失败（经公开 interface 观察，不读私有字段）
    let result = ClientBuilder::default().build();
    assert!(result.is_err());
}

// ===== #415: ClientBuilder delegates to core ConfigBuilder =====

#[test]
fn test_client_builder_default_timeout_is_30s() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();
    assert_eq!(
        client.config().req_timeout(),
        Some(Duration::from_secs(30)),
        "ClientBuilder 默认超时应为 30 秒"
    );
}

#[test]
fn test_client_builder_allow_custom_base_url_propagates() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .base_url("https://proxy.example.com")
        .allow_custom_base_url(true)
        .build()
        .unwrap();
    assert!(client.config().allow_custom_base_url());
    assert_eq!(client.config().base_url(), "https://proxy.example.com");
}

#[test]
fn test_client_builder_custom_host_rejected_without_flag() {
    let err = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .base_url("https://proxy.example.com")
        .build()
        .unwrap_err();
    let msg = format!("{err}");
    assert!(
        msg.contains("allow_custom_base_url") || msg.contains("白名单"),
        "未放行自定义域名应失败: {msg}"
    );
}

#[test]
fn test_client_builder_from_env_then_setter_overrides() {
    crate::test_utils::with_env_vars(
        &[
            ("OPENLARK_APP_ID", Some("env_app")),
            ("OPENLARK_APP_SECRET", Some("env_secret")),
            ("OPENLARK_TIMEOUT", Some("90")),
        ],
        || {
            let client = Client::builder()
                .from_env()
                .app_id("code_app")
                .timeout(Duration::from_secs(12))
                .build()
                .unwrap();
            assert_eq!(client.config().app_id(), "code_app");
            assert_eq!(client.config().app_secret(), "env_secret");
            assert_eq!(client.config().req_timeout(), Some(Duration::from_secs(12)));
        },
    );
}

#[test]
fn test_client_builder_setter_then_from_env_overrides() {
    crate::test_utils::with_env_vars(
        &[
            ("OPENLARK_APP_ID", Some("env_app")),
            ("OPENLARK_APP_SECRET", Some("env_secret")),
            ("OPENLARK_TIMEOUT", Some("90")),
        ],
        || {
            let client = Client::builder()
                .app_id("code_app")
                .app_secret("code_secret")
                .timeout(Duration::from_secs(12))
                .from_env()
                .build()
                .unwrap();
            assert_eq!(client.config().app_id(), "env_app");
            assert_eq!(client.config().app_secret(), "env_secret");
            assert_eq!(client.config().req_timeout(), Some(Duration::from_secs(90)));
        },
    );
}

#[test]
fn test_client_builder_header_incremental_and_last_write_wins() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .add_header("X-A", "1")
        .add_header("X-B", "2")
        .add_header("X-A", "3")
        .build()
        .unwrap();
    assert_eq!(client.config().header().get("X-A"), Some(&"3".to_string()));
    assert_eq!(client.config().header().get("X-B"), Some(&"2".to_string()));
}

#[test]
fn test_client_builder_preserves_all_options_through_config() {
    use openlark_core::constants::AppType;

    let client = Client::builder()
        .app_id("opt_app")
        .app_secret("opt_secret")
        .app_type(AppType::Marketplace)
        .enable_token_cache(false)
        .base_url("https://open.larksuite.com")
        .timeout(Duration::from_secs(55))
        .retry_count(5)
        .enable_log(false)
        .max_response_size(12345)
        .add_header("X-Custom", "v")
        .allow_custom_base_url(false)
        .build()
        .unwrap();

    let c = client.config();
    assert_eq!(c.app_id(), "opt_app");
    assert_eq!(c.app_secret(), "opt_secret");
    assert_eq!(c.app_type(), AppType::Marketplace);
    assert!(!c.enable_token_cache());
    assert_eq!(c.base_url(), "https://open.larksuite.com");
    assert_eq!(c.req_timeout(), Some(Duration::from_secs(55)));
    assert_eq!(c.retry_count(), 5);
    assert!(!c.enable_log());
    assert_eq!(c.max_response_size(), 12345);
    assert_eq!(c.header().get("X-Custom"), Some(&"v".to_string()));
    assert!(!c.allow_custom_base_url());
}

#[test]
fn test_client_builder_clone_and_redacted_debug() {
    let builder = Client::builder()
        .app_id("debug_app")
        .app_secret("super-secret-value")
        .add_header("Authorization", "Bearer secret-token");
    let cloned = builder.clone();
    let debug = format!("{builder:?}");
    assert!(
        debug.starts_with("ClientBuilder"),
        "Debug 应以 ClientBuilder 开头: {debug}"
    );
    assert!(
        !debug.contains("super-secret-value"),
        "Debug 不得泄露 app_secret: {debug}"
    );
    assert!(
        !debug.contains("Bearer secret-token"),
        "Debug 不得泄露 header 值: {debug}"
    );

    let client = cloned.build().unwrap();
    assert_eq!(client.config().app_id(), "debug_app");
}

#[cfg(feature = "communication")]
#[test]
fn test_communication_service_access() {
    let client = Client::builder()
        .app_id("test_app_id")
        .app_secret("test_app_secret")
        .build()
        .unwrap();

    let _comm = &client.communication;
}

#[cfg(feature = "security")]
mod security_propagation_tests {
    use super::Client;
    use openlark_core::config::Config;
    use openlark_core::error::ErrorTrait;
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    /// acs 用户/设备类接口按飞书文档要求 tenant_access_token（#511/#515），
    /// 故 security leaf 走 tenant_access_token/internal 取证。
    async fn mount_tenant_token(server: &MockServer, token: &str) {
        Mock::given(method("POST"))
            .and(path("/open-apis/auth/v3/tenant_access_token/internal"))
            .and(body_json(serde_json::json!({
                "app_id": "root_app",
                "app_secret": "root_secret"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "tenant_access_token": token,
                "expire": 7200
            })))
            .mount(server)
            .await;
    }

    #[test]
    fn documented_v018_core_config_construction_path_compiles() {
        let config = Config::builder()
            .app_id("root_app")
            .app_secret("root_secret")
            .build();
        let client = Client::with_core_config(config).expect("documented v0.18 path");
        let _security = &client.security;
    }

    /// 通过根 Client 构造 + security.acs leaf 执行，证明 ACS 使用 retained canonical Config（#445）。
    /// 覆盖 base_url、headers、根 Client 安装的 AuthTokenProvider、Authorization 与 typed response。
    #[tokio::test]
    async fn root_client_security_leaf_uses_installed_provider_and_returns_typed_data() {
        let server = MockServer::start().await;
        mount_tenant_token(&server, "root_provider_token").await;

        Mock::given(method("GET"))
            .and(path("/open-apis/acs/v1/users"))
            .and(header("X-Root-Custom", "propagated"))
            .and(header("Authorization", "Bearer root_provider_token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "ok",
                "data": { "has_more": false, "items": [] }
            })))
            .mount(&server)
            .await;

        let client = Client::builder()
            .app_id("root_app")
            .app_secret("root_secret")
            .base_url(server.uri())
            .allow_custom_base_url(true)
            .add_header("X-Root-Custom", "propagated")
            .build()
            .expect("root client build");

        let list_resp = client
            .security
            .acs
            .v1()
            .users()
            .list()
            .execute()
            .await
            .expect("root->security leaf 调用应成功");

        assert!(!list_resp.has_more);

        let rec = server.received_requests().await.unwrap_or_default();
        assert_eq!(rec.len(), 2, "应先取 tenant token，再调用 security leaf");
        assert!(
            rec.iter()
                .any(|req| req.url.path() == "/open-apis/acs/v1/users"),
            "必须命中 wiremock 上的 security 端点"
        );
    }

    /// 最高 seam 必须保留 retry-relevant API 错误及 request ID。
    #[tokio::test]
    async fn root_client_security_leaf_preserves_retryable_error_and_request_id() {
        let server = MockServer::start().await;
        mount_tenant_token(&server, "root_error_provider_token").await;

        Mock::given(method("GET"))
            .and(path("/open-apis/acs/v1/users"))
            .and(header("Authorization", "Bearer root_error_provider_token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 503,
                "msg": "security service unavailable",
                "request_id": "req-root-security-503"
            })))
            .mount(&server)
            .await;

        let client = Client::builder()
            .app_id("root_app")
            .app_secret("root_secret")
            .base_url(server.uri())
            .allow_custom_base_url(true)
            .retry_count(2)
            .build()
            .expect("root client build");

        let err = client
            .security
            .acs
            .v1()
            .users()
            .list()
            .execute()
            .await
            .expect_err("503 业务错误必须向上传播");

        assert!(err.is_retryable(), "503 API 错误应标记为可重试");
        assert_eq!(err.context().request_id(), Some("req-root-security-503"));
        assert!(err.to_string().contains("security service unavailable"));
    }
}

mod client_assertion_build {
    use super::Client;
    #[cfg(not(feature = "auth"))]
    use openlark_core::auth::CLIENT_ASSERTION_NEEDS_AUTH_FEATURE;
    use openlark_core::auth::ClientAssertionProvider;
    #[cfg(feature = "auth")]
    use openlark_core::auth::TokenRequest;
    #[cfg(feature = "auth")]
    use openlark_core::auth::{
        CLIENT_ASSERTION_CUSTOM_BASE_URL, CLIENT_ASSERTION_MARKETPLACE_UNSUPPORTED,
    };
    #[cfg(feature = "auth")]
    use openlark_core::constants::AppType;
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Debug)]
    struct FixedAssertion {
        calls: Arc<AtomicUsize>,
    }

    impl FixedAssertion {
        fn new() -> (Self, Arc<AtomicUsize>) {
            let calls = Arc::new(AtomicUsize::new(0));
            (
                Self {
                    calls: Arc::clone(&calls),
                },
                calls,
            )
        }
    }

    impl ClientAssertionProvider for FixedAssertion {
        fn retrieve_assertion<'a>(
            &'a self,
            aud: &'a str,
        ) -> Pin<Box<dyn Future<Output = openlark_core::SDKResult<String>> + Send + 'a>> {
            let _ = aud;
            Box::pin(async move {
                self.calls.fetch_add(1, Ordering::SeqCst);
                Ok("fake-assertion".to_string())
            })
        }
    }

    #[test]
    fn missing_secret_without_provider_keeps_old_message() {
        let err = Client::builder()
            .app_id("cli_demo")
            .build()
            .expect_err("没有供给时 secret 仍必填");
        assert!(err.to_string().contains("app_secret 不能为空"));
    }

    #[test]
    fn empty_app_id_still_fails_with_provider() {
        let (provider, _) = FixedAssertion::new();
        let err = Client::builder()
            .app_id("")
            .client_assertion_provider(provider)
            .build()
            .expect_err("app_id 仍必填");
        assert!(err.to_string().contains("app_id 不能为空"));
    }

    #[cfg(feature = "auth")]
    #[test]
    fn assertion_only_client_is_configured() {
        let (provider, _) = FixedAssertion::new();
        let client = Client::builder()
            .app_id("cli_demo")
            .client_assertion_provider(provider)
            .build()
            .expect("官方 base_url 可推导 OAuth 端点");
        assert!(client.is_configured());
        assert!(client.config().app_secret().is_empty());
        assert!(!client.config().requires_app_secret());
    }

    #[cfg(feature = "auth")]
    #[tokio::test]
    async fn marketplace_and_custom_base_fail_before_http() {
        let server = wiremock::MockServer::start().await;
        let (provider, _) = FixedAssertion::new();
        let err = Client::builder()
            .app_id("cli_demo")
            .app_secret("secret_demo")
            .app_type(AppType::Marketplace)
            .base_url(server.uri())
            .oauth_base_url(server.uri())
            .allow_custom_base_url(true)
            .client_assertion_provider(provider)
            .build()
            .expect_err("marketplace 不能装供给");
        assert!(
            err.to_string()
                .contains(CLIENT_ASSERTION_MARKETPLACE_UNSUPPORTED)
        );

        let (provider, _) = FixedAssertion::new();
        let err = Client::builder()
            .app_id("cli_demo")
            .base_url(server.uri())
            .allow_custom_base_url(true)
            .client_assertion_provider(provider)
            .build()
            .expect_err("自定义域必须有 oauth_base_url");
        assert!(err.to_string().contains(CLIENT_ASSERTION_CUSTOM_BASE_URL));
        assert!(
            server
                .received_requests()
                .await
                .unwrap_or_default()
                .is_empty()
        );
    }

    #[cfg(feature = "auth")]
    #[tokio::test]
    async fn transport_request_uses_exchanged_tenant_token() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("POST"))
            .and(wiremock::matchers::path("/oauth/v3/token"))
            .respond_with(
                wiremock::ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "access_token": "tat_fake",
                    "expires_in": 7200
                })),
            )
            .expect(1)
            .mount(&server)
            .await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/open-apis/probe"))
            .and(wiremock::matchers::header(
                "Authorization",
                "Bearer tat_fake",
            ))
            .respond_with(
                wiremock::ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "code": 0,
                    "msg": "ok",
                    "data": {}
                })),
            )
            .expect(1)
            .mount(&server)
            .await;
        for grant_path in [
            "/open-apis/auth/v3/tenant_access_token/internal",
            "/open-apis/auth/v3/app_access_token/internal",
            "/open-apis/auth/v3/tenant_access_token",
            "/open-apis/auth/v3/app_access_token",
        ] {
            wiremock::Mock::given(wiremock::matchers::method("POST"))
                .and(wiremock::matchers::path(grant_path))
                .respond_with(wiremock::ResponseTemplate::new(500))
                .expect(0)
                .mount(&server)
                .await;
        }

        let (provider, calls) = FixedAssertion::new();
        let client = Client::builder()
            .app_id("cli_demo")
            .client_assertion_provider(provider)
            .base_url(server.uri())
            .oauth_base_url(server.uri())
            .allow_custom_base_url(true)
            .build()
            .expect("注入前的 Config 上带着供给");

        let response = openlark_core::http::Transport::<serde_json::Value>::request(
            openlark_core::api::ApiRequest::<serde_json::Value>::get("/open-apis/probe"),
            client.config(),
            None,
        )
        .await
        .expect("业务请求应带上换到的 tenant token");
        assert!(response.is_success());
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        let received = server.received_requests().await.unwrap_or_default();
        assert!(
            received
                .iter()
                .any(|request| request.url.path() == "/open-apis/probe")
        );
        assert_eq!(
            received
                .iter()
                .filter(|request| request.url.path() == "/oauth/v3/token")
                .count(),
            1
        );
    }

    #[cfg(feature = "auth")]
    #[tokio::test]
    async fn client_timeout_covers_assertion_exchange() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("POST"))
            .and(wiremock::matchers::path("/oauth/v3/token"))
            .respond_with(
                wiremock::ResponseTemplate::new(200)
                    .set_delay(std::time::Duration::from_secs(3))
                    .set_body_json(serde_json::json!({
                        "access_token": "tat_late",
                        "expires_in": 7200
                    })),
            )
            .mount(&server)
            .await;

        let (provider, _) = FixedAssertion::new();
        let client = Client::builder()
            .app_id("cli_demo")
            .client_assertion_provider(provider)
            .base_url(server.uri())
            .oauth_base_url(server.uri())
            .allow_custom_base_url(true)
            .timeout(std::time::Duration::from_millis(200))
            .build()
            .expect("ClientBuilder::timeout 应写入 Config::req_timeout");
        assert_eq!(
            client.config().req_timeout(),
            Some(std::time::Duration::from_millis(200))
        );

        let started = std::time::Instant::now();
        let err = client
            .config()
            .token_provider()
            .get_token(TokenRequest::tenant())
            .await
            .expect_err("客户端超时应覆盖 assertion 换票");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "换票不应无限等待，实际 {:?}",
            started.elapsed()
        );
        let mut message = err.to_string();
        if let openlark_core::error::CoreError::Network(net) = &err {
            let mut source = net
                .source
                .as_ref()
                .map(|item| item.as_ref() as &dyn std::error::Error);
            while let Some(inner) = source {
                message.push(' ');
                message.push_str(&inner.to_string());
                source = inner.source();
            }
        }
        let message = message.to_ascii_lowercase();
        assert!(
            message.contains("timed out") || message.contains("timeout"),
            "应是请求超时，实际 {message}"
        );
    }

    #[cfg(not(feature = "auth"))]
    #[test]
    fn provider_without_auth_feature_fails_build() {
        let (provider, _) = FixedAssertion::new();
        let err = Client::builder()
            .app_id("cli_demo")
            .client_assertion_provider(provider)
            .build()
            .expect_err("没有 auth feature 不能换票");
        assert!(
            err.to_string()
                .contains(CLIENT_ASSERTION_NEEDS_AUTH_FEATURE)
        );
    }

    #[test]
    fn unit50_core_and_api_config_accessors() {
        let client = Client::builder()
            .app_id("client50")
            .app_secret("client50")
            .build()
            .expect("client");
        assert_eq!(client.core_config().app_id(), "client50");
        assert_eq!(client.api_config().app_id(), "client50");
    }
}
