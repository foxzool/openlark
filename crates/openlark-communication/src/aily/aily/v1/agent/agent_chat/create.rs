//! 发起智能体会话
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/aily-v1/agent-chat/create>

use crate::common::api_utils::serialize_params;
use crate::endpoints::AILY_V1_AGENT_CHATS;
use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 发起智能体会话请求。
#[derive(Debug, Clone)]
pub struct CreateAgentChatRequest {
    config: Arc<Config>,
    agent_id: String,
}

impl CreateAgentChatRequest {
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

        let url = AILY_V1_AGENT_CHATS.replace("{agent_id}", &self.agent_id);
        let req: ApiRequest<serde_json::Value> =
            ApiRequest::post(&url).body(serialize_params(&body, "发起智能体会话")?);

        Transport::request_typed(req, &self.config, Some(option), "发起智能体会话").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = CreateAgentChatRequest::new(config);
    }

    #[test]
    fn builder_sets_agent_id() {
        let config = Arc::new(Config::default());
        let request = CreateAgentChatRequest::new(config).agent_id("agent_123");
        assert_eq!(request.agent_id, "agent_123");
    }

    #[test]
    fn test_create_agent_chat_request_url_construction() {
        use crate::endpoints::aily::AILY_V1_AGENT_CHATS;
        let url = AILY_V1_AGENT_CHATS.replace("{agent_id}", "agent_1");
        assert_eq!(url, "/open-apis/aily/v1/agents/agent_1/chats");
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
    async fn offline_agent_chat_create() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            CreateAgentChatRequest::new(config.clone())
                .execute(serde_json::json!({}))
                .await
                .is_err()
        );
        assert!(
            CreateAgentChatRequest::new(config)
                .agent_id("a1")
                .execute(serde_json::Value::Null)
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/aily/v1/agents/a1/chats"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "chat_id": "c1" }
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
        let body = serde_json::json!({ "query": "hi" });
        CreateAgentChatRequest::new(config.clone())
            .agent_id("a1")
            .execute(body.clone())
            .await
            .expect("create");
        CreateAgentChatRequest::new(config)
            .agent_id("a1")
            .execute_with_options(body, RequestOption::default())
            .await
            .expect("options");
    }
}
