//! 获取知识库列表
//!
//! 获取服务台知识库列表。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/faq-management/faq/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 获取知识库列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListFaqResponse {
    /// 知识库列表
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<FaqItem>>,
}

impl ApiResponseTrait for ListFaqResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 知识库项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaqItem {
    /// 知识库ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// 标题
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// 内容
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// 分类ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
    /// 状态
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// 创建时间
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

/// 获取知识库列表请求
#[derive(Debug, Clone)]
pub struct ListFaqRequest {
    config: Arc<Config>,
}

impl ListFaqRequest {
    /// 创建新的获取知识库列表请求
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 执行获取知识库列表请求
    pub async fn execute(self) -> SDKResult<ListFaqResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListFaqResponse> {
        let api_endpoint = HelpdeskApiV1::FaqList;
        let request = ApiRequest::<ListFaqResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, Some(option), "获取知识库列表").await
    }
}

/// 获取知识库列表请求构建器
#[derive(Debug, Clone)]
pub struct ListFaqRequestBuilder {
    config: Arc<Config>,
}

impl ListFaqRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<ListFaqResponse> {
        let api_endpoint = HelpdeskApiV1::FaqList;
        let request = ApiRequest::<ListFaqResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, None, "获取知识库列表").await
    }
}

/// 执行获取知识库列表
pub async fn list_faqs(config: &Config) -> SDKResult<ListFaqResponse> {
    let api_endpoint = HelpdeskApiV1::FaqList;
    let request = ApiRequest::<ListFaqResponse>::get(api_endpoint.to_url());

    Transport::request_typed(request, config, None, "获取知识库列表").await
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
        let _builder = ListFaqRequestBuilder::new(Arc::new(config));
    }

    /// 端到端：GET .../faqs → 强类型 ListFaqResponse 解析（扁平 data 信封）。
    #[tokio::test]
    async fn test_list_faqs_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/faqs"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "items": [ { "id": "faq_001", "title": "如何重置密码？" } ] }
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

        let resp = ListFaqRequest::new(config)
            .execute()
            .await
            .expect("获取知识库列表应成功");
        assert!(resp.items.is_some());
        assert_eq!(resp.items.as_ref().unwrap().len(), 1);

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(received[0].url.path(), "/open-apis/helpdesk/v1/faqs");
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
    async fn offline_faq_list_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/faqs"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
            })))
            .mount(&server)
            .await;

        ListFaqRequestBuilder::new(offline_arc_mock(server.uri()))
            .execute()
            .await
            .expect("builder");
        list_faqs(&offline_mock_config(server.uri()))
            .await
            .expect("free");
        ListFaqRequest::new(offline_arc_mock(server.uri()))
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
