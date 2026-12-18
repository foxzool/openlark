//! 获取当前用户的可见性
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/aily-v1/agent-visibility/check>

use crate::common::api_utils::serialize_params;
use crate::endpoints::AILY_V1_AGENT_VISIBILITY_CHECK;
use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 获取当前用户的可见性请求。
#[derive(Debug, Clone)]
pub struct CheckAgentVisibilityRequest {
    config: Arc<Config>,
    agent_id: String,
}

impl CheckAgentVisibilityRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            agent_id: String::new(),
        }
    }

    /// 设置路径参数 `agent_id`。
    pub fn agent_id(mut self, agent_id: impl Into<String>) -> Self {
        self.agent_id = agent_id.into();
        self
    }

    /// 执行请求。
    pub async fn execute(self, body: serde_json::Value) -> SDKResult<serde_json::Value> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: serde_json::Value,
        option: RequestOption,
    ) -> SDKResult<serde_json::Value> {
        validate_required!(self.agent_id, "agent_id 不能为空");

        if body.is_null() {
            return Err(openlark_core::error::validation_error(
                "body",
                "请求体不能为空",
            ));
        }

        let url = AILY_V1_AGENT_VISIBILITY_CHECK.replace("{agent_id}", &self.agent_id);
        let req: ApiRequest<serde_json::Value> =
            ApiRequest::post(&url).body(serialize_params(&body, "获取当前用户的可见性")?);

        Transport::request_typed(req, &self.config, Some(option), "获取当前用户的可见性").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = CheckAgentVisibilityRequest::new(config);
    }

    #[test]
    fn builder_sets_agent_id() {
        let config = Arc::new(Config::default());
        let request = CheckAgentVisibilityRequest::new(config).agent_id("agent_123");
        assert_eq!(request.agent_id, "agent_123");
    }

    #[test]
    fn test_check_agent_visibility_request_url_construction() {
        use crate::endpoints::aily::AILY_V1_AGENT_VISIBILITY_CHECK;
        let url = AILY_V1_AGENT_VISIBILITY_CHECK.replace("{agent_id}", "agent_1");
        assert_eq!(
            url,
            "/open-apis/aily/v1/agents/agent_1/agent_visibility/check"
        );
        assert!(
            !url.contains("{"),
            "URL should not contain unreplaced placeholders"
        );
    }
}

#[cfg(test)]
mod offline_thirty_third_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_agent_visibility_check() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            CheckAgentVisibilityRequest::new(config.clone())
                .execute(serde_json::json!({}))
                .await
                .is_err()
        );
        assert!(
            CheckAgentVisibilityRequest::new(config)
                .agent_id("a1")
                .execute(serde_json::Value::Null)
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/aily/v1/agents/a1/agent_visibility/check"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "visible": true }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        let body = serde_json::json!({ "user_id": "u1" });
        CheckAgentVisibilityRequest::new(config.clone())
            .agent_id("a1")
            .execute(body.clone())
            .await
            .expect("check");
        CheckAgentVisibilityRequest::new(config)
            .agent_id("a1")
            .execute_with_options(body, RequestOption::default())
            .await
            .expect("options");
    }
}
