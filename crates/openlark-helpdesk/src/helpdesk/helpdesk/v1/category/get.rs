//! 获取指定知识库分类
//!
//! 获取指定知识库分类的详情。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/faq-management/category/get>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 获取指定知识库分类响应
///
/// 官方响应 `data` 节点即分类详情本身（无额外包装键），信封由 Transport 处理。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCategoryResponse {
    /// 知识库分类ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
    /// 知识库分类ID（旧版，请使用 category_id）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// 分类名称
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 服务台ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub helpdesk_id: Option<String>,
    /// 语言
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl ApiResponseTrait for GetCategoryResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 获取指定知识库分类请求
#[derive(Debug, Clone)]
pub struct GetCategoryRequest {
    config: Arc<Config>,
    id: String,
}

impl GetCategoryRequest {
    /// 创建新的获取指定知识库分类请求
    pub fn new(config: Arc<Config>, id: String) -> Self {
        Self { config, id }
    }

    /// 执行获取指定知识库分类请求
    pub async fn execute(self) -> SDKResult<GetCategoryResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetCategoryResponse> {
        let api_endpoint = HelpdeskApiV1::CategoryGet(self.id.clone());
        let request = ApiRequest::<GetCategoryResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, Some(option), "获取指定知识库分类").await
    }
}

/// 获取指定知识库分类请求构建器
#[derive(Debug, Clone)]
pub struct GetCategoryRequestBuilder {
    config: Arc<Config>,
    id: String,
}

impl GetCategoryRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>, id: String) -> Self {
        Self { config, id }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<GetCategoryResponse> {
        let api_endpoint = HelpdeskApiV1::CategoryGet(self.id.clone());
        let request = ApiRequest::<GetCategoryResponse>::get(api_endpoint.to_url());

        Transport::request_typed(request, &self.config, None, "获取指定知识库分类").await
    }
}

/// 执行获取指定知识库分类
pub async fn get_category(config: &Config, id: String) -> SDKResult<GetCategoryResponse> {
    let api_endpoint = HelpdeskApiV1::CategoryGet(id);
    let request = ApiRequest::<GetCategoryResponse>::get(api_endpoint.to_url());

    Transport::request_typed(request, config, None, "获取指定知识库分类").await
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
        let builder = GetCategoryRequestBuilder::new(Arc::new(config), "category_123".to_string());

        assert_eq!(builder.id, "category_123");
    }

    /// 端到端：GET .../categories/{id} → 强类型 GetCategoryResponse 解析（单层 data 信封，官方字段名）。
    #[tokio::test]
    async fn test_get_category_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/categories/cat_001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "category_id": "cat_001",
                    "id": "cat_001",
                    "name": "公告分类",
                    "helpdesk_id": "hd_001",
                    "language": "zh_cn"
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

        let resp = GetCategoryRequest::new(config, "cat_001".to_string())
            .execute()
            .await
            .expect("获取分类应成功");
        assert_eq!(resp.category_id.as_deref(), Some("cat_001"));
        assert_eq!(resp.name.as_deref(), Some("公告分类"));

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/categories/cat_001"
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
    async fn offline_category_get_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/helpdesk/v1/categories/cat_44"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "category_id": "cat_44", "name": "分类" }
            })))
            .mount(&server)
            .await;

        GetCategoryRequestBuilder::new(offline_arc_mock(server.uri()), "cat_44".into())
            .execute()
            .await
            .expect("builder");
        get_category(&offline_mock_config(server.uri()), "cat_44".into())
            .await
            .expect("free");
        GetCategoryRequest::new(offline_arc_mock(server.uri()), "cat_44".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
