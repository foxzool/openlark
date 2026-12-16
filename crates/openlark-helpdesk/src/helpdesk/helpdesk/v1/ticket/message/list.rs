//! 获取工单消息列表
//!
//! 获取服务台工单消息详情。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/ticket-management/ticket-message/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 获取工单消息列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListTicketMessageResponse {
    /// 工单消息列表
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<TicketMessageItem>>,
}

impl ApiResponseTrait for ListTicketMessageResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 工单消息项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketMessageItem {
    /// 消息ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// 消息内容
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// 发送者ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<String>,
    /// 消息类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msg_type: Option<String>,
    /// 创建时间
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

/// 获取工单消息列表请求
#[derive(Debug, Clone)]
pub struct ListTicketMessageRequest {
    config: Arc<Config>,
    ticket_id: String,
}

impl ListTicketMessageRequest {
    /// 创建新的获取工单消息列表请求
    pub fn new(config: Arc<Config>, ticket_id: String) -> Self {
        Self { config, ticket_id }
    }

    /// 执行获取工单消息列表请求
    pub async fn execute(self) -> SDKResult<ListTicketMessageResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListTicketMessageResponse> {
        let api_endpoint = HelpdeskApiV1::TicketMessageList(self.ticket_id.clone());
        let request = ApiRequest::<ListTicketMessageResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, Some(option), "获取工单消息列表").await
    }
}

/// 获取工单消息列表请求构建器
#[derive(Debug, Clone)]
pub struct ListTicketMessageRequestBuilder {
    config: Arc<Config>,
    ticket_id: String,
}

impl ListTicketMessageRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>, ticket_id: String) -> Self {
        Self { config, ticket_id }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<ListTicketMessageResponse> {
        let api_endpoint = HelpdeskApiV1::TicketMessageList(self.ticket_id.clone());
        let request = ApiRequest::<ListTicketMessageResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, None, "获取工单消息列表").await
    }
}

/// 执行获取工单消息列表
pub async fn list_ticket_messages(
    config: &Config,
    ticket_id: String,
) -> SDKResult<ListTicketMessageResponse> {
    let api_endpoint = HelpdeskApiV1::TicketMessageList(ticket_id);
    let request = ApiRequest::<ListTicketMessageResponse>::get(api_endpoint.to_url());

    Transport::request_typed(request, config, None, "获取工单消息列表").await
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
            ListTicketMessageRequestBuilder::new(Arc::new(config), "ticket_123".to_string());

        assert_eq!(builder.ticket_id, "ticket_123");
    }

    /// 端到端：GET .../tickets/{id}/messages → 强类型 ListTicketMessageResponse 解析（扁平响应，单层 data 信封）。
    #[tokio::test]
    async fn test_list_ticket_messages_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/tickets/tk_001/messages"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [
                        { "id": "msg_001", "content": "您好", "msg_type": "text" }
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

        let resp = ListTicketMessageRequest::new(config, "tk_001".to_string())
            .execute()
            .await
            .expect("获取工单消息列表应成功");
        assert!(resp.items.is_some());
        assert_eq!(resp.items.unwrap().len(), 1);

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/tickets/tk_001/messages"
        );
    }
}

#[cfg(test)]
mod offline_forty_first_unit {
    use super::*;
    use std::sync::Arc;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_arc_mock(base: String) -> Arc<Config> {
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
    async fn offline_helpdesk_leaf() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/tickets/tk_001/messages"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
            })))
            .mount(&server)
            .await;

        ListTicketMessageRequestBuilder::new(offline_arc_mock(server.uri()), "tk_001".into())
            .execute()
            .await
            .expect("builder");
        list_ticket_messages(offline_arc_mock(server.uri()).as_ref(), "tk_001".into())
            .await
            .expect("helper");
    }
}
