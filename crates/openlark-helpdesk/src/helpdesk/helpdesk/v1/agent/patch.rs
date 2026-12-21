//! 更新客服信息
//!
//! 更新客服状态等信息。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/agent-function/agent/patch>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use serde::{Deserialize, Serialize};

use crate::common::api_endpoints::HelpdeskApiV1;
use crate::common::api_utils::serialize_params;

/// 更新客服信息请求体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PatchAgentBody {
    /// 客服状态。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
}

impl PatchAgentBody {
    /// 验证请求参数
    pub fn validate(&self) -> openlark_core::SDKResult<()> {
        Ok(())
    }
}

/// 更新客服信息响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchAgentResponse {
    /// 客服ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// 客服状态
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
}

impl openlark_core::api::ApiResponseTrait for PatchAgentResponse {}

/// 更新客服信息结果。
pub type PatchAgentResult = PatchAgentResponse;

/// 更新客服信息请求
#[derive(Debug, Clone)]
pub struct PatchAgentRequest {
    config: Config,
    agent_id: String,
}

impl PatchAgentRequest {
    /// 创建新的更新客服信息请求
    pub fn new(config: Config, agent_id: String) -> Self {
        Self { config, agent_id }
    }

    /// 执行更新客服信息请求
    pub async fn execute(self, body: PatchAgentBody) -> SDKResult<PatchAgentResponse> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 执行更新客服信息请求（支持自定义选项）
    pub async fn execute_with_options(
        self,
        body: PatchAgentBody,
        option: RequestOption,
    ) -> SDKResult<PatchAgentResponse> {
        body.validate()?;

        let req: ApiRequest<PatchAgentResponse> =
            ApiRequest::patch(HelpdeskApiV1::AgentPatch(self.agent_id.clone()).to_url())
                .body(serialize_params(&body, "更新客服信息")?);

        Transport::request_typed(req, &self.config, Some(option), "更新客服信息").await
    }
}

/// 更新客服信息请求构建器
#[derive(Debug, Clone)]
pub struct PatchAgentRequestBuilder {
    config: Config,
    agent_id: String,
    status: Option<i32>,
}

impl PatchAgentRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Config, agent_id: String) -> Self {
        Self {
            config,
            agent_id,
            status: None,
        }
    }

    /// 设置客服状态
    pub fn status(mut self, status: i32) -> Self {
        self.status = Some(status);
        self
    }

    /// 构建请求体
    pub fn body(&self) -> PatchAgentBody {
        PatchAgentBody {
            status: self.status,
        }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<PatchAgentResponse> {
        let body = self.body();
        let request = PatchAgentRequest::new(self.config.clone(), self.agent_id.clone());
        request.execute(body).await
    }

    /// 执行请求（支持自定义选项）
    pub async fn execute_with_options(
        &self,
        option: RequestOption,
    ) -> SDKResult<PatchAgentResponse> {
        let body = self.body();
        let request = PatchAgentRequest::new(self.config.clone(), self.agent_id.clone());
        request.execute_with_options(body, option).await
    }
}

/// 执行更新客服信息
pub async fn patch_agent(
    config: &Config,
    agent_id: String,
    body: PatchAgentBody,
) -> SDKResult<PatchAgentResponse> {
    patch_agent_with_options(config, agent_id, body, RequestOption::default()).await
}

/// 执行更新客服信息（支持自定义选项）
pub async fn patch_agent_with_options(
    config: &Config,
    agent_id: String,
    body: PatchAgentBody,
    option: RequestOption,
) -> SDKResult<PatchAgentResponse> {
    body.validate()?;

    let req: ApiRequest<PatchAgentResponse> =
        ApiRequest::patch(HelpdeskApiV1::AgentPatch(agent_id).to_url())
            .body(serialize_params(&body, "更新客服信息")?);

    Transport::request_typed(req, config, Some(option), "更新客服信息").await
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_body_serializes_integer_status() {
        let body = PatchAgentBody { status: Some(1) };
        assert!(body.validate().is_ok());
        assert_eq!(
            serde_json::to_value(body).expect("序列化请求体失败"),
            json!({ "status": 1 })
        );
    }

    #[test]
    fn test_builder_creation() {
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .build();
        let builder = PatchAgentRequestBuilder::new(config, "agent_123".to_string());

        assert!(builder.status.is_none());
    }

    /// 端到端：PATCH .../agents/{agent_id} → 强类型响应解析。
    #[tokio::test]
    async fn test_patch_agent_returns_data_on_success() {
        use wiremock::MockServer;
        use wiremock::matchers::{body_json, method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/helpdesk/v1/agents/ag_001"))
            .and(body_json(json!({ "status": 1 })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "agent_id": "ag_001", "status": 1 }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let body = PatchAgentBody { status: Some(1) };
        let resp = PatchAgentRequest::new(config, "ag_001".to_string())
            .execute(body)
            .await
            .expect("更新客服信息应成功");
        assert_eq!(resp.status, Some(1));

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/agents/ag_001"
        );
    }
}

#[cfg(test)]
mod offline_fourteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn body() -> PatchAgentBody {
        PatchAgentBody { status: Some(1) }
    }

    #[tokio::test]
    async fn offline_patch_agent_builders_and_helpers() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/helpdesk/v1/agents/ag_001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "agent_id": "ag_001", "status": 1 }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let builder = PatchAgentRequestBuilder::new(config.clone(), "ag_001".into()).status(1);
        assert_eq!(builder.body().status, Some(1));
        builder.execute().await.expect("builder");
        builder
            .execute_with_options(RequestOption::default())
            .await
            .expect("builder options");
        PatchAgentRequest::new(config.clone(), "ag_001".into())
            .execute_with_options(body(), RequestOption::default())
            .await
            .expect("request options");
        patch_agent(&config, "ag_001".into(), body())
            .await
            .expect("helper");
        patch_agent_with_options(&config, "ag_001".into(), body(), RequestOption::default())
            .await
            .expect("helper options");
    }
}
