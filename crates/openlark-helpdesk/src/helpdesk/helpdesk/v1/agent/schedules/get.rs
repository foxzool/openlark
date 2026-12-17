//! 获取指定客服的工作日程
//!
//! 获取指定客服的工作日程详情。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/agent-function/agent-schedules/get>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 获取指定客服工作日程查询参数
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GetAgentScheduleQuery {
    /// 分页大小
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i32>,
    /// 分页标记
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

impl GetAgentScheduleQuery {
    /// 验证查询参数
    pub fn validate(&self) -> openlark_core::SDKResult<()> {
        if let Some(page_size) = self.page_size
            && page_size <= 0
        {
            return Err(openlark_core::CoreError::validation_msg(
                "page_size must be greater than 0",
            ));
        }
        Ok(())
    }
}

/// 获取指定客服工作日程响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAgentScheduleResponse {
    /// 分页标记
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 是否还有更多数据
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    /// 客服工作日程列表
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<AgentScheduleItem>>,
}

impl ApiResponseTrait for GetAgentScheduleResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 客服工作日程项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentScheduleItem {
    /// 客服ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// 工作日期
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_date: Option<String>,
    /// 开始时间
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// 星期几 (1-7)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_of_week: Option<i32>,
}

/// 获取指定客服工作日程请求
#[derive(Debug, Clone)]
pub struct GetAgentScheduleRequest {
    config: Arc<Config>,
    agent_id: String,
    page_size: Option<i32>,
    page_token: Option<String>,
}

impl GetAgentScheduleRequest {
    /// 创建新的获取指定客服工作日程请求
    pub fn new(config: Arc<Config>, agent_id: String) -> Self {
        Self {
            config,
            agent_id,
            page_size: None,
            page_token: None,
        }
    }

    /// 设置分页大小
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 执行获取指定客服工作日程请求
    pub async fn execute(self) -> SDKResult<GetAgentScheduleResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetAgentScheduleResponse> {
        let api_endpoint = HelpdeskApiV1::AgentScheduleGet(self.agent_id.clone());
        let mut request = ApiRequest::<GetAgentScheduleResponse>::get(api_endpoint.to_url());

        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string().as_str());
        }

        if let Some(ref page_token) = self.page_token {
            request = request.query("page_token", page_token);
        }

        Transport::request_typed(request, &self.config, Some(option), "获取指定客服工作日程").await
    }
}

/// 获取指定客服工作日程请求构建器
#[derive(Debug, Clone)]
pub struct GetAgentScheduleRequestBuilder {
    config: Arc<Config>,
    agent_id: String,
    page_size: Option<i32>,
    page_token: Option<String>,
}

impl GetAgentScheduleRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>, agent_id: String) -> Self {
        Self {
            config,
            agent_id,
            page_size: None,
            page_token: None,
        }
    }

    /// 设置分页大小
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<GetAgentScheduleResponse> {
        let api_endpoint = HelpdeskApiV1::AgentScheduleGet(self.agent_id.clone());
        let mut request = ApiRequest::<GetAgentScheduleResponse>::get(api_endpoint.to_url());

        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string().as_str());
        }

        if let Some(ref page_token) = self.page_token {
            request = request.query("page_token", page_token);
        }

        Transport::request_typed(request, &self.config, None, "获取指定客服工作日程").await
    }
}

/// 执行获取指定客服工作日程
pub async fn get_agent_schedule(
    config: &Config,
    agent_id: String,
) -> SDKResult<GetAgentScheduleResponse> {
    let api_endpoint = HelpdeskApiV1::AgentScheduleGet(agent_id);
    let request = ApiRequest::<GetAgentScheduleResponse>::get(api_endpoint.to_url());

    Transport::request_typed(request, config, None, "获取指定客服工作日程").await
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_query_default() {
        let query = GetAgentScheduleQuery::default();
        let result = query.validate();
        assert!(result.is_ok());
    }

    #[test]
    fn test_builder_creation() {
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .build();
        let builder =
            GetAgentScheduleRequestBuilder::new(Arc::new(config), "agent_123".to_string());

        assert_eq!(builder.agent_id, "agent_123");
        assert!(builder.page_size.is_none());
    }

    /// 端到端：GET .../agents/{agent_id}/schedules → 强类型 GetAgentScheduleResponse 解析（外层 data 信封 + items）。
    #[tokio::test]
    async fn test_get_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/agents/ag_001/schedules"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0,
                    "msg": "success",
                    "data": {
                        "page_token": "next_page",
                        "has_more": false,
                        "items": [
                            { "agent_id": "ag_001", "work_date": "2026-07-07", "start_time": "09:00:00", "end_time": "18:00:00", "day_of_week": 1 }
                        ]
                    }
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

        let resp = GetAgentScheduleRequest::new(config, "ag_001".to_string())
            .execute()
            .await
            .expect("获取指定客服工作日程应成功");
        assert!(resp.items.is_some());

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/agents/ag_001/schedules"
        );
    }
}

#[cfg(test)]
mod offline_fifteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_agent_schedules_get_filters_and_helpers() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/agents/ag_001/schedules"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "items": [], "has_more": false }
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
        GetAgentScheduleRequest::new(config.clone(), "ag_001".into())
            .page_size(10)
            .page_token("tok")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("request options");
        GetAgentScheduleRequestBuilder::new(config.clone(), "ag_001".into())
            .page_size(10)
            .page_token("tok")
            .execute()
            .await
            .expect("builder");
        get_agent_schedule(config.as_ref(), "ag_001".into())
            .await
            .expect("helper");
        let query = GetAgentScheduleQuery {
            page_size: Some(0),
            page_token: None,
        };
        assert!(query.validate().is_err());
        assert_eq!(
            GetAgentScheduleResponse::data_format(),
            ResponseFormat::Data
        );
    }
}

#[cfg(test)]
mod unit83_agent_schedules_get_without_optional_query {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit83_agent_schedules_get_without_optional_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/agents/ag_083/schedules"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [{
                        "agent_id": "ag_083",
                        "work_date": "2026-12-17",
                        "start_time": "09:00:00",
                        "end_time": "18:00:00",
                        "day_of_week": 4
                    }],
                    "has_more": false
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
        let resp = GetAgentScheduleRequestBuilder::new(config, "ag_083".into())
            .execute()
            .await
            .expect("schedules get without optional query");
        let items = resp.items.expect("items");
        assert_eq!(items[0].agent_id.as_deref(), Some("ag_083"));
        assert_eq!(items[0].work_date.as_deref(), Some("2026-12-17"));
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("page_size="), "{query}");
        assert!(!query.contains("page_token="), "{query}");
    }
}
