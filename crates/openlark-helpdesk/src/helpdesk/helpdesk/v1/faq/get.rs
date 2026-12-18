//! 获取指定知识库
//!
//! 获取指定知识库的详情。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/faq-management/faq/get>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 获取指定知识库响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFaqResponse {
    /// 响应数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<FaqItem>,
}

impl ApiResponseTrait for GetFaqResponse {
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

/// 获取指定知识库请求
#[derive(Debug, Clone)]
pub struct GetFaqRequest {
    config: Arc<Config>,
    id: String,
}

impl GetFaqRequest {
    /// 创建新的获取指定知识库请求
    pub fn new(config: Arc<Config>, id: String) -> Self {
        Self { config, id }
    }

    /// 执行获取指定知识库请求
    pub async fn execute(self) -> SDKResult<GetFaqResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetFaqResponse> {
        let api_endpoint = HelpdeskApiV1::FaqGet(self.id.clone());
        let request = ApiRequest::<GetFaqResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, Some(option), "获取指定知识库").await
    }
}

/// 获取指定知识库请求构建器
#[derive(Debug, Clone)]
pub struct GetFaqRequestBuilder {
    config: Arc<Config>,
    id: String,
}

impl GetFaqRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>, id: String) -> Self {
        Self { config, id }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<GetFaqResponse> {
        let api_endpoint = HelpdeskApiV1::FaqGet(self.id.clone());
        let request = ApiRequest::<GetFaqResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, None, "获取指定知识库").await
    }
}

/// 执行获取指定知识库
pub async fn get_faq(config: &Config, id: String) -> SDKResult<GetFaqResponse> {
    let api_endpoint = HelpdeskApiV1::FaqGet(id);
    let request = ApiRequest::<GetFaqResponse>::get(api_endpoint.to_url());

    Transport::request_typed(request, config, None, "获取指定知识库").await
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
        let builder = GetFaqRequestBuilder::new(Arc::new(config), "faq_123".to_string());

        assert_eq!(builder.id, "faq_123");
    }

    /// 端到端：GET .../faqs/{id} → 强类型 GetFaqResponse 解析（双层 data 信封）。
    #[tokio::test]
    async fn test_get_faq_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/faqs/faq_001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "data": { "id": "faq_001", "title": "如何重置密码？" } }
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

        let resp = GetFaqRequest::new(config, "faq_001".to_string())
            .execute()
            .await
            .expect("获取指定知识库应成功");
        assert!(resp.data.is_some());

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/faqs/faq_001"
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
    async fn offline_faq_get_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/faqs/faq_44"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "data": { "id": "faq_44", "title": "问题" } }
            })))
            .mount(&server)
            .await;

        GetFaqRequestBuilder::new(offline_arc_mock(server.uri()), "faq_44".into())
            .execute()
            .await
            .expect("builder");
        get_faq(&offline_mock_config(server.uri()), "faq_44".into())
            .await
            .expect("free");
        GetFaqRequest::new(offline_arc_mock(server.uri()), "faq_44".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
