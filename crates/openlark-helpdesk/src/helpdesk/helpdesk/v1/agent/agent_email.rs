//! 获取客服邮箱
//!
//! 该接口用于获取客服邮箱地址。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/agent-function/agent/agent_email>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 获取客服邮箱请求
#[derive(Debug, Clone)]
pub struct GetAgentEmailRequest {
    config: Arc<Config>,
}

impl GetAgentEmailRequest {
    /// 创建新的获取客服邮箱请求
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 执行获取客服邮箱请求
    pub async fn execute(self) -> SDKResult<GetAgentEmailResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行获取客服邮箱请求（支持自定义选项）
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<GetAgentEmailResponse> {
        let req: ApiRequest<GetAgentEmailResponse> =
            ApiRequest::get(HelpdeskApiV1::AgentEmail.to_url());

        Transport::request_typed(req, &self.config, Some(option), "获取客服邮箱").await
    }
}

/// 获取客服邮箱响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAgentEmailResponse {
    /// 客服邮箱列表
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GetAgentEmailResult>,
}

impl openlark_core::api::ApiResponseTrait for GetAgentEmailResponse {}

/// 获取客服邮箱结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAgentEmailResult {
    /// 客服邮箱列表
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_emails: Option<Vec<AgentEmail>>,
}

/// 客服邮箱
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentEmail {
    /// 邮箱地址
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// 是否为主邮箱
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_main: Option<bool>,
}

/// 执行获取客服邮箱
pub async fn get_agent_email(config: &Config) -> SDKResult<GetAgentEmailResponse> {
    get_agent_email_with_options(config, RequestOption::default()).await
}

/// 执行获取客服邮箱（支持自定义选项）
pub async fn get_agent_email_with_options(
    config: &Config,
    option: RequestOption,
) -> SDKResult<GetAgentEmailResponse> {
    let req: ApiRequest<GetAgentEmailResponse> =
        ApiRequest::get(HelpdeskApiV1::AgentEmail.to_url());

    Transport::request_typed(req, config, Some(option), "获取客服邮箱").await
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_request_creation() {
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .build();

        let request = GetAgentEmailRequest::new(Arc::new(config));
        assert_eq!(request.config.app_id(), "test_app_id");
    }

    /// 端到端：GET .../agent_emails → 强类型 GetAgentEmailResponse 解析（双层 data 信封）。
    #[tokio::test]
    async fn test_get_agent_email_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/agent_emails"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0,
                    "msg": "success",
                    "data": { "data": { "agent_emails": [ { "email": "support@example.com", "is_main": true } ] } }
                })),
            )
            .mount(&server)
            .await;

        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );

        let resp = GetAgentEmailRequest::new(config)
            .execute()
            .await
            .expect("获取客服邮箱应成功");
        assert!(resp.data.is_some());

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/agent_emails"
        );
    }
}

#[cfg(test)]
mod offline_forty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    fn offline_arc_mock(base: String) -> std::sync::Arc<Config> {
        std::sync::Arc::new(offline_mock_config(base))
    }

    #[tokio::test]
    async fn offline_agent_email_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/agent_emails"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "data": { "agent_emails": [] } }
            })))
            .mount(&server)
            .await;

        GetAgentEmailRequest::new(offline_arc_mock(server.uri()))
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
        get_agent_email(&offline_mock_config(server.uri()))
            .await
            .expect("free");
        get_agent_email_with_options(&offline_mock_config(server.uri()), RequestOption::default())
            .await
            .expect("free options");
    }
}
