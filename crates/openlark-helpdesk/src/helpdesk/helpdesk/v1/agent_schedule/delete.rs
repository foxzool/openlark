//! 删除指定客服的工作日程
//!
//! 删除指定客服的工作日程。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/agent-function/agent-schedules/delete>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 删除客服工作日程响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteAgentScheduleResponse {
    /// 响应数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DeleteAgentScheduleResult>,
}

impl openlark_core::api::ApiResponseTrait for DeleteAgentScheduleResponse {}

/// 删除客服工作日程结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteAgentScheduleResult {
    /// 是否删除成功
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

/// 删除客服工作日程请求
#[derive(Debug, Clone)]
pub struct DeleteAgentScheduleRequest {
    config: Arc<Config>,
    agent_id: String,
}

impl DeleteAgentScheduleRequest {
    /// 创建新的删除客服工作日程请求
    pub fn new(config: Arc<Config>, agent_id: String) -> Self {
        Self { config, agent_id }
    }

    /// 执行删除客服工作日程请求
    pub async fn execute(self) -> SDKResult<DeleteAgentScheduleResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行删除客服工作日程请求（支持自定义选项）
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<DeleteAgentScheduleResponse> {
        let req: ApiRequest<DeleteAgentScheduleResponse> =
            ApiRequest::delete(HelpdeskApiV1::AgentScheduleDelete(self.agent_id.clone()).to_url());

        Transport::request_typed(req, &self.config, Some(option), "删除客服工作日程").await
    }
}

/// 删除客服工作日程请求构建器
#[derive(Debug, Clone)]
pub struct DeleteAgentScheduleRequestBuilder {
    config: Arc<Config>,
    agent_id: String,
}

impl DeleteAgentScheduleRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>, agent_id: String) -> Self {
        Self { config, agent_id }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<DeleteAgentScheduleResponse> {
        let request = DeleteAgentScheduleRequest::new(self.config.clone(), self.agent_id.clone());
        request.execute().await
    }

    /// 执行请求（支持自定义选项）
    pub async fn execute_with_options(
        &self,
        option: RequestOption,
    ) -> SDKResult<DeleteAgentScheduleResponse> {
        let request = DeleteAgentScheduleRequest::new(self.config.clone(), self.agent_id.clone());
        request.execute_with_options(option).await
    }
}

/// 执行删除客服工作日程
pub async fn delete_agent_schedule(
    config: &Config,
    agent_id: String,
) -> SDKResult<DeleteAgentScheduleResponse> {
    delete_agent_schedule_with_options(config, agent_id, RequestOption::default()).await
}

/// 执行删除客服工作日程（支持自定义选项）
pub async fn delete_agent_schedule_with_options(
    config: &Config,
    agent_id: String,
    option: RequestOption,
) -> SDKResult<DeleteAgentScheduleResponse> {
    let req: ApiRequest<DeleteAgentScheduleResponse> =
        ApiRequest::delete(HelpdeskApiV1::AgentScheduleDelete(agent_id).to_url());

    Transport::request_typed(req, config, Some(option), "删除客服工作日程").await
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_creation() {
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .build();
        let builder =
            DeleteAgentScheduleRequestBuilder::new(Arc::new(config), "agent_123".to_string());

        assert_eq!(builder.agent_id, "agent_123");
    }

    /// 端到端：DELETE .../agents/{agent_id}/schedules → 强类型 DeleteAgentScheduleResponse 解析（双层 data 信封）。
    #[tokio::test]
    async fn test_delete_agent_schedule_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/helpdesk/v1/agents/ag_001/schedules"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "data": { "success": true } }
            })))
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

        let resp = DeleteAgentScheduleRequest::new(config, "ag_001".to_string())
            .execute()
            .await
            .expect("删除客服工作日程应成功");
        assert!(resp.data.is_some());

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/agents/ag_001/schedules"
        );
    }
}

#[cfg(test)]
mod offline_twenty_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn config(base: String) -> Arc<Config> {
        Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(base)
                .enable_token_cache(false)
                .build(),
        )
    }

    #[tokio::test]
    async fn offline_agent_schedule_delete() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/helpdesk/v1/agents/a1/schedules"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "data": { "success": true, "content": "ok" } }
            })))
            .mount(&server)
            .await;
        let cfg = config(server.uri());
        DeleteAgentScheduleRequest::new(cfg.clone(), "a1".to_string())
            .execute_with_options(RequestOption::default())
            .await
            .expect("request options");
        DeleteAgentScheduleRequestBuilder::new(cfg.clone(), "a1".to_string())
            .execute()
            .await
            .expect("builder");
        DeleteAgentScheduleRequestBuilder::new(cfg.clone(), "a1".to_string())
            .execute_with_options(RequestOption::default())
            .await
            .expect("builder options");
        delete_agent_schedule(cfg.as_ref(), "a1".to_string())
            .await
            .expect("helper");
        delete_agent_schedule_with_options(
            cfg.as_ref(),
            "a1".to_string(),
            RequestOption::default(),
        )
        .await
        .expect("helper options");
    }
}
