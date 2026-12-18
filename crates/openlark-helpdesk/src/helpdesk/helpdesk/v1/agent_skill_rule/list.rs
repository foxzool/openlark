//! 获取客服技能规则列表
//!
//! 获取全部客服技能规则。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/agent-function/agent_skill_rule/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 获取客服技能规则列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListAgentSkillRuleResponse {
    /// 客服技能规则列表
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<AgentSkillRuleItem>>,
}

impl ApiResponseTrait for ListAgentSkillRuleResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 客服技能规则项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSkillRuleItem {
    /// 规则ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// 规则名称
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 技能ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill_id: Option<String>,
    /// 优先级
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
}

/// 获取客服技能规则列表请求
#[derive(Debug, Clone)]
pub struct ListAgentSkillRuleRequest {
    config: Arc<Config>,
}

impl ListAgentSkillRuleRequest {
    /// 创建新的获取客服技能规则列表请求
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 执行获取客服技能规则列表请求
    pub async fn execute(self) -> SDKResult<ListAgentSkillRuleResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListAgentSkillRuleResponse> {
        let api_endpoint = HelpdeskApiV1::AgentSkillRuleList;
        let request = ApiRequest::<ListAgentSkillRuleResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, Some(option), "获取客服技能规则列表").await
    }
}

/// 获取客服技能规则列表请求构建器
#[derive(Debug, Clone)]
pub struct ListAgentSkillRuleRequestBuilder {
    config: Arc<Config>,
}

impl ListAgentSkillRuleRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<ListAgentSkillRuleResponse> {
        let api_endpoint = HelpdeskApiV1::AgentSkillRuleList;
        let request = ApiRequest::<ListAgentSkillRuleResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, None, "获取客服技能规则列表").await
    }
}

/// 执行获取客服技能规则列表
pub async fn list_agent_skill_rules(config: &Config) -> SDKResult<ListAgentSkillRuleResponse> {
    let api_endpoint = HelpdeskApiV1::AgentSkillRuleList;
    let request = ApiRequest::<ListAgentSkillRuleResponse>::get(api_endpoint.to_url());

    Transport::request_typed(request, config, None, "获取客服技能规则列表").await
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
        let _builder = ListAgentSkillRuleRequestBuilder::new(Arc::new(config));
    }

    /// 端到端：GET .../agent_skill_rules → 强类型 ListAgentSkillRuleResponse 解析（单层 data 信封，items 直挂）。
    #[tokio::test]
    async fn test_list_agent_skill_rule_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/agent_skill_rules"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [
                        { "id": "rule_001", "name": "规则一", "skill_id": "skl_001", "priority": 1 }
                    ]
                }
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

        let resp = ListAgentSkillRuleRequest::new(config)
            .execute()
            .await
            .expect("获取客服技能规则列表应成功");
        assert!(resp.items.is_some());

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/agent_skill_rules"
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
    async fn offline_agent_skill_rule_list_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/agent_skill_rules"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
            })))
            .mount(&server)
            .await;

        ListAgentSkillRuleRequestBuilder::new(offline_arc_mock(server.uri()))
            .execute()
            .await
            .expect("builder");
        list_agent_skill_rules(&offline_mock_config(server.uri()))
            .await
            .expect("free");
        ListAgentSkillRuleRequest::new(offline_arc_mock(server.uri()))
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
