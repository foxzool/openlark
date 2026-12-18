//! 删除指定知识库分类
//!
//! 删除指定的知识库分类。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/faq-management/category/delete>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 删除知识库分类响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteCategoryResponse {
    /// 响应数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DeleteCategoryResult>,
}

impl openlark_core::api::ApiResponseTrait for DeleteCategoryResponse {}

/// 删除知识库分类结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteCategoryResult {
    /// 是否删除成功
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

/// 删除知识库分类请求
#[derive(Debug, Clone)]
pub struct DeleteCategoryRequest {
    config: Arc<Config>,
    id: String,
}

impl DeleteCategoryRequest {
    /// 创建新的删除知识库分类请求
    pub fn new(config: Arc<Config>, id: String) -> Self {
        Self { config, id }
    }

    /// 执行删除知识库分类请求
    pub async fn execute(self) -> SDKResult<DeleteCategoryResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行删除知识库分类请求（支持自定义选项）
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<DeleteCategoryResponse> {
        let req: ApiRequest<DeleteCategoryResponse> =
            ApiRequest::delete(HelpdeskApiV1::CategoryDelete(self.id.clone()).to_url());

        Transport::request_typed(req, &self.config, Some(option), "删除知识库分类").await
    }
}

/// 删除知识库分类请求构建器
#[derive(Debug, Clone)]
pub struct DeleteCategoryRequestBuilder {
    config: Arc<Config>,
    id: String,
}

impl DeleteCategoryRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>, id: String) -> Self {
        Self { config, id }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<DeleteCategoryResponse> {
        let request = DeleteCategoryRequest::new(self.config.clone(), self.id.clone());
        request.execute().await
    }

    /// 执行请求（支持自定义选项）
    pub async fn execute_with_options(
        &self,
        option: RequestOption,
    ) -> SDKResult<DeleteCategoryResponse> {
        let request = DeleteCategoryRequest::new(self.config.clone(), self.id.clone());
        request.execute_with_options(option).await
    }
}

/// 执行删除知识库分类
pub async fn delete_category(config: &Config, id: String) -> SDKResult<DeleteCategoryResponse> {
    delete_category_with_options(config, id, RequestOption::default()).await
}

/// 执行删除知识库分类（支持自定义选项）
pub async fn delete_category_with_options(
    config: &Config,
    id: String,
    option: RequestOption,
) -> SDKResult<DeleteCategoryResponse> {
    let req: ApiRequest<DeleteCategoryResponse> =
        ApiRequest::delete(HelpdeskApiV1::CategoryDelete(id).to_url());

    Transport::request_typed(req, config, Some(option), "删除知识库分类").await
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
            DeleteCategoryRequestBuilder::new(Arc::new(config), "category_123".to_string());

        assert_eq!(builder.id, "category_123");
    }

    /// 端到端：DELETE .../categories/{id} → 强类型 DeleteCategoryResponse 解析（双层 data 信封）。
    #[tokio::test]
    async fn test_delete_category_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/helpdesk/v1/categories/cat_001"))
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

        let resp = DeleteCategoryRequest::new(config, "cat_001".to_string())
            .execute()
            .await
            .expect("删除分类应成功");
        assert!(resp.data.is_some());

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/categories/cat_001"
        );
    }
}

#[cfg(test)]
mod offline_twenty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_category_delete_helpers() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/helpdesk/v1/categories/cat_029"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "data": { "success": true } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let arc = Arc::new(config.clone());
        let builder = DeleteCategoryRequestBuilder::new(arc.clone(), "cat_029".to_string());
        builder.execute().await.expect("builder");
        builder
            .execute_with_options(RequestOption::default())
            .await
            .expect("builder options");
        DeleteCategoryRequest::new(arc, "cat_029".to_string())
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
        delete_category(&config, "cat_029".to_string())
            .await
            .expect("helper");
        delete_category_with_options(&config, "cat_029".to_string(), RequestOption::default())
            .await
            .expect("helper options");
    }
}
