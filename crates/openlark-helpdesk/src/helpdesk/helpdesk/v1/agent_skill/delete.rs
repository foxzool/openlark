//! 删除指定客服技能
//!
//! 删除指定的客服技能。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/agent-function/agent_skill/delete>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 删除客服技能响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteAgentSkillResponse {
    /// 响应数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DeleteAgentSkillResult>,
}

impl openlark_core::api::ApiResponseTrait for DeleteAgentSkillResponse {}

/// 删除客服技能结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteAgentSkillResult {
    /// 是否删除成功
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

/// 删除客服技能请求
#[derive(Debug, Clone)]
pub struct DeleteAgentSkillRequest {
    config: Arc<Config>,
    agent_skill_id: String,
}

impl DeleteAgentSkillRequest {
    /// 创建新的删除客服技能请求
    pub fn new(config: Arc<Config>, agent_skill_id: String) -> Self {
        Self {
            config,
            agent_skill_id,
        }
    }

    /// 执行删除客服技能请求
    pub async fn execute(self) -> SDKResult<DeleteAgentSkillResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行删除客服技能请求（支持自定义选项）
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<DeleteAgentSkillResponse> {
        let req: ApiRequest<DeleteAgentSkillResponse> = ApiRequest::delete(
            HelpdeskApiV1::AgentSkillDelete(self.agent_skill_id.clone()).to_url(),
        );

        Transport::request_typed(req, &self.config, Some(option), "删除客服技能").await
    }
}

/// 删除客服技能请求构建器
#[derive(Debug, Clone)]
pub struct DeleteAgentSkillRequestBuilder {
    config: Arc<Config>,
    agent_skill_id: String,
}

impl DeleteAgentSkillRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>, agent_skill_id: String) -> Self {
        Self {
            config,
            agent_skill_id,
        }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<DeleteAgentSkillResponse> {
        let request =
            DeleteAgentSkillRequest::new(self.config.clone(), self.agent_skill_id.clone());
        request.execute().await
    }

    /// 执行请求（支持自定义选项）
    pub async fn execute_with_options(
        &self,
        option: RequestOption,
    ) -> SDKResult<DeleteAgentSkillResponse> {
        let request =
            DeleteAgentSkillRequest::new(self.config.clone(), self.agent_skill_id.clone());
        request.execute_with_options(option).await
    }
}

/// 执行删除客服技能
pub async fn delete_agent_skill(
    config: &Config,
    agent_skill_id: String,
) -> SDKResult<DeleteAgentSkillResponse> {
    delete_agent_skill_with_options(config, agent_skill_id, RequestOption::default()).await
}

/// 执行删除客服技能（支持自定义选项）
pub async fn delete_agent_skill_with_options(
    config: &Config,
    agent_skill_id: String,
    option: RequestOption,
) -> SDKResult<DeleteAgentSkillResponse> {
    let req: ApiRequest<DeleteAgentSkillResponse> =
        ApiRequest::delete(HelpdeskApiV1::AgentSkillDelete(agent_skill_id).to_url());

    Transport::request_typed(req, config, Some(option), "删除客服技能").await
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
            DeleteAgentSkillRequestBuilder::new(Arc::new(config), "skill_123".to_string());

        assert_eq!(builder.agent_skill_id, "skill_123");
    }

    /// 端到端：DELETE .../agent_skills/{agent_skill_id} → 强类型 DeleteAgentSkillResponse 解析（双层 data 信封）。
    #[tokio::test]
    async fn test_delete_agent_skill_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/helpdesk/v1/agent_skills/skl_001"))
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

        let resp = DeleteAgentSkillRequest::new(config, "skl_001".to_string())
            .execute()
            .await
            .expect("删除客服技能应成功");
        assert!(resp.data.is_some());

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/agent_skills/skl_001"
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
    async fn offline_agent_skill_delete() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/helpdesk/v1/agent_skills/s1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "data": { "success": true, "content": "ok" } }
            })))
            .mount(&server)
            .await;
        let cfg = config(server.uri());
        DeleteAgentSkillRequest::new(cfg.clone(), "s1".to_string())
            .execute_with_options(RequestOption::default())
            .await
            .expect("request options");
        DeleteAgentSkillRequestBuilder::new(cfg.clone(), "s1".to_string())
            .execute()
            .await
            .expect("builder");
        DeleteAgentSkillRequestBuilder::new(cfg.clone(), "s1".to_string())
            .execute_with_options(RequestOption::default())
            .await
            .expect("builder options");
        delete_agent_skill(cfg.as_ref(), "s1".to_string())
            .await
            .expect("helper");
        delete_agent_skill_with_options(cfg.as_ref(), "s1".to_string(), RequestOption::default())
            .await
            .expect("helper options");
    }
}
