//! 创建运行
//!
//! docPath: <https://open.feishu.cn/document/aily-v1/aily_session-run/create>

use crate::endpoints::AILY_V1_RUNS;
use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

/// 创建运行请求
///
/// 用于在指定会话中创建新的运行。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `aily_session_id`: 会话 ID，必填
///
/// # 请求体字段
///
/// 请求体为动态 JSON，根据具体需求传递
///
/// # 示例
///
/// ```rust,ignore
/// let body = serde_json::json!({
///     "skill_id": "skill_xxx"
/// });
/// let request = CreateRunRequest::new(config)
///     .aily_session_id("session_xxx")
///     .execute(body).await?;
/// ```
pub struct CreateRunRequest {
    config: Config,
    aily_session_id: String,
}

impl CreateRunRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            aily_session_id: String::new(),
        }
    }

    /// 会话 ID（路径参数）
    pub fn aily_session_id(mut self, aily_session_id: impl Into<String>) -> Self {
        self.aily_session_id = aily_session_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/aily-v1/aily_session-run/create>
    pub async fn execute(self, body: serde_json::Value) -> SDKResult<serde_json::Value> {
        self.execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: serde_json::Value,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<serde_json::Value> {
        // === 必填字段验证 ===
        validate_required!(self.aily_session_id, "aily_session_id 不能为空");

        let url = AILY_V1_RUNS.replace("{session_id}", &self.aily_session_id);
        let req: ApiRequest<serde_json::Value> = ApiRequest::post(&url).json_body(&body);

        Transport::request_typed(req, &self.config, Some(option), "创建运行").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_create_run_request_builder() {
        let config = Config::default();
        let request = CreateRunRequest::new(config).aily_session_id("session_xxx");
        assert_eq!(request.aily_session_id, "session_xxx");
    }

    #[test]
    fn test_create_run_request_default_values() {
        let config = Config::default();
        let request = CreateRunRequest::new(config);
        assert_eq!(request.aily_session_id, "");
    }

    #[test]
    fn test_create_run_request_with_multiple_ids() {
        let config = Config::default();
        let request1 = CreateRunRequest::new(config.clone()).aily_session_id("session_111");
        let request2 = CreateRunRequest::new(config).aily_session_id("session_222");
        assert_eq!(request1.aily_session_id, "session_111");
        assert_eq!(request2.aily_session_id, "session_222");
    }

    #[test]
    fn test_create_run_json_body() {
        let body = serde_json::json!({
            "skill_id": "skill_123",
            "inputs": {}
        });
        assert_eq!(body["skill_id"], "skill_123");
    }
}

#[test]
fn test_create_run_url_construction() {
    use crate::endpoints::aily::AILY_V1_RUNS;
    let url = AILY_V1_RUNS.replace("{session_id}", "session_123");
    assert_eq!(url, "/open-apis/aily/v1/sessions/session_123/runs");
    assert!(
        !url.contains("{session_id}"),
        "URL should not contain unreplaced placeholder"
    );
}

#[cfg(test)]
mod offline_fortieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_aily_run_create() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            CreateRunRequest::new(config)
                .execute(serde_json::json!({ "ok": true }))
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/aily/v1/sessions/sess1/runs"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CreateRunRequest::new(config.clone())
            .aily_session_id("sess1")
            .execute(serde_json::json!({ "ok": true }))
            .await
            .expect("create");
        CreateRunRequest::new(config)
            .aily_session_id("sess1")
            .execute_with_options(
                serde_json::json!({ "ok": true }),
                openlark_core::req_option::RequestOption::default(),
            )
            .await
            .expect("options");
    }
}
